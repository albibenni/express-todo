//! Capture only the app's sample-data rendering; never capture the desktop.
use express_todo::ui::{LabelChoice, MainWindow};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::{fs::File, io::BufWriter, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let disconnected = std::env::args().any(|arg| arg == "--disconnected");
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "docs/dialog.png".into());
    let ui = MainWindow::new()?;
    slint::set_xdg_app_id("io.albibenni.ExpressTodo")?;
    ui.set_task_title("Review chapter".into());
    ui.set_schedule("tomorrow at 10".into());
    ui.set_description("Read the notes and prepare a short summary.".into());
    ui.set_projects(ModelRc::new(VecModel::from(vec![
        "Inbox".into(),
        "Study".into(),
    ])));
    ui.set_project_index(1);
    ui.set_priority_index(1);
    ui.set_labels(ModelRc::new(VecModel::from(vec![LabelChoice {
        name: "reading".into(),
        selected: true,
    }])));
    ui.set_label_count(1);
    ui.set_ready(true);
    ui.set_status("Ready · credentials stay in your desktop keyring.".into());
    if disconnected {
        ui.set_ready(false);
        ui.set_project_index(0);
        ui.set_label_count(0);
        ui.set_status("Connect Todoist once. Credentials stay in the desktop keyring.".into());
    }
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(500), move || {
        let ui = weak.upgrade().expect("screenshot window");
        let pixels = ui
            .window()
            .take_snapshot()
            .expect("software-rendered snapshot");
        let mut encoder = png::Encoder::new(
            BufWriter::new(File::create(path).expect("screenshot file")),
            pixels.width(),
            pixels.height(),
        );
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .expect("PNG header")
            .write_image_data(pixels.as_bytes())
            .expect("PNG pixels");
        ui.hide().expect("hide screenshot window");
        slint::quit_event_loop().expect("quit screenshot renderer");
    });
    ui.run()?;
    Ok(())
}
