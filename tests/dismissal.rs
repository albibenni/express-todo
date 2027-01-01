use express_todo::dismissal::FocusDismissal;

#[test]
fn dismisses_once_when_an_activated_window_loses_focus() {
    let mut focus = FocusDismissal::default();
    assert!(
        !focus.update(false, false),
        "startup is not an outside click"
    );
    assert!(!focus.update(true, false));
    assert!(focus.update(false, false));
    assert!(
        !focus.update(false, false),
        "duplicate inactive events must not re-dismiss"
    );
}

#[test]
fn browser_authorization_can_take_focus_without_dismissing_the_dialog() {
    let mut focus = FocusDismissal::default();
    focus.update(true, false);
    assert!(!focus.update(false, true));
    assert!(
        !focus.update(false, false),
        "finishing OAuth while the browser is focused must not dismiss"
    );
    focus.update(true, false);
    assert!(
        focus.update(false, false),
        "normal dismissal resumes after returning to the app"
    );
}
