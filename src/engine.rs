use crate::methods::{self, MethodOutcome, ALL_METHODS};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MethodState {
    Pending,
    Running,
    Success,
    Failed,
}

#[derive(Debug, Clone)]
pub struct MethodInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub state: MethodState,
    pub detail: String,
    pub duration_ms: u128,
}

pub enum EngineStatus {
    Idle,
    Running,
    Done { ok: usize, total: usize },
}

pub struct Engine {
    pub methods: Vec<MethodInfo>,
    running: bool,
    status: EngineStatus,
    tx: Option<Sender<Progress>>,
    rx: Option<Receiver<Progress>>,
    changes: Vec<methods::AppliedChange>,
}

#[derive(Debug)]
struct Progress {
    method_id: &'static str,
    state: MethodState,
    detail: String,
    duration_ms: u128,
}

impl Engine {
    pub fn new() -> Self {
        let methods = ALL_METHODS
            .iter()
            .map(|m| MethodInfo {
                id: m.id,
                name: m.name,
                state: MethodState::Pending,
                detail: String::new(),
                duration_ms: 0,
            })
            .collect();

        Self {
            methods,
            running: false,
            status: EngineStatus::Idle,
            tx: None,
            rx: None,
            changes: Vec::new(),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn reset(&mut self) {
        for m in &mut self.methods {
            m.state = MethodState::Pending;
            m.detail.clear();
            m.duration_ms = 0;
        }
        self.status = EngineStatus::Idle;
        self.changes.clear();
    }

    pub fn start(&mut self, domain: String) {
        let (tx, rx) = mpsc::channel();
        self.tx = Some(tx.clone());
        self.rx = Some(rx);
        self.running = true;
        self.status = EngineStatus::Running;

        thread::spawn(move || {
            for m in ALL_METHODS {
                let start = std::time::Instant::now();

                let _ = tx.send(Progress {
                    method_id: m.id,
                    state: MethodState::Running,
                    detail: "Deneniyor...".into(),
                    duration_ms: 0,
                });

                let outcome: MethodOutcome = (m.run)(&domain);

                let _ = tx.send(Progress {
                    method_id: m.id,
                    state: if outcome.success {
                        MethodState::Success
                    } else {
                        MethodState::Failed
                    },
                    detail: outcome.detail,
                    duration_ms: start.elapsed().as_millis(),
                });
            }
        });
    }

    /// Arka plan thread'inden gelen güncellemeleri işle
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        if let Some(rx) = &self.rx {
            while let Ok(p) = rx.try_recv() {
                if let Some(m) = self.methods.iter_mut().find(|m| m.id == p.method_id) {
                    m.state = p.state;
                    m.detail = p.detail;
                    m.duration_ms = p.duration_ms;
                }
                changed = true;
            }
        }

        // Tüm yöntemler tamamlandı mı?
        if self.running && self.methods.iter().all(|m| m.state != MethodState::Pending && m.state != MethodState::Running) {
            let ok = self.methods.iter().filter(|m| m.state == MethodState::Success).count();
            self.status = EngineStatus::Done { ok, total: self.methods.len() };
            self.running = false;
            changed = true;
        }

        changed
    }

    pub fn status_snapshot(&self) -> &EngineStatus {
        &self.status
    }

    pub fn revert(&mut self) {
        // Uygulanan değişiklikleri geri al
        methods::revert_all();
        self.reset();
    }
}
