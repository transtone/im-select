use std::env;
use std::process;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, PostMessageW, WM_INPUTLANGCHANGEREQUEST,
};

fn get_input_method() -> u32 {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return 0;
        }

        let thread_id = GetWindowThreadProcessId(hwnd, None);
        let current_layout = GetKeyboardLayout(thread_id);
        (current_layout.0 as usize & 0x0000_FFFF) as u32
    }
}

fn switch_input_method(locale: isize) -> windows::core::Result<()> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return Ok(());
        }

        PostMessageW(
            Some(hwnd),
            WM_INPUTLANGCHANGEREQUEST,
            WPARAM(0),
            LPARAM(locale),
        )
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("{}", get_input_method());
        return;
    }

    let locale = match args[1].parse::<isize>() {
        Ok(locale) => locale,
        Err(err) => {
            eprintln!("invalid locale '{}': {err}", args[1]);
            process::exit(2);
        }
    };

    if let Err(err) = switch_input_method(locale) {
        eprintln!("failed to switch input method: {err}");
        process::exit(1);
    }
}
