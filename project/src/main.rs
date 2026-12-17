use eframe::egui;

#[derive(Default, Ord, Eq, PartialOrd, PartialEq, Clone, Copy, Debug)]
enum Priority {
    High,
    #[default]
    Medium,
    Low,
}
struct Task {
    title: String,
    notes: String,
    priority: Priority,
}
#[derive(Default)]
struct TodoApp {
    tasks: Vec<Task>,
    new_title: String,
    new_notes: String,
    new_priority: Priority,
}

impl eframe::App for TodoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("TODO list");
            ui.horizontal(|row| {
                row.label("title:");
                row.text_edit_singleline(&mut self.new_title);
            });

            ui.label("notes:");
            ui.text_edit_multiline(&mut self.new_notes);
            ui.horizontal(|p| {
                p.label("priority:");
                p.radio_value(&mut self.new_priority, Priority::Low, "Low");
                p.radio_value(&mut self.new_priority, Priority::Medium, "Medium");
                p.radio_value(&mut self.new_priority, Priority::High, "High");
            });
            if ui.button("add task").clicked() && !self.new_title.trim().is_empty() {
                self.tasks.push(Task {
                    title: self.new_title.trim().to_string(),
                    notes: self.new_notes.trim().to_string(),
                    priority: self.new_priority,
                });
                self.tasks.sort_by_key(|t| t.priority);
                self.new_title.clear();
                self.new_notes.clear();
            }

            ui.separator();

            let mut to_delete = None;
            let mut to_raise = None;
            for (i, task) in self.tasks.iter().enumerate() {
                ui.horizontal(|row| {
                    row.label(format!("[{:?}]", task.priority));
                    row.strong(&task.title);
                    if row.button("up").clicked() {
                        to_raise = Some(i);
                    }
                    if row.button("delete").clicked() {
                        to_delete = Some(i);
                    }
                });

                if !task.notes.is_empty() {
                    ui.label(&task.notes);
                }
            }
            if let Some(i) = to_raise {
                self.tasks[i].priority = match self.tasks[i].priority {
                    Priority::Low => Priority::Medium,
                    Priority::Medium | Priority::High => Priority::High,
                };

                self.tasks.sort_by_key(|t| t.priority);
            }
            if let Some(i) = to_delete {
                self.tasks.remove(i);
            }
        });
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
