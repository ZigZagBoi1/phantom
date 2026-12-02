use std::sync::Arc;

use anyhow::Result;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use phantom_core::{parse_script, Reel, ReelStatus, Settings, Store};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::jobs::Jobs;

#[derive(Clone)]
struct App {
    store: Arc<Mutex<Store>>,
    jobs: Jobs,
}

struct ApiError(anyhow::Error);
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (StatusCode::BAD_REQUEST, Json(json!({ "error": format!("{:#}", self.0) }))).into_response()
    }
}
impl<E: Into<anyhow::Error>> From<E> for ApiError {
    fn from(e: E) -> Self { Self(e.into()) }
}
type R<T> = std::result::Result<T, ApiError>;

pub async fn serve(store: Store, addr: &str) -> Result<()> {
    let media = crate::output_dir(&store);
    std::fs::create_dir_all(&media)?;
    let app = App { store: Arc::new(Mutex::new(store)), jobs: Jobs::default() };
    // Reels left "rendering" by a crash or restart can be rendered again.
    {
        let mut st = app.store.lock().await;
        for r in st.db.reels.iter_mut().filter(|r| r.status == ReelStatus::Rendering) {
            r.status = ReelStatus::Failed;
        }
        st.save()?;
    }
    let router = Router::new()
        .route("/", get(|| async { Html(include_str!("../web/index.html")) }))
        .route("/api/state", get(state))
        .route("/api/settings", post(save_settings))
        .route("/api/models", get(models))
        .route("/api/voices", get(voices))
        .route("/api/reels", post(create_reel))
        .route("/api/reels/:id", post(update_reel).delete(delete_reel))
        .route("/api/reels/:id/render", post(render_reel))
        .nest_service("/media", tower_http::services::ServeDir::new(media))
        .with_state(app);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("Phantom on http://{addr}");
    axum::serve(listener, router).await?;
    Ok(())
}

async fn state(State(app): State<App>) -> Json<Value> {
    let st = app.store.lock().await;
    Json(json!({ "settings": st.db.settings, "reels": st.db.reels, "jobs": app.jobs.snapshot() }))
}

async fn save_settings(State(app): State<App>, Json(s): Json<Settings>) -> R<Json<Value>> {
    let mut st = app.store.lock().await;
    st.db.settings = s;
    st.save()?;
    Ok(Json(json!({ "ok": true })))
}

async fn models(State(app): State<App>) -> R<Json<Vec<String>>> {
    let ai = app.store.lock().await.db.settings.ai.clone();
    Ok(Json(phantom_ai::from_settings(&ai).models().await?))
}

async fn voices(State(app): State<App>) -> R<Json<Vec<String>>> {
    let url = app.store.lock().await.db.settings.voice.url.clone();
    Ok(Json(phantom_ai::voice::VoiceClient::new(url).voices().await?))
}

#[derive(Deserialize)]
struct NewReel {
    idea: String,
    /// Skip the AI and use this script.
    #[serde(default)]
    script: Option<String>,
}

async fn create_reel(State(app): State<App>, Json(req): Json<NewReel>) -> R<Json<Reel>> {
    let mut reel = Reel::new(req.idea.chars().take(70).collect::<String>(), "captions");
    reel.idea = req.idea.clone();
    if let Some(s) = &req.script {
        reel.script = parse_script(s);
    }
    reel.status = ReelStatus::Rendering;
    {
        let mut st = app.store.lock().await;
        st.db.reels.insert(0, reel.clone());
        st.save()?;
    }
    spawn_job(app, reel.id, reel.script.is_empty());
    Ok(Json(reel))
}

#[derive(Deserialize)]
struct ReelPatch {
    title: Option<String>,
    script: Option<String>,
}

async fn update_reel(State(app): State<App>, Path(id): Path<Uuid>, Json(p): Json<ReelPatch>) -> R<Json<Reel>> {
    let mut st = app.store.lock().await;
    let r = st.db.reels.iter_mut().find(|r| r.id == id).ok_or_else(|| anyhow::anyhow!("no such reel"))?;
    if let Some(t) = p.title { r.title = t; }
    if let Some(s) = p.script { r.script = parse_script(&s); }
    let out = r.clone();
    st.save()?;
    Ok(Json(out))
}

async fn delete_reel(State(app): State<App>, Path(id): Path<Uuid>) -> R<Json<Value>> {
    let mut st = app.store.lock().await;
    if let Some(r) = st.db.reels.iter().find(|r| r.id == id) {
        if let Some(p) = &r.output { let _ = std::fs::remove_file(p); }
    }
    st.db.reels.retain(|r| r.id != id);
    st.save()?;
    Ok(Json(json!({ "ok": true })))
}

async fn render_reel(State(app): State<App>, Path(id): Path<Uuid>) -> R<Json<Value>> {
    {
        let mut st = app.store.lock().await;
        let r = st.db.reels.iter_mut().find(|r| r.id == id).ok_or_else(|| anyhow::anyhow!("no such reel"))?;
        if r.status == ReelStatus::Rendering { return Err(anyhow::anyhow!("already rendering").into()); }
        r.status = ReelStatus::Rendering;
        st.save()?;
    }
    spawn_job(app, id, false);
    Ok(Json(json!({ "ok": true })))
}

fn spawn_job(app: App, id: Uuid, write_script: bool) {
    app.jobs.set(id, "queued", 0.0);
    tokio::spawn(async move {
        let _gpu = app.jobs.gpu.lock().await;
        if let Err(e) = run_job(&app, id, write_script).await {
            tracing::error!("reel {id}: {e:#}");
            app.jobs.fail(id, format!("{e:#}"));
            let mut st = app.store.lock().await;
            if let Some(r) = st.db.reels.iter_mut().find(|r| r.id == id) { r.status = ReelStatus::Failed; }
            let _ = st.save();
        }
    });
}

async fn run_job(app: &App, id: Uuid, write_script: bool) -> Result<()> {
    let (settings, mut reel, dir) = {
        let st = app.store.lock().await;
        let r = st.db.reels.iter().find(|r| r.id == id).cloned().ok_or_else(|| anyhow::anyhow!("reel deleted"))?;
        (st.db.settings.clone(), r, crate::output_dir(&st))
    };
    if write_script {
        app.jobs.set(id, "script", 0.0);
        reel.script = phantom_engine::write_script(&settings, &reel.idea).await?;
    }
    std::fs::create_dir_all(&dir)?;
    let out = dir.join(format!("{id}.mp4"));
    let jobs = app.jobs.clone();
    let progress: phantom_engine::Progress = Arc::new(move |stage: &str, f: f32| jobs.set(id, stage, f));
    phantom_engine::produce(&settings, &mut reel, &out, progress).await?;
    reel.output = Some(out);
    reel.status = ReelStatus::Ready;
    let mut st = app.store.lock().await;
    if let Some(r) = st.db.reels.iter_mut().find(|r| r.id == id) { *r = reel; }
    st.save()?;
    app.jobs.clear(id);
    Ok(())
}
