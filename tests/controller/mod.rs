use super::*;

#[test]
fn reconnect_requires_fresh_metadata_before_tasks_can_be_submitted() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MainWindow::new().unwrap();
    let state = Mutex::new(State::default());
    let (sender, receiver) = mpsc::channel();
    let cancelled = AtomicBool::new(false);
    complete(&ui, &state, Ok(demo_outcome(Command::Load)), true);
    ui.set_task_title("Review".into());
    ui.set_project_index(1);
    assert!(ui.get_can_submit());

    // A task-check failure does not invalidate the current account metadata.
    start(
        &ui,
        &sender,
        &cancelled,
        Command::Matches("Review".into()),
        "Checking",
    );
    assert!(matches!(receiver.try_recv().unwrap(), Command::Matches(_)));
    complete(&ui, &state, Err(anyhow::anyhow!("Check failed")), false);
    assert!(ui.get_can_submit());

    start(&ui, &sender, &cancelled, Command::Connect, "Connecting");
    assert!(matches!(receiver.try_recv().unwrap(), Command::Connect));
    // New credentials may already be saved when the metadata request fails.
    complete(
        &ui,
        &state,
        Err(anyhow::anyhow!("Metadata fetch failed")),
        false,
    );
    assert!(!ui.get_ready());
    assert!(!ui.get_busy());
    assert!(!ui.get_can_submit());
    assert_eq!(ui.get_status(), "Metadata fetch failed");

    start(&ui, &sender, &cancelled, Command::Connect, "Connecting");
    assert!(matches!(receiver.try_recv().unwrap(), Command::Connect));
    complete(
        &ui,
        &state,
        Ok(Outcome::Ready {
            projects: vec![Project {
                id: "new-account-project".into(),
                name: "New project".into(),
                is_inbox_project: false,
            }],
            labels: vec![],
        }),
        false,
    );
    assert!(ui.get_can_submit());
    assert_eq!(ui.get_project_index(), 0);
    assert_eq!(state.lock().unwrap().projects[0].id, "new-account-project");
    assert_eq!(ui.get_projects().row_data(1).unwrap(), "New project");
    assert_eq!(ui.get_labels().row_count(), 0);
}
