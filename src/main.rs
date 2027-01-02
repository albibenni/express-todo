use anyhow::{Context, Result};
use express_todo::{
    auth::{Keyring, Secrets},
    composer, desktop,
    dismissal::FocusDismissal,
    domain::{Due, Label, Project, Task, TaskDraft, TaskPayload},
    instance::{self, Instance},
    service::{Command, Outcome, Service},
    ui::{LabelChoice, MainWindow, MatchRow},
};
use slint::winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::{
    io::Read,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};

#[derive(Default)]
struct State {
    projects: Vec<Project>,
    pending: Option<(TaskPayload, String)>,
    closing: bool,
    dismissed: bool,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Express Todo: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "Express Todo {}\n\nUsage: express-todo [--blank] [--demo] [--smoke-test]\n\nA second invocation closes the running dialog.\n--blank       Skip selected-text capture\n--demo        Use sample data; never access Todoist or the keyring\n--smoke-test  Render a demo dialog and exit automatically\n--dismiss     Dismiss existing dialogs without launching one (Hyprland click hook)\n--version     Print the application version",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--version") {
        println!("express-todo {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args == ["--dismiss"] {
        let project = directories::ProjectDirs::from("io", "albibenni", "express-todo")
            .context("Cannot find your application cache directory.")?;
        for runtime in ["runtime", "demo-runtime"] {
            instance::dismiss(&project.cache_dir().join(runtime))?;
        }
        return Ok(());
    }
    anyhow::ensure!(
        args.iter()
            .all(|arg| matches!(arg.as_str(), "--blank" | "--demo" | "--smoke-test")),
        "Unknown argument. Use --help."
    );
    let smoke = args.iter().any(|arg| arg == "--smoke-test");
    let demo = smoke || args.iter().any(|arg| arg == "--demo");
    let directory = directories::ProjectDirs::from("io", "albibenni", "express-todo")
        .context("Cannot find your application cache directory.")?
        .cache_dir()
        .join(if demo { "demo-runtime" } else { "runtime" });
    let primary = match instance::acquire(&directory)? {
        Instance::Secondary => return Ok(()),
        Instance::Primary(primary) => primary,
    };
    // Capture before the dialog takes focus. Never copy or read the regular clipboard.
    let title = if demo {
        "Review chapter".into()
    } else if args.iter().any(|arg| arg == "--blank") {
        String::new()
    } else {
        desktop::selection()
    };
    let ui = MainWindow::new()?;
    slint::set_xdg_app_id("io.albibenni.ExpressTodo")?;
    ui.set_task_title(title.into());
    composer::bind(&ui, || chrono::Local::now().date_naive());
    let state = Arc::new(Mutex::new(State::default()));
    let cancelled = Arc::new(AtomicBool::new(false));
    let (sender, receiver) = mpsc::channel::<Command>();
    let weak = ui.as_weak();
    let worker_state = state.clone();
    let worker_cancel = cancelled.clone();
    std::thread::spawn(move || {
        let mut service: Option<Service> = None;
        while let Ok(command) = receiver.recv() {
            let result = if demo {
                Ok(demo_outcome(command))
            } else if matches!(command, Command::Forget) && service.is_none() {
                Keyring.clear().map(|()| Outcome::Forgotten)
            } else {
                (|| {
                    if service.is_none() {
                        service = Some(Service::new()?);
                    }
                    service
                        .as_mut()
                        .expect("service initialized")
                        .perform(command, &worker_cancel)
                })()
            };
            let state = worker_state.clone();
            let _ = weak.upgrade_in_event_loop(move |ui| complete(&ui, &state, result, demo));
        }
    });

