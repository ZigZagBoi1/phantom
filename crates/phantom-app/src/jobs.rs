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
            let p = phantom_ai::from_settings(&ai);
            let msgs = [
                phantom_ai::Message::system(SCRIPT_PROMPT),
                phantom_ai::Message::user(idea),
            ];
            let result = p.chat(&msgs).await;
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

    pub fn render(&self, reel: Reel, out: std::path::PathBuf, ffmpeg: String, fps: u32) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let id = reel.id;
            let ptx = tx.clone();
            let pctx = ctx.clone();
            let opts = phantom_render::RenderOptions {
                ffmpeg: ffmpeg.into(),
                fps,
                on_progress: Some(Box::new(move |p| Self::send(&ptx, &pctx, JobResult::RenderProgress { reel: id, progress: p }))),
            };
            let result = phantom_render::render_reel(&reel, &out, &opts).map(|_| out);
            Self::send(&tx, &ctx, JobResult::Rendered { reel: id, result });
        });
    }
}

const SCRIPT_PROMPT: &str = "You write scripts for short vertical videos (15-40 seconds). \
Reply with ONLY the script, one row per line, in the format `seconds | line`. \
`seconds` is when the line appears (start at 0, 2-4 seconds apart). \
`line` is the caption the voice reads; wrap the one key word in *asterisks*. \
Open with a hook in the first line. 6-10 rows. No numbering, no commentary.";
