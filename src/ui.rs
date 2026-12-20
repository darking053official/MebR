use crate::app::App;
use crate::engine::MethodState;
use eframe::egui;

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.engine.lock().unwrap().poll();
        self.tick(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.heading("🔓 MEBR");
                ui.label(
                    egui::RichText::new("Engelsiz Erişim")
                        .size(12.0)
                        .color(egui::Color32::GRAY),
                );
            });

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                ui.label("Test domain:");
                let running = self.engine.lock().unwrap().is_running();
                ui.add_enabled(
                    !running,
                    egui::TextEdit::singleline(&mut self.domain).desired_width(260.0),
                );
            });

            ui.add_space(16.0);

            let running = self.engine.lock().unwrap().is_running();
            let btn_text = if running {
                "⏳ Deneniyor..."
            } else {
                "🚀 Engeli Aç"
            };

            ui.vertical_centered(|ui| {
                let btn = egui::Button::new(
                    egui::RichText::new(btn_text).size(18.0).strong(),
                )
                .min_size(egui::vec2(260.0, 52.0))
                .fill(if running {
                    egui::Color32::from_rgb(60, 60, 60)
                } else {
                    egui::Color32::from_rgb(46, 125, 50)
                });

                if ui.add_enabled(!running, btn).clicked() {
                    self.start_unlock();
                }
            });

            ui.add_space(16.0);

            egui::ScrollArea::vertical()
                .max_height(320.0)
                .show(ui, |ui| {
                    let methods = {
                        let e = self.engine.lock().unwrap();
                        e.methods.clone()
                    };

                    for m in methods {
                        let (icon, color) = match m.state {
                            MethodState::Pending => ("○", egui::Color32::GRAY),
                            MethodState::Running => ("◐", egui::Color32::YELLOW),
                            MethodState::Success => {
                                ("✓", egui::Color32::from_rgb(76, 175, 80))
                            }
                            MethodState::Failed => {
                                ("✗", egui::Color32::from_rgb(244, 67, 54))
                            }
                        };

                        egui::Frame::none()
                            .fill(egui::Color32::from_rgb(32, 32, 32))
                            .inner_margin(egui::Margin::same(8.0))
                            .rounding(4.0)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.colored_label(
                                        color,
                                        egui::RichText::new(icon).size(18.0),
                                    );
                                    ui.strong(m.name);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(
                                            egui::Align::Center,
                                        ),
                                        |ui| {
                                            if m.duration_ms > 0 {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{}ms",
                                                        m.duration_ms
                                                    ))
                                                    .color(egui::Color32::GRAY),
                                                );
                                            }
                                        },
                                    );
                                });
                                if !m.detail.is_empty() {
                                    ui.add_space(2.0);
                                    ui.label(
                                        egui::RichText::new(&m.detail)
                                            .size(12.0)
                                            .color(egui::Color32::from_rgb(
                                                180, 180, 180,
                                            )),
                                    );
                                }
                            });
                        ui.add_space(4.0);
                    }
                });

            ui.add_space(12.0);
            ui.separator();

            ui.horizontal(|ui| {
                ui.label(&self.status_text);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("↩ Geri Al").clicked() {
                        self.revert_all();
                    }
                });
            });

            if self.show_settings {
                egui::Window::new("Ayarlar")
                    .open(&mut self.show_settings)
                    .show(ctx, |ui| {
                        ui.checkbox(&mut self.auto_revert, "Kapatınca DNS'i geri al");
                        ui.add_space(8.0);
                        ui.label("DNS sunucuları:");
                        ui.label("  1.1.1.1 (Cloudflare)");
                        ui.label("  8.8.8.8 (Google)");
                    });
            }
        });
    }
}
