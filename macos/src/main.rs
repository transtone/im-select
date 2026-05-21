#[cfg(target_os = "macos")]
mod app {
    use core_foundation::array::{CFArrayGetCount, CFArrayGetValueAtIndex, CFArrayRef};
    use core_foundation::base::{CFRelease, CFTypeRef, OSStatus, TCFType};
    use core_foundation::dictionary::CFDictionary;
    use core_foundation::string::{CFString, CFStringRef};
    use std::env;
    use std::ffi::c_void;

    type TISInputSourceRef = *const c_void;

    #[link(name = "Carbon", kind = "framework")]
    extern "C" {
        static kTISPropertyInputSourceID: CFStringRef;

        fn TISCopyCurrentKeyboardInputSource() -> TISInputSourceRef;
        fn TISCreateInputSourceList(
            properties: CFTypeRef,
            include_all_installed: bool,
        ) -> CFArrayRef;
        fn TISGetInputSourceProperty(
            input_source: TISInputSourceRef,
            property_key: CFStringRef,
        ) -> CFTypeRef;
        fn TISSelectInputSource(input_source: TISInputSourceRef) -> OSStatus;
    }

    pub fn run() -> i32 {
        let mut args = env::args().skip(1);

        match args.next() {
            Some(input_source_id) => select_input_source(&input_source_id),
            None => print_current_input_source(),
        }
    }

    fn print_current_input_source() -> i32 {
        unsafe {
            let current = TISCopyCurrentKeyboardInputSource();
            if current.is_null() {
                return 1;
            }

            let source_id_ref = TISGetInputSourceProperty(current, kTISPropertyInputSourceID);
            if source_id_ref.is_null() {
                CFRelease(current as CFTypeRef);
                return 1;
            }

            let source_id = CFString::wrap_under_get_rule(source_id_ref as CFStringRef);
            println!("{}", source_id);
            CFRelease(current as CFTypeRef);
            0
        }
    }

    fn select_input_source(input_source_id: &str) -> i32 {
        unsafe {
            let source_id = CFString::new(input_source_id);
            let filter = CFDictionary::from_CFType_pairs(&[(
                CFString::wrap_under_get_rule(kTISPropertyInputSourceID),
                source_id.as_CFType(),
            )]);
            let input_sources = TISCreateInputSourceList(filter.as_CFTypeRef(), false);

            if input_sources.is_null() {
                return 1;
            }

            let exit_code = if CFArrayGetCount(input_sources) > 0 {
                let selected = CFArrayGetValueAtIndex(input_sources, 0) as TISInputSourceRef;
                if TISSelectInputSource(selected) == 0 {
                    0
                } else {
                    1
                }
            } else {
                1
            };

            CFRelease(input_sources as CFTypeRef);
            exit_code
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod app {
    pub fn run() -> i32 {
        eprintln!("im-select for macOS must be built and run on macOS");
        1
    }
}

fn main() {
    std::process::exit(app::run());
}

