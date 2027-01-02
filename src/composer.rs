use crate::{
    calendar::{month_days, shift_days, shift_months},
    projects::project_query,
    scheduling::ScheduleState,
    ui::{CalendarDay, MainWindow, ProjectSuggestion},
};
use chrono::{Datelike, NaiveDate};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// Wire local editing only: no account access, network, or worker state.
pub fn bind(ui: &MainWindow, today: impl Fn() -> NaiveDate + 'static) {
    let today = Rc::new(today);
    let schedule = Rc::new(RefCell::new(ScheduleState::default()));
    schedule
        .borrow_mut()
        .set_explicit(ui.get_schedule().to_string());
    {
        let weak = ui.as_weak();
        let schedule = schedule.clone();
        let today = today.clone();
        ui.on_title_changed(move || {
            if let Some(ui) = weak.upgrade() {
                let mut schedule = schedule.borrow_mut();
                let title = ui.get_task_title();
                schedule.update_title(&title, today());
                let consumed =
                    (schedule.title() != title.trim()).then(|| schedule.title().to_owned());
                if consumed.is_some() {
                    let value = schedule.value().to_owned();
                    schedule.set_explicit(value);
                }
                render_schedule(&ui, &schedule);
                drop(schedule);
                if let Some(title) = consumed {
                    ui.set_task_title(title.into());
                }
                refresh_projects(&ui);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let schedule = schedule.clone();
        ui.on_schedule_edited(move |value| {
            if let Some(ui) = weak.upgrade() {
                let mut schedule = schedule.borrow_mut();
                schedule.set_explicit(value.to_string());
                render_schedule(&ui, &schedule);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_query_projects(move || {
            if let Some(ui) = weak.upgrade() {
                refresh_projects(&ui);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_choose_project(move |index| {
            if let Some(ui) = weak.upgrade() {
                if ui.get_busy() || !ui.get_ready() {
                    return;
                }
                let title = ui.get_task_title();
                let Some(query) = project_query(&title, ui.get_title_cursor().max(0) as usize)
                else {
                    return;
                };
                let names: Vec<String> = ui
                    .get_projects()
                    .iter()
                    .map(|name| name.to_string())
                    .collect();
                if !query.matches(&names).contains(&(index as usize)) {
                    return;
                }
                let (title, caret) = query.accept(&title);
                ui.set_project_index(index);
                ui.set_task_title(title.into());
                ui.invoke_title_changed();
                ui.invoke_focus_title(caret as i32);
                ui.set_project_suggestions_open(false);
            }
        });
    }
    let calendar_date = Rc::new(Cell::new(today()));
    {
        let weak = ui.as_weak();
        let calendar_date = calendar_date.clone();
        let today = today.clone();
        ui.on_open_calendar(move || {
            if let Some(ui) = weak.upgrade() {
                let now = today();
                let schedule = ui.get_schedule();
                let initial = NaiveDate::parse_from_str(&schedule, "%Y-%m-%d")
                    .ok()
                    .filter(|date| (1..=9999).contains(&date.year()))
                    .or_else(|| match schedule.as_str() {
                        "tomorrow" => shift_days(now, 1),
                        _ => None,
                    })
                    .unwrap_or(now);
                calendar_date.set(initial);
                render_calendar(&ui, initial, now);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let calendar_date = calendar_date.clone();
        let today = today.clone();
        ui.on_calendar_move(move |days| {
            if let Some(ui) = weak.upgrade()
                && let Some(date) = shift_days(calendar_date.get(), i64::from(days))
            {
                calendar_date.set(date);
                render_calendar(&ui, date, today());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let today = today.clone();
        ui.on_calendar_month_move(move |months| {
            if let Some(ui) = weak.upgrade()
                && let Some(date) = shift_months(calendar_date.get(), months)
            {
                calendar_date.set(date);
                render_calendar(&ui, date, today());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_select_date(move |date| {
            if let Some(ui) = weak.upgrade()
                && !ui.get_busy()
                && let Ok(parsed) = NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                && (1..=9999).contains(&parsed.year())
            {
                ui.invoke_set_schedule(parsed.to_string().into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_calendar_today(move || {
            if let Some(ui) = weak.upgrade()
                && !ui.get_busy()
            {
                ui.invoke_set_schedule(today().to_string().into());
            }
        });
    }
    ui.invoke_title_changed();
}

fn render_schedule(ui: &MainWindow, schedule: &ScheduleState) {
    ui.set_schedule(schedule.value().into());
    ui.set_effective_title(schedule.title().into());
    ui.set_title_valid(!schedule.title().is_empty());
    ui.set_shortcut_preview(schedule.preview().into());
}

fn refresh_projects(ui: &MainWindow) {
    let title = ui.get_task_title();
    let names: Vec<String> = ui
        .get_projects()
        .iter()
        .map(|name| name.to_string())
        .collect();
    let suggestions: Vec<ProjectSuggestion> =
        project_query(&title, ui.get_title_cursor().max(0) as usize)
            .filter(|_| ui.get_title_cursor() == ui.get_title_anchor())
            .map(|query| {
                query
                    .matches(&names)
                    .into_iter()
                    .map(|index| ProjectSuggestion {
                        name: names[index].as_str().into(),
                        project_index: index as i32,
                    })
                    .collect()
            })
            .unwrap_or_default();
    ui.set_project_suggestions_open(ui.get_ready() && !ui.get_busy() && !suggestions.is_empty());
    ui.set_suggestion_index(0);
    ui.set_project_suggestions(ModelRc::new(VecModel::from(suggestions)));
}

fn render_calendar(ui: &MainWindow, focused: NaiveDate, today: NaiveDate) {
    ui.set_calendar_month(focused.format("%B %Y").to_string().into());
    ui.set_calendar_focus_date(focused.to_string().into());
    let schedule = ui.get_schedule();
    let days: Vec<CalendarDay> = month_days(focused)
        .into_iter()
        .map(|date| {
            date.map_or_else(CalendarDay::default, |date| CalendarDay {
                date: date.to_string().into(),
                day: date.day().to_string().into(),
                in_month: date.month() == focused.month(),
                selected: date.to_string() == schedule.as_str(),
                today: date == today,
            })
        })
        .collect();
    ui.set_calendar_days(ModelRc::new(VecModel::from(days)));
}
