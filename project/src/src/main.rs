use eframe::egui;
use std::time::{Duration, Instant};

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
    duration: Duration,
    started_at: Option<Instant>,
    elapsed: Duration,
    deadline: Instant,
}
#[derive(Default)]
struct TodoApp {
    tasks: Vec<Task>,
    new_title: String,
    new_notes: String,
    new_priority: Priority,
    new_minutes: u64,
    new_deadline_hours: u64,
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

            ui.horizontal(|row| {
                row.label("timer (minutes):");
                row.add(egui::DragValue::new(&mut self.new_minutes).range(1..=180));
            });
            ui.horizontal(|row| {
                row.label("deadline (hours from now):");
                row.add(egui::DragValue::new(&mut self.new_deadline_hours).range(0..=720));
            });
            if ui.button("add task").clicked() && !self.new_title.trim().is_empty() {
                self.tasks.push(Task {
                    title: self.new_title.trim().to_string(),
                    notes: self.new_notes.trim().to_string(),
                    priority: self.new_priority,
                    duration: Duration::from_secs(self.new_minutes * 60),
                    started_at: None,
                    elapsed: Duration::ZERO,
                    deadline: Instant::now() + Duration::from_secs(self.new_deadline_hours * 3600),
                });
                self.tasks.sort_by_key(|t| t.priority);
                self.new_title.clear();
                self.new_notes.clear();
            }

            ui.separator();

            let mut to_delete = None;
            let mut to_raise = None;
            let mut timer_running = false;
            for (i, task) in self.tasks.iter_mut().enumerate() {
                ui.horizontal(|row| {
                    row.label(format!("[{:?}]", task.priority));
                    row.strong(&task.title);
                    let mut passed = task.elapsed;
                    if let Some(start) = task.started_at {
                        passed += start.elapsed();
                        timer_running = true;
                    }
                    let secs = task.duration.saturating_sub(passed).as_secs();
                    row.label(format!("{:02}:{:02}", secs / 60, secs % 60));

                    let now = Instant::now();
                    if now >= task.deadline 
                    {
                        row.colored_label(egui::Color32::RED, "overdue");
                    }
                    else {
                        let hours_left = (task.deadline - now).as_secs() / 3600;
                        let color = if hours_left < 24 
                        {
                            egui::Color32::from_rgb(200, 130, 0)
                        }
                        else {
                             egui::Color32::from_rgb(0, 150, 0)
                        };
                        row.colored_label(color, format!("deadline in {hours_left}h"));
                    }
                    if task.started_at.is_none() && row.button("start").clicked() {
                        task.started_at = Some(Instant::now());
                    }
                    if task.started_at.is_some() && row.button("reset").clicked() {
                        task.started_at = None;
                        task.elapsed = Duration::ZERO;
                    }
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
            if timer_running {
                ui.ctx().request_repaint();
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
