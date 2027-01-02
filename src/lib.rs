pub mod api;
pub mod auth;
pub mod calendar;
pub mod composer;
pub mod desktop;
pub mod dismissal;
pub mod domain;
pub mod instance;
pub mod projects;
pub mod scheduling;
pub mod service;
pub mod ui {
    slint::include_modules!();
}
