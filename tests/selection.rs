use express_todo::desktop::{capture_command, selected_or_clipboard};
use std::{
    process::Command,
    time::{Duration, Instant},
};

#[test]
fn failed_or_stalled_commands_return_empty() {
    let mut selected = Command::new("sh");
    selected.args(["-c", "printf 'selected text'"]);
    assert_eq!(
        capture_command(selected, Duration::from_secs(1)),
        "selected text"
    );
    let mut failed = Command::new("sh");
    failed.args(["-c", "printf 'old text'; exit 1"]);
    assert_eq!(capture_command(failed, Duration::from_secs(1)), "");
    let mut stalled = Command::new("sh");
    stalled.args(["-c", "exec sleep 2"]);
    let now = Instant::now();
    assert_eq!(capture_command(stalled, Duration::from_millis(40)), "");
    assert!(now.elapsed() < Duration::from_secs(1));
}

#[test]
fn selection_takes_priority_and_clipboard_is_a_lazy_fallback() {
    assert_eq!(
        selected_or_clipboard(
            || "selected".into(),
            || panic!("clipboard should not be read")
        ),
        "selected"
    );
    assert_eq!(
        selected_or_clipboard(|| "  ".into(), || "clipboard".into()),
        "clipboard"
    );
    assert_eq!(selected_or_clipboard(String::new, String::new), "");
}

#[test]
fn a_descendant_holding_stdout_cannot_delay_the_dialog() {
    let mut command = Command::new("sh");
    command.args(["-c", "sleep 2 & printf selected"]);
    let now = Instant::now();
    assert_eq!(capture_command(command, Duration::from_millis(40)), "");
    assert!(now.elapsed() < Duration::from_secs(1));
}
