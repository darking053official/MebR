use crate::engine::{Engine, EngineStatus};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct App {
    pub domain: String,
    pub engine: Arc<Mutex<Engine>>,
    pub auto_revert: bool,
    pub status_text: String,
    pub show_settings: bool,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Box<dyn eframe::App> {
        Box::new(Self {
            domain: "eba.gov.tr".into(),
            engine: Arc::new(Mutex::new(Engine::new())),
            auto_revert: true,
            status_text: "Hazır".into(),
            show_settings: false,
        })
    }

    pub fn start_unlock(&mut self) {
        let domain = self.domain.clone();
        let engine = self.engine.clone();

        {
            let mut e = engine.lock().unwrap();
            if e.is_running() {
                return;
            }
            e.reset();
            e.start(domain);
        }
        self.status_text = "Deneniyor...".into();
    }

    pub fn revert_all(&mut self) {
        let engine = self.engine.clone();
        std::thread::spawn(move || {
            let mut e = engine.lock().unwrap();
            e.revert();
        });
        self.status_text = "Geri alındı".into();
    }

    pub fn tick(&mut self, ctx: &eframe::egui::Context) {
        let (is_running, status) = {
            let e = self.engine.lock().unwrap();
            (e.is_running(), e.status_snapshot().clone())
        };

        match status {
            EngineStatus::Idle => {}
            EngineStatus::Running => {
                self.status_text = "Deneniyor...".into();
            }
            EngineStatus::Done { ok, total } => {
                self.status_text = format!("Tamamlandı: {}/{} başarılı", ok, total);
            }
        }

        if is_running {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}
