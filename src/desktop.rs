use std::{
    io::Read,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

/// A selection owner must not be able to stall application startup.
pub fn capture_command(mut command: Command, timeout: Duration) -> String {
    let Ok(mut child) = command.stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else {
        return String::new();
    };
    let Some(stdout) = child.stdout.take() else {
        return String::new();
    };
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        // Avoid unbounded allocation from an untrusted selection owner.
        if stdout.take(1_048_577).read_to_end(&mut bytes).is_ok() && bytes.len() <= 1_048_576 {
            let _ = sender.send(bytes);
        }
    });
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    return receiver
                        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                        .ok()
                        .map(|bytes| String::from_utf8_lossy(&bytes).trim().to_owned())
                        .unwrap_or_default();
                }
                return String::new();
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return String::new();
            }
        }
    }
}

#[cfg(target_os = "linux")]
pub fn selection() -> String {
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    let capture = |primary| {
        let command = if wayland {
            let mut command = Command::new("wl-paste");
            if primary {
                command.arg("--primary");
            }
            command.args(["--no-newline", "--type", "text"]);
            command
        } else {
            let mut command = Command::new("xclip");
            command.args([
                "-out",
                "-selection",
                if primary { "primary" } else { "clipboard" },
            ]);
            command
        };
        capture_command(command, Duration::from_millis(400))
    };
    selected_or_clipboard(|| capture(true), || capture(false))
}

#[cfg(target_os = "macos")]
pub fn selection() -> String {
    selected_or_clipboard(macos::selection, || {
        capture_command(Command::new("pbpaste"), Duration::from_millis(400))
    })
}

/// Prefer selected text, reading the clipboard only when the selection is empty.
pub fn selected_or_clipboard(
    selection: impl FnOnce() -> String,
    clipboard: impl FnOnce() -> String,
) -> String {
    let selected = selection();
    if selected.trim().is_empty() {
        clipboard()
    } else {
        selected
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn selection() -> String {
    String::new()
}

#[cfg(target_os = "macos")]
mod macos {
    use core_foundation::{
        base::{CFRelease, CFType, CFTypeRef, TCFType},
        string::{CFString, CFStringRef},
    };

    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn AXIsProcessTrusted() -> bool;
        fn AXUIElementCreateSystemWide() -> CFTypeRef;
        fn AXUIElementCopyAttributeValue(
            element: CFTypeRef,
            attribute: CFStringRef,
            value: *mut CFTypeRef,
        ) -> i32;
        fn AXUIElementSetMessagingTimeout(element: CFTypeRef, timeout: f32) -> i32;
    }

    pub fn selection() -> String {
        // Untrusted or unsupported apps yield an empty selection.
        unsafe {
            if !AXIsProcessTrusted() {
                return String::new();
            }
            let system = AXUIElementCreateSystemWide();
            if system.is_null() {
                return String::new();
            }
            AXUIElementSetMessagingTimeout(system, 0.4);
            let mut focused = std::ptr::null();
            let status = AXUIElementCopyAttributeValue(
                system,
                CFString::new("AXFocusedUIElement").as_concrete_TypeRef(),
                &mut focused,
            );
            CFRelease(system);
            if status != 0 || focused.is_null() {
                return String::new();
            }
            AXUIElementSetMessagingTimeout(focused, 0.4);
            let mut value = std::ptr::null();
            let status = AXUIElementCopyAttributeValue(
                focused,
                CFString::new("AXSelectedText").as_concrete_TypeRef(),
                &mut value,
            );
            CFRelease(focused);
            if status != 0 || value.is_null() {
                return String::new();
            }
            let value = CFType::wrap_under_create_rule(value);
            value
                .downcast::<CFString>()
                .map(|s| s.to_string().trim().to_owned())
                .unwrap_or_default()
        }
    }
}
