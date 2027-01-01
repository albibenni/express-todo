use express_todo::ui::MainWindow;
use slint::ComponentHandle;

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
