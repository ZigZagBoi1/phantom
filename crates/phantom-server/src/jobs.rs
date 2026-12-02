//! One render at a time (they all share the GPU); status kept in memory for the UI.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Default)]
pub struct JobStatus {
    pub stage: String,
    pub progress: f32,
    pub error: Option<String>,
}

#[derive(Clone, Default)]
pub struct Jobs {
    pub status: Arc<Mutex<HashMap<Uuid, JobStatus>>>,
    pub gpu: Arc<tokio::sync::Mutex<()>>,
}

impl Jobs {
    pub fn set(&self, id: Uuid, stage: &str, progress: f32) {
        let mut m = self.status.lock().unwrap();
        let e = m.entry(id).or_default();
        e.stage = stage.into();
        e.progress = progress;
    }

    pub fn fail(&self, id: Uuid, err: String) {
        let mut m = self.status.lock().unwrap();
        let e = m.entry(id).or_default();
        e.stage = "failed".into();
        e.error = Some(err);
    }

    pub fn clear(&self, id: Uuid) {
        self.status.lock().unwrap().remove(&id);
    }

    pub fn snapshot(&self) -> HashMap<Uuid, JobStatus> {
        self.status.lock().unwrap().clone()
    }
}