    {
        let weak = ui.as_weak();
        let state = state.clone();
        let cancel = cancelled.clone();
        ui.on_request_close(move || {
            if let Some(ui) = weak.upgrade() {
                request_close(&ui, &state, &cancel);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.window().on_close_requested(move || {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_request_close();
            }
            slint::CloseRequestResponse::KeepWindowShown
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let cancel = cancelled.clone();
        ui.on_dismiss_on_blur(move || {
            if let Some(ui) = weak.upgrade() {
                if ui.get_keep_open_on_blur() {
                    return;
                }
                if ui.get_busy() {
                    {
                        let mut state = state.lock().expect("UI state");
                        state.closing = true;
                        state.dismissed = true;
                    }
                    cancel.store(true, Ordering::Relaxed);
                    // Finish any token rotation / submission before exiting, with
                    // no window left on screen and no persistent background service.
                    let _ = ui.hide();
                } else {
                    request_close(&ui, &state, &cancel);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let mut focus = FocusDismissal::default();
        ui.window().on_winit_window_event(move |_, event| {
            if let WindowEvent::Focused(active) = event
                && let Some(ui) = weak.upgrade()
                && focus.update(
                    *active,
                    ui.get_keep_open_on_blur()
                        || (cfg!(target_os = "linux")
                            && std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()),
                )
            {
                // Defer hiding until winit has released its reference to the window.
                let weak = ui.as_weak();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.invoke_dismiss_on_blur();
                    }
                });
            }
            EventResult::Propagate
        });
    }
    {
        let weak = ui.as_weak();
        let sender = sender.clone();
        let cancel = cancelled.clone();
        ui.on_connect(move || {
            if let Some(ui) = weak.upgrade() {
                start(
                    &ui,
                    &sender,
                    &cancel,
                    Command::Connect,
                    "Authorize in your browser. Waiting up to 3 minutes…",
                );
            }
        });
    }
    {
        let weak = ui.as_weak();
        let sender = sender.clone();
        let cancel = cancelled.clone();
        ui.on_forget(move || {
            if let Some(ui) = weak.upgrade() {
                start(
                    &ui,
                    &sender,
                    &cancel,
                    Command::Forget,
                    "Removing local credentials…",
                );
            }
        });
    }
    {
        let weak = ui.as_weak();
        let sender = sender.clone();
        let cancel = cancelled.clone();
        ui.on_check(move || {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_title_changed();
                if !ui.get_can_submit() {
                    return;
                }
                start(
                    &ui,
                    &sender,
                    &cancel,
                    Command::Matches(ui.get_effective_title().to_string()),
                    "Checking active tasks…",
                );
            }
        });
    }
    {
        let weak = ui.as_weak();
        let sender = sender.clone();
        let cancel = cancelled.clone();
        let state = state.clone();
        ui.on_submit(move || {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_title_changed();
                if !ui.get_can_submit() {
                    return;
                }
                let mut state = state.lock().expect("UI state");
                let project_id = ui
                    .get_project_index()
                    .checked_sub(1)
                    .and_then(|index| usize::try_from(index).ok())
                    .and_then(|index| state.projects.get(index))
                    .map(|project| project.id.clone());
                let draft = TaskDraft {
                    title: ui.get_effective_title().to_string(),
                    description: ui.get_description().to_string(),
                    schedule: ui.get_schedule().to_string(),
                    priority: (ui.get_priority_index() + 1) as u8,
                    project_id,
                    labels: ui
                        .get_labels()
                        .iter()
                        .filter(|label| label.selected)
                        .map(|label| label.name.to_string())
                        .collect(),
                };
                match draft.validate() {
                    Ok(payload) => {
                        let id = state
                            .pending
                            .as_ref()
                            .filter(|(previous, _)| previous == &payload)
                            .map(|(_, id)| id.clone())
                            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
                        state.pending = Some((payload.clone(), id.clone()));
                        drop(state);
                        start(
                            &ui,
                            &sender,
                            &cancel,
                            Command::Add(payload, id),
                            "Adding task…",
                        );
                    }
                    Err(error) => ui.set_status(error.to_string().into()),
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_toggle_label(move |index, selected| {
            if let Some(ui) = weak.upgrade() {
                let labels = ui.get_labels();
                if let Ok(index) = usize::try_from(index)
                    && let Some(mut label) = labels.row_data(index)
                {
                    label.selected = selected;
                    labels.set_row_data(index, label);
                    ui.set_label_count(labels.iter().filter(|label| label.selected).count() as i32);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_open_match(move |id| {
            if !id.is_empty()
                && id.chars().all(|c| c.is_ascii_alphanumeric())
                && webbrowser::open(&format!("https://app.todoist.com/app/task/{id}")).is_err()
                && let Some(ui) = weak.upgrade()
            {
                ui.set_status("Could not open your browser.".into());
            }
        });
    }
    // Blocking socket accept: no idle polling, and no global shortcut service.
    let listener = primary.listener.try_clone()?;
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
            let mut command = [0];
            if stream.read_exact(&mut command).is_ok() {
                match command[0] {
                    b'T' => {
                        let _ = weak.upgrade_in_event_loop(|ui| ui.invoke_request_close());
                    }
                    b'D' => {
                        let _ = weak.upgrade_in_event_loop(|ui| ui.invoke_dismiss_on_blur());
                    }
                    _ => (),
                }
            }
        }
    });
    start(
        &ui,
        &sender,
        &cancelled,
        Command::Load,
        "Loading Todoist connection…",
    );
    if smoke {
        let weak = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(700), move || {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_request_close();
            }
        });
    }
    ui.show()?;
    // A dismissed window can briefly wait for an in-flight write/credential save.
    // The worker completion explicitly quits; idle dismissal quits immediately.
    slint::run_event_loop_until_quit()?;
    cancelled.store(true, Ordering::Relaxed);
    drop(primary);
    Ok(())
}

fn start(
    ui: &MainWindow,
    sender: &mpsc::Sender<Command>,
    cancelled: &AtomicBool,
    command: Command,
    status: &str,
) {
    if ui.get_busy() {
        return;
    }
    cancelled.store(false, Ordering::Relaxed);
    if matches!(&command, Command::Connect) {
        // Reconnecting can replace the account before metadata loading succeeds.
        // Only a Ready outcome can make those projects and labels usable again.
        ui.set_ready(false);
    }
    ui.set_keep_open_on_blur(matches!(&command, Command::Connect));
    ui.set_busy(true);
    ui.set_status(status.into());
    if sender.send(command).is_err() {
        ui.set_busy(false);
        ui.set_keep_open_on_blur(false);
        ui.set_status("The background worker stopped. Close the dialog and reopen it.".into());
    }
}

fn request_close(ui: &MainWindow, state: &Mutex<State>, cancel: &AtomicBool) {
    if ui.get_busy() {
        state.lock().expect("UI state").closing = true;
        cancel.store(true, Ordering::Relaxed);
        ui.set_status("Finishing the current request before closing…".into());
    } else {
        let _ = ui.hide();
        let _ = slint::quit_event_loop();
    }
}

fn complete(ui: &MainWindow, state: &Mutex<State>, result: Result<Outcome>, demo: bool) {
    ui.set_busy(false);
    ui.set_keep_open_on_blur(false);
    if state.lock().expect("UI state").dismissed {
        if let Err(error) = &result {
            eprintln!("Express Todo: {error}");
        }
        let _ = slint::quit_event_loop();
        return;
    }
    if state.lock().expect("UI state").closing {
        if let Err(error) = &result {
            state.lock().expect("UI state").closing = false;
            // Report ambiguous submissions / keyring persistence failures rather than
            // silently dismissing a task whose final state is not known.
            if error.to_string() != "Authorization cancelled." {
                ui.set_status(format!("{error} Press Escape again to close.").into());
                return;
            }
        }
        let _ = ui.hide();
        let _ = slint::quit_event_loop();
        return;
    }
    match result {
        Err(error) => ui.set_status(error.to_string().into()),
        Ok(Outcome::Disconnected) => {
            ui.set_ready(false);
            ui.set_status("Connect Todoist once. Credentials stay in the desktop keyring.".into());
        }
        Ok(Outcome::Forgotten) => {
            ui.set_ready(false);
            ui.set_status("Local credentials removed. Revoke server access in Todoist Settings → Integrations.".into());
        }
        Ok(Outcome::Ready { projects, labels }) => {
            let names: Vec<SharedString> = std::iter::once("Inbox".into())
                .chain(projects.iter().map(|p| p.name.clone().into()))
                .collect();
            ui.set_projects(ModelRc::new(VecModel::from(names)));
            ui.set_project_index(0);
            state.lock().expect("UI state").projects = projects;
            ui.set_labels(ModelRc::new(VecModel::from(
                labels
                    .into_iter()
                    .map(|l| LabelChoice {
                        name: l.name.into(),
                        selected: false,
                    })
                    .collect::<Vec<_>>(),
            )));
            ui.set_label_count(0);
            ui.set_ready(true);
            ui.invoke_query_projects();
            ui.set_status(
                if demo {
                    "DEMO — sample data; tasks are never sent."
                } else {
                    "Ready · type 2d / 1w / 1m or #project in the title, or choose a calendar date."
                }
                .into(),
            );
        }
        Ok(Outcome::Matches(tasks)) => {
            let state = state.lock().expect("UI state");
            let matches: Vec<_> = tasks
                .into_iter()
                .map(|task| {
                    let project = state
                        .projects
                        .iter()
                        .find(|p| p.id == task.project_id)
                        .map(|p| p.name.as_str())
                        .unwrap_or("Inbox");
                    let due = task
                        .due
                        .map(|due| {
                            if due.string.is_empty() {
                                due.date
                            } else {
                                due.string
                            }
                        })
                        .unwrap_or_else(|| "No date".into());
                    MatchRow {
                        id: task.id.into(),
                        title: task.content.into(),
                        detail: format!("{project} · {due}").into(),
                    }
                })
                .collect();
            ui.set_status(format!("{} matching active tasks found.", matches.len()).into());
            let any = !matches.is_empty();
            ui.set_matches(ModelRc::new(VecModel::from(matches)));
            if any {
                ui.invoke_show_matches();
            }
        }
        Ok(Outcome::Added) => {
            let _ = ui.hide();
            let _ = slint::quit_event_loop();
        }
    }
}

fn demo_outcome(command: Command) -> Outcome {
    match command {
        Command::Forget => Outcome::Forgotten,
        Command::Matches(title) => Outcome::Matches(vec![Task {
            id: "sample".into(),
            content: title,
            project_id: "study".into(),
            due: Some(Due {
                string: "tomorrow".into(),
                date: String::new(),
            }),
        }]),
        Command::Add(..) => Outcome::Added,
        _ => Outcome::Ready {
            projects: vec![
                Project {
                    id: "study".into(),
                    name: "Study".into(),
                    is_inbox_project: false,
                },
                Project {
                    id: "work".into(),
                    name: "Work".into(),
                    is_inbox_project: false,
                },
            ],
            labels: vec![
                Label {
                    name: "reading".into(),
                },
                Label {
                    name: "focus".into(),
                },
            ],
        },
    }
}

#[cfg(test)]
#[path = "../tests/controller/mod.rs"]
mod tests;
