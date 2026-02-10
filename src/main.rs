use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Instant Messaging App",
        options,
        Box::new(|_cc| Box::new(ChatApp::default())),
    )
}

struct ChatApp {
    channels: Vec<Channel>,
    selected_channel: usize,
    input: String,
}

impl Default for ChatApp {
    fn default() -> Self {
        Self {
            channels: vec![
                Channel::new("general"),
                Channel::new("random"),
                Channel::new("rust"),
            ],
            selected_channel: 0,
            input: String::new(),
        }
    }
}

struct Channel {
    name: String,
    messages: Vec<Message>,
}

impl Channel {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            messages: Vec::new(),
        }
    }
}

struct Message {
    author: String,
    content: String,
}

impl eframe::App for ChatApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // Sidebar (channels)
        egui::SidePanel::left("channels")
            .resizable(false)
            .default_width(160.0)
            .show(ctx, |ui| {
                ui.heading("Channels");
                ui.separator();

                for (i, channel) in self.channels.iter().enumerate() {
                    let selected = self.selected_channel == i;
                    if ui.selectable_label(selected, format!("# {}", channel.name)).clicked() {
                        self.selected_channel = i;
                    }
                }
            });

        // Main chat area
        egui::CentralPanel::default().show(ctx, |ui| {
            let channel = &mut self.channels[self.selected_channel];

            ui.heading(format!("# {}", channel.name));
            ui.separator();

            // Message list
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for msg in &channel.messages {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(&msg.author)
                                    .strong()
                                    .color(egui::Color32::LIGHT_BLUE),
                            );
                            ui.label(&msg.content);
                        });
                    }
                });

            ui.separator();

            // Input box
            let response = ui.text_edit_singleline(&mut self.input);

            if response.lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                && !self.input.is_empty()
            {
                channel.messages.push(Message {
                    author: "You".into(),
                    content: self.input.clone(),
                });
                self.input.clear();
            }
        });
    }
}