use eframe::egui;

struct Task {
    title: String,
    notes: String,
}
#[derive(Default)]
struct TodoApp {
    tasks: Vec<Task>,
    new_title: String,
    new_notes: String,
}

impl eframe::App for TodoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        ui.heading("TODO list");
        ui.horizontal(|ui| {
            ui.label("title:");
            ui.text_edit_singleline(&mut self.new_title);
        });

        ui.label("notes:");
        ui.text_edit_multiline(&mut self.new_notes);

        if ui.button("add task").clicked() && !self.new_title.trim().is_empty() {
            self.tasks.push(Task {
                title: self.new_title.trim().to_string(),
                notes: self.new_notes.trim().to_string(),
            });

            self.new_title.clear();
            self.new_notes.clear();
        }

        ui.separator();

        let mut to_delete = None;
        for (i, task) in self.tasks.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.strong(&task.title);
                if ui.button("delete").clicked() {
                    to_delete = Some(i);
                }
            });

            if !task.notes.is_empty() {
                ui.label(&task.notes);
            }
        }
        if let Some(i) = to_delete {
            self.tasks.remove(i);
        }
    }
}

fn main() {
    let options = eframe::NativeOptions::default();
    let result = eframe::run_native(
        "TODO list",
        options,
        Box::new(|_| Ok(Box::new(TodoApp::default()))),
    );
    if let Err(e) = result {
        eprintln!("error occured while trying to open the app: {}", e);
    }
}
