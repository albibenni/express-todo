use express_todo::domain::TaskDraft;

#[test]
fn builds_a_scheduled_task_with_todoists_reversed_priority_scale() {
    let task = TaskDraft {
        title: " Review chapter ".into(),
        description: "Read the notes".into(),
        schedule: "tomorrow at 10".into(),
        priority: 1,
        project_id: Some("study".into()),
        labels: vec!["reading".into()],
    }
    .validate()
    .unwrap();
    let json = serde_json::to_value(task).unwrap();
    assert_eq!(json["content"], "Review chapter");
    assert_eq!(json["priority"], 4);
    assert_eq!(json["due_string"], "tomorrow at 10");
    assert_eq!(json["project_id"], "study");
    assert_eq!(json["labels"], serde_json::json!(["reading"]));
}

#[test]
fn rejects_empty_titles_and_invalid_priorities() {
    for (title, priority) in [(" ", 4), ("Valid", 0), ("Valid", 5)] {
        assert!(
            TaskDraft {
                title: title.into(),
                priority,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }
}

#[test]
fn leaves_inbox_and_no_date_to_todoist_defaults() {
    let task = TaskDraft {
        title: "Milk".into(),
        priority: 4,
        ..Default::default()
    }
    .validate()
    .unwrap();
    let json = serde_json::to_value(task).unwrap();
    assert!(json.get("due_string").is_none());
    assert!(json.get("project_id").is_none());
    assert_eq!(json["priority"], 1);
}
