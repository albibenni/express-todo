use chrono::NaiveDate;
use express_todo::{composer, ui::MainWindow};
use i_slint_backend_testing::ElementQuery;
use slint::{ComponentHandle, Model, ModelRc, VecModel};

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, 2).unwrap()
}

#[test]
fn title_shortcuts_update_the_visible_schedule_and_respect_calendar_overrides() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    ui.set_schedule("tomorrow".into());
    composer::bind(&ui, today);
    ui.set_task_title("Review 1w".into());
    ui.invoke_title_changed();
    assert_eq!(ui.get_schedule(), "2027-01-09");
    assert_eq!(ui.get_effective_title(), "Review");
    assert_eq!(ui.get_task_title(), "Review");
    ui.set_task_title("Review notes".into());
    assert_eq!(ui.get_schedule(), "2027-01-09");
    ui.invoke_select_date("2027-02-10".into());
    ui.set_task_title("Review".into());
    ui.invoke_title_changed();
    assert_eq!(ui.get_schedule(), "2027-02-10");
    ui.set_ready(true);
    ui.set_task_title("2d".into());
    ui.invoke_title_changed();
    assert!(!ui.get_can_submit());
}

fn key(ui: &MainWindow, text: impl Into<slint::SharedString>) {
    let text = text.into();
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
    ui.window()
        .dispatch_event(slint::platform::WindowEvent::KeyReleased { text: text.clone() });
}

#[test]
fn typing_a_shortcut_removes_it_and_keeps_the_date_while_editing() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    composer::bind(&ui, today);
    ui.show().unwrap();
    for text in ["T", "a", "s", "k", " ", "1", "d"] {
        key(&ui, text);
    }
    assert_eq!(ui.get_task_title(), "Task");
    assert_eq!(ui.get_schedule(), "2027-01-03");
    for text in [" ", "A"] {
        key(&ui, text);
    }
    assert_eq!(ui.get_task_title(), "Task A");
    assert_eq!(ui.get_schedule(), "2027-01-03");
    ui.hide().unwrap();
}

#[test]
fn project_keyboard_selection_filters_and_consumes_enter_before_submission() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    composer::bind(&ui, today);
    ui.set_ready(true);
    ui.set_projects(ModelRc::new(VecModel::from(vec![
        "Inbox".into(),
        "Work".into(),
        "Homework".into(),
    ])));
    ui.show().unwrap();
    let submitted = std::rc::Rc::new(std::cell::Cell::new(0));
    let signal = submitted.clone();
    ui.on_submit(move || signal.set(signal.get() + 1));
    for text in ["R", "é", "v", "i", "s", "e", "r", " ", "#", "w", "o"] {
        key(&ui, text);
    }
    assert_eq!(ui.get_project_suggestions().row_count(), 2);
    assert!(ui.get_project_suggestions_open());
    key(&ui, slint::platform::Key::DownArrow);
    assert_eq!(ui.get_suggestion_index(), 1);
    key(&ui, "\n");
    assert_eq!(submitted.get(), 0);
    assert_eq!(ui.get_project_index(), 2);
    assert_eq!(ui.get_task_title(), "Réviser");
    assert!(!ui.get_project_suggestions_open());
    key(&ui, "\n");
    assert_eq!(submitted.get(), 1);
    ui.hide().unwrap();
}

#[test]
fn calendar_keyboard_navigation_and_selection_update_the_schedule() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    ui.set_schedule("2028-01-31".into());
    composer::bind(&ui, today);
    ui.show().unwrap();
    ElementQuery::from_root(&ui)
        .match_accessible_label("Choose date")
        .find_first()
        .unwrap()
        .invoke_accessible_default_action();
    assert_eq!(ui.get_calendar_focus_date(), "2028-01-31");
    key(&ui, slint::platform::Key::PageDown);
    assert_eq!(ui.get_calendar_focus_date(), "2028-02-29");
    key(&ui, slint::platform::Key::RightArrow);
    assert_eq!(ui.get_calendar_focus_date(), "2028-03-01");
    key(&ui, "\n");
    assert_eq!(ui.get_schedule(), "2028-03-01");
    assert!(
        ElementQuery::from_root(&ui)
            .match_accessible_label("Clear date")
            .find_first()
            .is_none()
    );
    ui.hide().unwrap();
}

