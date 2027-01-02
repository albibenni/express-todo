use express_todo::ui::{MainWindow, Theme};
use i_slint_backend_testing::{AccessibleRole, ElementQuery};
use slint::ComponentHandle;

#[test]
fn calendar_opens_and_escape_preserves_the_schedule_and_task_draft() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    ui.set_schedule("2027-01-09".into());
    ui.set_task_title("Review".into());
    ui.show().unwrap();
    let closed = std::rc::Rc::new(std::cell::Cell::new(false));
    let signal = closed.clone();
    ui.on_request_close(move || signal.set(true));
    ElementQuery::from_root(&ui)
        .match_accessible_label("Choose date")
        .find_first()
        .unwrap()
        .invoke_accessible_default_action();
    assert!(
        ElementQuery::from_root(&ui)
            .match_accessible_label("Clear date")
            .find_first()
            .is_some()
    );
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed {
            text: "\u{001b}".into(),
        });
    assert!(!closed.get());
    assert_eq!(ui.get_schedule(), "2027-01-09");
    assert_eq!(ui.get_task_title(), "Review");
    assert!(
        ElementQuery::from_root(&ui)
            .match_accessible_label("Clear date")
            .find_first()
            .is_none()
    );
    ui.hide().unwrap();
}

#[test]
fn connection_badge_and_account_button_share_a_vertical_center() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    ui.show().unwrap();
    let badge = ElementQuery::from_root(&ui)
        .match_accessible_label("Not connected")
        .find_first()
        .unwrap();
    let account = ElementQuery::from_root(&ui)
        .match_accessible_label("Account options")
        .find_first()
        .unwrap();
    let badge_center = badge.absolute_position().y + badge.size().height / 2.0;
    let account_center = account.absolute_position().y + account.size().height / 2.0;
    assert!(
        (badge_center - account_center).abs() < 0.5,
        "badge center {badge_center}, Account center {account_center}"
    );
    ui.hide().unwrap();
}

#[test]
fn fields_keep_accessible_names_when_their_placeholders_disappear() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    ui.show().unwrap();
    ui.set_task_title("Already populated".into());
    ui.set_description("A description".into());
    ui.set_schedule("tomorrow".into());
    for (name, role) in [
        ("Task name", AccessibleRole::TextInput),
        ("Description", AccessibleRole::TextInput),
        ("Schedule", AccessibleRole::TextInput),
        ("Project", AccessibleRole::Combobox),
        ("Priority", AccessibleRole::Combobox),
    ] {
        assert!(
            ElementQuery::from_root(&ui)
                .match_accessible_role(role)
                .match_accessible_label(name)
                .find_first()
                .is_some(),
            "Missing accessible field: {name}"
        );
    }
    ui.hide().unwrap();
}

#[test]
fn form_starts_empty_disconnected_and_exposes_a_valid_submit_action() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    ui.show().unwrap();
    assert_eq!(ui.get_task_title(), "");
    assert_eq!(ui.get_schedule(), "");
    assert!(!ui.get_ready());
    assert!(!ui.get_can_submit());
    ui.set_ready(true);
    ui.set_task_title("Review notes".into());
    assert!(ui.get_can_submit());
    ui.set_busy(true);
    assert!(!ui.get_can_submit());
    ui.set_busy(false);
    let submitted = std::rc::Rc::new(std::cell::Cell::new(false));
    let signal = submitted.clone();
    ui.on_submit(move || signal.set(true));
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: "\n".into() });
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyReleased { text: "\n".into() });
    assert!(
        submitted.get(),
        "Enter on the title should submit a ready task"
    );
    let closed = std::rc::Rc::new(std::cell::Cell::new(false));
    let signal = closed.clone();
    ui.on_request_close(move || signal.set(true));
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed {
            text: "\u{001b}".into(),
        });
    assert!(closed.get(), "Escape should request dismissal");
    ui.hide().unwrap();
}

