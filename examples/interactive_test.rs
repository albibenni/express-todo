//! Visible, self-contained UI smoke test. Run on a desktop with:
//! cargo run --example interactive_test
use express_todo::ui::MainWindow;
use slint::{ComponentHandle, platform::WindowEvent};
use std::{cell::RefCell, fs::File, io::BufWriter, rc::Rc, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = MainWindow::new()?;
    ui.set_ready(true);
    ui.set_status("Interactive test: sample data only".into());
    let result = Rc::new(RefCell::new(None::<Result<(), String>>));
    let submitted = Rc::new(std::cell::Cell::new(false));
    let signal = submitted.clone();
    ui.on_submit(move || signal.set(true));
    ui.show()?;

    let weak = ui.as_weak();
    let outcome = result.clone();
    slint::Timer::single_shot(Duration::from_millis(500), move || {
        let ui = weak.upgrade().expect("test window");
        for character in "Review notes".chars() {
            let text = character.to_string().into();
            ui.window().dispatch_event(WindowEvent::KeyPressed { text });
        }
        let check = (|| -> Result<(), String> {
            if ui.get_task_title() != "Review notes" {
                return Err(format!("Typing failed: {:?}", ui.get_task_title()));
            }
            if !ui.get_can_submit() {
                return Err("Task should be ready to submit".into());
            }
            let pixels = ui.window().take_snapshot().map_err(|e| e.to_string())?;
            let file = File::create("interactive-test.png").map_err(|e| e.to_string())?;
            let mut encoder =
                png::Encoder::new(BufWriter::new(file), pixels.width(), pixels.height());
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .write_header()
                .and_then(|mut writer| writer.write_image_data(pixels.as_bytes()))
                .map_err(|e| e.to_string())?;
            ui.window()
                .dispatch_event(WindowEvent::KeyPressed { text: "\n".into() });
            if !submitted.get() {
                return Err("Enter did not submit the task".into());
            }
            Ok(())
        })();
        *outcome.borrow_mut() = Some(check);
        ui.hide().ok();
        slint::quit_event_loop().ok();
    });
    slint::run_event_loop_until_quit()?;
    match result.borrow_mut().take() {
        Some(Ok(())) => {
            println!("Interactive test passed; screenshot: interactive-test.png");
            Ok(())
        }
        Some(Err(error)) => Err(error.into()),
        None => Err("Test window closed before the test completed".into()),
    }
}