#[test]
fn project_pointer_selection_removes_only_the_token_under_the_caret() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    composer::bind(&ui, today);
    ui.set_ready(true);
    ui.set_projects(ModelRc::new(VecModel::from(vec![
        "Inbox".into(),
        "Research notes".into(),
    ])));
    ui.set_task_title("Réviser #res notes 2d".into());
    ui.show().unwrap();
    ui.invoke_focus_title(13);
    ui.invoke_query_projects();
    ElementQuery::from_root(&ui)
        .match_accessible_label("Select project: Research notes")
        .find_first()
        .unwrap()
        .mock_single_click(slint::platform::PointerEventButton::Left);
    assert_eq!(ui.get_task_title(), "Réviser notes");
    assert_eq!(ui.get_project_index(), 1);
    assert_eq!(ui.get_effective_title(), "Réviser notes");
    assert_eq!(ui.get_title_cursor(), 9);
    ui.hide().unwrap();
}

#[test]
fn escape_and_unmatched_projects_preserve_literal_title_text() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    composer::bind(&ui, today);
    ui.set_ready(true);
    ui.show().unwrap();
    let closed = std::rc::Rc::new(std::cell::Cell::new(false));
    let signal = closed.clone();
    ui.on_request_close(move || signal.set(true));
    for text in ["T", "a", "s", "k", " ", "#"] {
        key(&ui, text);
    }
    assert!(ui.get_project_suggestions_open());
    key(&ui, slint::platform::Key::Escape);
    assert!(!closed.get());
    assert!(!ui.get_project_suggestions_open());
    assert_eq!(ui.get_task_title(), "Task #");
    key(&ui, "z");
    assert!(!ui.get_project_suggestions_open());
    assert_eq!(ui.get_effective_title(), "Task #z");
    key(&ui, slint::platform::Key::Escape);
    assert!(closed.get());
    ui.hide().unwrap();
}

#[test]
fn keyboard_project_selection_stays_visible_when_the_suggestion_list_scrolls() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    composer::bind(&ui, today);
    ui.set_ready(true);
    ui.set_projects(ModelRc::new(VecModel::from(
        (0..12)
            .map(|i| format!("Project {i}").into())
            .collect::<Vec<_>>(),
    )));
    ui.show().unwrap();
    key(&ui, "#");
    for _ in 0..10 {
        key(&ui, slint::platform::Key::DownArrow);
    }
    let selected = ElementQuery::from_root(&ui)
        .match_accessible_label("Select project: Project 10")
        .find_first()
        .unwrap();
    assert!(
        selected.absolute_position().y + selected.size().height <= 392.0,
        "selected suggestion must fit the overlay"
    );
    key(&ui, "\n");
    assert_eq!(ui.get_project_index(), 10);
    ui.hide().unwrap();
}

#[test]
fn calendar_days_and_actions_fit_the_minimum_window_and_support_pointer_selection() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    composer::bind(&ui, today);
    ui.show().unwrap();
    ui.window().set_size(slint::LogicalSize::new(640.0, 500.0));
    ElementQuery::from_root(&ui)
        .match_accessible_label("Choose date")
        .find_first()
        .unwrap()
        .invoke_accessible_default_action();
    let names = ui
        .get_calendar_days()
        .iter()
        .map(|day| day.date.to_string())
        .chain([
            "Previous month".into(),
            "Next month".into(),
            "Schedule today".into(),
            "Clear date".into(),
            "Close calendar".into(),
        ])
        .collect::<Vec<_>>();
    for name in names {
        let element = ElementQuery::from_root(&ui)
            .match_accessible_label(&name)
            .find_first()
            .unwrap();
        let position = element.absolute_position();
        let size = element.size();
        assert!(
            position.x >= 0.0
                && position.y >= 0.0
                && position.x + size.width <= 640.0
                && position.y + size.height <= 500.0,
            "{name} must fit the minimum window: {position:?} {size:?}"
        );
        assert!(
            size.height >= 40.0 && size.width >= 40.0,
            "{name} must have a usable pointer target"
        );
    }
    ElementQuery::from_root(&ui)
        .match_accessible_label("2027-01-15")
        .find_first()
        .unwrap()
        .mock_single_click(slint::platform::PointerEventButton::Left);
    assert_eq!(ui.get_schedule(), "2027-01-15");
    ElementQuery::from_root(&ui)
        .match_accessible_label("Choose date")
        .find_first()
        .unwrap()
        .invoke_accessible_default_action();
    ElementQuery::from_root(&ui)
        .match_accessible_label("Clear date")
        .find_first()
        .unwrap()
        .invoke_accessible_default_action();
    assert_eq!(ui.get_schedule(), "");
    ElementQuery::from_root(&ui)
        .match_accessible_label("Choose date")
        .find_first()
        .unwrap()
        .invoke_accessible_default_action();
    ElementQuery::from_root(&ui)
        .match_accessible_label("Schedule today")
        .find_first()
        .unwrap()
        .invoke_accessible_default_action();
    assert_eq!(ui.get_schedule(), "2027-01-02");
    ui.hide().unwrap();
}
