use chrono::NaiveDate;
use express_todo::scheduling::{ScheduleState, parse_shortcut};

fn date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
}

#[test]
fn removing_a_shortcut_restores_the_schedule_unless_manually_overridden() {
    let mut schedule = ScheduleState::default();
    schedule.set_explicit("tomorrow".into());
    schedule.update_title("Review 1w", date("2027-01-02"));
    assert_eq!(schedule.value(), "2027-01-09");
    schedule.update_title("Review", date("2027-01-02"));
    assert_eq!(schedule.value(), "tomorrow");
    schedule.update_title("Review 1w", date("2027-01-02"));
    schedule.set_explicit("2027-02-10".into());
    schedule.update_title("Review", date("2027-01-02"));
    assert_eq!(schedule.value(), "2027-02-10");
}

#[test]
fn trailing_shortcut_schedules_the_task_and_cleans_its_title() {
    let parsed = parse_shortcut("Review notes 2d  ", date("2027-01-02")).unwrap();
    assert_eq!(parsed.title, "Review notes");
    assert_eq!(parsed.date, date("2027-01-04"));
    assert_eq!(parsed.token, "2d");
}

#[test]
fn calendar_offsets_handle_month_ends_and_reject_literal_title_text() {
    for (title, today, expected) in [
        ("Invoice 1m", "2027-01-31", "2027-02-28"),
        ("Invoice 1M", "2028-01-31", "2028-02-29"),
        ("Plan 2W", "2027-12-25", "2028-01-08"),
        ("Plan 2d 3w", "2027-01-02", "2027-01-23"),
        ("Plan\u{2003}1d", "2027-01-02", "2027-01-03"),
    ] {
        assert_eq!(
            parse_shortcut(title, date(today)).unwrap().date,
            date(expected)
        );
    }
    for title in [
        "phase2d",
        "Task 2 d",
        "Task 2.5w",
        "Task 0d",
        "Task -2d",
        "Task 2w.",
        "Task 01d",
        "Task 999999999999999999m",
        "Task 4294967295d",
        "Task 4294967295m",
        "Task 1d more",
    ] {
        assert!(
            parse_shortcut(title, date("2027-01-02")).is_none(),
            "{title}"
        );
    }
    assert!(parse_shortcut("Task 1d", date("9999-12-31")).is_none());
}

#[test]
fn unchanged_shortcuts_stay_pinned_across_midnight_and_explicit_clear() {
    let mut schedule = ScheduleState::default();
    schedule.update_title("Review 1d", date("2027-01-02"));
    schedule.update_title("Review notes 1d", date("2027-01-03"));
    assert_eq!(schedule.value(), "2027-01-03");
    assert_eq!(schedule.title(), "Review notes");
    schedule.set_explicit(String::new());
    schedule.update_title("Review 1d", date("2027-01-03"));
    assert_eq!(schedule.value(), "");
    schedule.update_title("Review 2d", date("2027-01-03"));
    assert_eq!(schedule.value(), "2027-01-05");
    schedule.update_title("Review", date("2027-01-03"));
    assert_eq!(schedule.value(), "");
    schedule.update_title("2d", date("2027-01-03"));
    assert_eq!(schedule.title(), "");
}