#[test]
fn task_actions_support_accessibility_and_keyboard_without_bypassing_disabled_state() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    ui.show().unwrap();
    let submitted = std::rc::Rc::new(std::cell::Cell::new(0));
    let signal = submitted.clone();
    ui.on_submit(move || signal.set(signal.get() + 1));
    let add = ElementQuery::from_root(&ui)
        .match_accessible_role(AccessibleRole::Button)
        .match_accessible_label("Add task")
        .find_first()
        .unwrap();
    assert!(add.size().height >= 40.0);
    add.invoke_accessible_default_action();
    assert_eq!(submitted.get(), 0);
    ui.set_ready(true);
    ui.set_task_title("Review".into());
    add.invoke_accessible_default_action();
    assert_eq!(submitted.get(), 1);
    add.mock_single_click(slint::platform::PointerEventButton::Left);
    assert_eq!(submitted.get(), 2);
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: " ".into() });
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyReleased { text: " ".into() });
    assert_eq!(
        submitted.get(),
        3,
        "Space activates the focused button once"
    );
    ui.set_busy(true);
    add.invoke_accessible_default_action();
    assert_eq!(
        submitted.get(),
        3,
        "busy actions must remain disabled for assistive technology"
    );
    ui.hide().unwrap();
}

#[test]
fn escape_dismisses_account_options_before_closing_the_task() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    ui.show().unwrap();
    let closed = std::rc::Rc::new(std::cell::Cell::new(false));
    let signal = closed.clone();
    ui.on_request_close(move || signal.set(true));
    ElementQuery::from_root(&ui)
        .match_accessible_role(AccessibleRole::Button)
        .match_accessible_label("Account options")
        .find_first()
        .unwrap()
        .invoke_accessible_default_action();
    assert!(
        ElementQuery::from_root(&ui)
            .match_accessible_label("Forget connection")
            .find_first()
            .is_some()
    );
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed {
            text: "\u{001b}".into(),
        });
    assert!(
        !closed.get(),
        "Escape must dismiss the popover without losing the task draft"
    );
    assert!(
        ElementQuery::from_root(&ui)
            .match_accessible_label("Forget connection")
            .find_first()
            .is_none()
    );
    ui.hide().unwrap();
}

fn luminance(color: slint::Color) -> f64 {
    let linear = |channel: u8| {
        let channel = f64::from(channel) / 255.0;
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.red()) + 0.7152 * linear(color.green()) + 0.0722 * linear(color.blue())
}

fn contrast(a: slint::Color, b: slint::Color) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn palette_meets_text_and_control_contrast_thresholds() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    let theme = ui.global::<Theme>();
    for background in [theme.get_canvas(), theme.get_surface(), theme.get_field()] {
        assert!(contrast(theme.get_text(), background) >= 4.5);
        assert!(contrast(theme.get_muted(), background) >= 4.5);
        assert!(contrast(theme.get_border(), background) >= 3.0);
        assert!(contrast(theme.get_focus(), background) >= 3.0);
    }
    for background in [
        theme.get_accent(),
        theme.get_accent_hover(),
        theme.get_accent_pressed(),
    ] {
        assert!(contrast(theme.get_on_accent(), background) >= 4.5);
    }
    assert!(contrast(theme.get_disabled_text(), theme.get_disabled_surface()) >= 4.5);
}

#[test]
fn status_changes_stay_accessible_and_actions_fit_a_small_window() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    ui.show().unwrap();
    ui.window().set_size(slint::LogicalSize::new(640.0, 500.0));
    ui.set_status("Connection failed. Retry when your network is available.".into());
    let status = ElementQuery::from_root(&ui)
        .match_accessible_label("Connection failed. Retry when your network is available.")
        .find_first()
        .unwrap();
    assert_eq!(
        status.accessible_live_region(),
        Some(i_slint_backend_testing::AccessibleLiveness::Polite)
    );
    for label in [
        "Account options",
        "Check if exists",
        "Cancel",
        "Add task",
        "Connect Todoist",
    ] {
        let button = ElementQuery::from_root(&ui)
            .match_accessible_role(AccessibleRole::Button)
            .match_accessible_label(label)
            .find_first()
            .unwrap();
        let (position, size) = (button.absolute_position(), button.size());
        assert!(
            size.height >= 40.0 && size.width >= 40.0,
            "{label} needs an adequate pointer target"
        );
        assert!(position.x >= 0.0 && position.y >= 0.0);
        assert!(
            position.x + size.width <= 640.5,
            "{label} is clipped horizontally"
        );
        assert!(
            position.y + size.height <= 500.5,
            "{label} is clipped vertically"
        );
    }
    ui.hide().unwrap();
}
