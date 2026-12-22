use eframe::egui;

fn main() -> eframe::Result {
    eframe::run_native(
        "XFAnimRS",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 480.0]),
            ..Default::default()
        },
        Box::new(|_| Ok(Box::<XFAnimApp>::default())),
    )
}

struct XFAnimApp {}

impl Default for XFAnimApp {
    fn default() -> Self {
        Self {}
    }
}

impl eframe::App for XFAnimApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("XFAnimRS");
        });
    }
}
