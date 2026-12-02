//! Background work (AI calls, renders) runs off the UI thread and reports back
//! through a channel the UI drains every frame.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use phantom_core::{AiSettings, Reel};
use uuid::Uuid;

pub enum JobResult {
    Script { reel: Uuid, result: anyhow::Result<String> },
    Models(anyhow::Result<Vec<String>>),
    ConnectionTest(anyhow::Result<String>),
    RenderProgress { reel: Uuid, progress: f32 },
    Rendered { reel: Uuid, result: anyhow::Result<std::path::PathBuf> },
}

pub struct Jobs {
    rt: Arc<tokio::runtime::Runtime>,
    tx: Sender<JobResult>,
    pub rx: Receiver<JobResult>,
    pub ctx: eframe::egui::Context,
}

impl Jobs {
    pub fn new(ctx: eframe::egui::Context) -> Self {
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("tokio runtime");
        let (tx, rx) = channel();
        Self { rt: Arc::new(rt), tx, rx, ctx }
    }

    fn send(tx: &Sender<JobResult>, ctx: &eframe::egui::Context, r: JobResult) {
        let _ = tx.send(r);
        ctx.request_repaint();
    }

    pub fn write_script(&self, ai: AiSettings, reel: Uuid, idea: String) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        self.rt.spawn(async move {
            let settings = phantom_core::Settings { ai, ..Default::default() };
            let result = phantom_engine::write_script(&settings, &idea).await.map(|lines| {
                lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join("\n")
            });
            Self::send(&tx, &ctx, JobResult::Script { reel, result });
        });
    }

    pub fn list_models(&self, ai: AiSettings) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        self.rt.spawn(async move {
            let r = phantom_ai::from_settings(&ai).models().await;
            Self::send(&tx, &ctx, JobResult::Models(r));
        });
    }

    pub fn test_connection(&self, ai: AiSettings) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        self.rt.spawn(async move {
            let r = phantom_ai::from_settings(&ai)
                .chat(&[phantom_ai::Message::user("Reply with exactly: ok")])
                .await;
            Self::send(&tx, &ctx, JobResult::ConnectionTest(r));
        });
    }

    /// Voice (if a voice service is set) and render through the shared engine.
    pub fn render(&self, mut reel: Reel, out: std::path::PathBuf, settings: phantom_core::Settings) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        self.rt.spawn(async move {
            let id = reel.id;
            let (ptx, pctx) = (tx.clone(), ctx.clone());
            let progress: phantom_engine::Progress = Arc::new(move |stage: &str, p: f32| {
                if stage == "render" {
                    Self::send(&ptx, &pctx, JobResult::RenderProgress { reel: id, progress: p });
                }
            });
            let result = phantom_engine::produce(&settings, &mut reel, &out, progress).await;
            Self::send(&tx, &ctx, JobResult::Rendered { reel: id, result });
        });
    }
}
