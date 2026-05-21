use std::env;
use std::process;

use regex::Regex;
use windows::core::{BSTR, Result};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Variant::{VARIANT, VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_I4};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationCondition, IUIAutomationElement,
    IUIAutomationElementArray, TreeScope_Children, TreeScope_Descendants, UIA_PROPERTY_ID,
    UIA_ButtonControlTypeId, UIA_ControlTypePropertyId, UIA_NamePropertyId,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL,
    VK_LWIN, VK_MENU, VK_SHIFT, VK_SPACE,
};

struct ComGuard;

impl ComGuard {
    fn new() -> Result<Self> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        }
        Ok(Self)
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

struct CliOptions {
    mode: Option<String>,
    switch_keys: String,
    taskbar_name: String,
    ime_capture_re: String,
    ime_capture: Regex,
}

struct ImeButton {
    current_mode: String,
    element: IUIAutomationElement,
}

fn chinese_options() -> CliOptions {
    let ime_capture_re = String::from(r"托盘输入指示器\s+(\w+)");
    CliOptions {
        mode: None,
        switch_keys: String::from("shift"),
        taskbar_name: String::from("任务栏"),
        ime_capture: Regex::new(&ime_capture_re).expect("default ime regex must compile"),
        ime_capture_re,
    }
}

fn parse_options() -> std::result::Result<CliOptions, regex::Error> {
    let mut options = chinese_options();

    for arg in env::args().skip(1) {
        if let Some(rest) = arg.strip_prefix('-') {
            if let Some((key, value)) = rest.split_once('=') {
                match key {
                    "k" => options.switch_keys = value.to_owned(),
                    "t" => options.taskbar_name = value.to_owned(),
                    "i" => options.ime_capture_re = value.to_owned(),
                    _ => {}
                }
            }
        } else {
            options.mode = Some(arg);
        }
    }

    options.ime_capture = Regex::new(&options.ime_capture_re)?;
    Ok(options)
}

fn bstr_variant(value: &str) -> VARIANT {
    VARIANT::from(BSTR::from(value))
}

fn i4_variant(value: i32) -> VARIANT {
    VARIANT {
        Anonymous: VARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                vt: VT_I4,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: VARIANT_0_0_0 { lVal: value },
            }),
        },
    }
}

fn get_element_name(element: &IUIAutomationElement) -> Result<String> {
    let name: BSTR = unsafe { element.CurrentName()? };
    Ok(name.to_string())
}

fn create_property_condition(
    automation: &IUIAutomation,
    property_id: UIA_PROPERTY_ID,
    value: VARIANT,
) -> Result<IUIAutomationCondition> {
    unsafe { automation.CreatePropertyCondition(property_id, &value) }
}

fn get_ime_button(options: &CliOptions) -> Result<Option<ImeButton>> {
    let automation: IUIAutomation =
        unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)? };

    let desktop = unsafe { automation.GetRootElement()? };
    let taskbar_condition =
        create_property_condition(&automation, UIA_NamePropertyId, bstr_variant(&options.taskbar_name))?;
    let taskbar = unsafe { desktop.FindFirst(TreeScope_Children, &taskbar_condition)? };

    let button_condition = create_property_condition(
        &automation,
        UIA_ControlTypePropertyId,
        i4_variant(UIA_ButtonControlTypeId.0 as i32),
    )?;
    let buttons: IUIAutomationElementArray =
        unsafe { taskbar.FindAll(TreeScope_Descendants, &button_condition)? };

    let length = unsafe { buttons.Length()? };
    for index in 0..length {
        let element = unsafe { buttons.GetElement(index)? };
        let name = get_element_name(&element)?;

        if let Some(captures) = options.ime_capture.captures(&name) {
            if let Some(current_mode) = captures.get(1) {
                return Ok(Some(ImeButton {
                    current_mode: current_mode.as_str().to_owned(),
                    element,
                }));
            }
        }
    }

    Ok(None)
}

fn vk_from_text(text: &str) -> Option<VIRTUAL_KEY> {
    match text {
        "shift" => Some(VK_SHIFT),
        "ctrl" => Some(VK_CONTROL),
        "alt" => Some(VK_MENU),
        "win" => Some(VK_LWIN),
        "space" => Some(VK_SPACE),
        _ => None,
    }
}

fn keyboard_input(key: VIRTUAL_KEY, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: 0,
                dwFlags: if key_up { KEYEVENTF_KEYUP } else { Default::default() },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn get_input_from_string(keys: &str) -> std::result::Result<Vec<INPUT>, String> {
    let keys = keys.to_ascii_lowercase();
    let keys: Vec<&str> = keys.split('+').filter(|key| !key.is_empty()).collect();

    if keys.is_empty() {
        return Err(String::from("empty switch key sequence"));
    }

    let mut virtual_keys = Vec::with_capacity(keys.len());
    for key in keys {
        let Some(vk) = vk_from_text(key) else {
            return Err(format!("unsupported key '{key}'"));
        };
        virtual_keys.push(vk);
    }

    let mut input = Vec::with_capacity(virtual_keys.len() * 2);
    for key in &virtual_keys {
        input.push(keyboard_input(*key, false));
    }
    for key in virtual_keys.iter().rev() {
        input.push(keyboard_input(*key, true));
    }

    Ok(input)
}

fn send_switch_keys(keys: &str) -> std::result::Result<(), String> {
    let input = get_input_from_string(keys)?;
    let sent = unsafe { SendInput(&input, std::mem::size_of::<INPUT>() as i32) };

    if sent == input.len() as u32 {
        Ok(())
    } else {
        Err(format!("SendInput sent {sent} of {} events", input.len()))
    }
}

fn main() {
    let options = match parse_options() {
        Ok(options) => options,
        Err(err) => {
            eprintln!("invalid ime capture regex: {err}");
            process::exit(2);
        }
    };

    let _com = match ComGuard::new() {
        Ok(com) => com,
        Err(err) => {
            eprintln!("failed to initialize COM: {err}");
            process::exit(1);
        }
    };

    let ime_button = match get_ime_button(&options) {
        Ok(Some(ime_button)) => ime_button,
        Ok(None) => process::exit(1),
        Err(err) => {
            eprintln!("get ime button failed: {err}");
            process::exit(1);
        }
    };

    let _keep_element_alive = ime_button.element;

    match options.mode {
        None => println!("{}", ime_button.current_mode),
        Some(mode) if mode != ime_button.current_mode => {
            if let Err(err) = send_switch_keys(&options.switch_keys) {
                eprintln!("failed to switch input method: {err}");
                process::exit(1);
            }
        }
        Some(_) => {}
    }
}
