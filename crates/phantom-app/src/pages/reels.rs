use std::collections::{HashMap, HashSet};

use eframe::egui;
use phantom_core::{parse_script, Reel, ReelStatus};
use uuid::Uuid;

use crate::app::PhantomApp;

#[derive(Default)]
pub struct State {
    selected: Option<Uuid>,
    idea: String,
    script_text: HashMap<Uuid, String>,
    pub writing: HashSet<Uuid>,
    pub progress: HashMap<Uuid, f32>,
}

fn script_to_text(r: &Reel) -> String {
    r.script.iter().map(|l| format!("{} | {}", l.seconds, l.text)).collect::<Vec<_>>().join("\n")
}

pub fn show(app: &mut PhantomApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.heading("Reels");
        if ui.button("＋ New reel").clicked() {
            let r = Reel::new("Untitled reel", "captions");
            app.reels.selected = Some(r.id);
            app.store.db.reels.insert(0, r);
            app.save();
        }
    });
    ui.separator();

    egui::SidePanel::left("reel_list").resizable(true).default_width(240.0).show_inside(ui, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            for r in &app.store.db.reels {
                let label = format!("{}  ·  {:?}", r.title, r.status);
                if ui.selectable_label(app.reels.selected == Some(r.id), label).clicked() {
                    app.reels.selected = Some(r.id);
                }
            }
            if app.store.db.reels.is_empty() {
                ui.weak("No reels yet.");
            }
        });
    });

    let Some(id) = app.reels.selected else {
        ui.centered_and_justified(|ui| ui.weak("Pick a reel or make a new one."));
        return;
    };
    let Some(idx) = app.store.db.reels.iter().position(|r| r.id == id) else { return };

    let mut changed = false;
    let mut delete = false;
    let mut render = false;
    let mut write = false;
    {
        let reel = &mut app.store.db.reels[idx];
        let text = app.reels.script_text.entry(id).or_insert_with(|| script_to_text(reel));

        ui.horizontal(|ui| {
            ui.label("Title");
            changed |= ui.text_edit_singleline(&mut reel.title).changed();
        });

        ui.add_space(8.0);
        ui.label("Idea for the AI");
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut app.reels.idea).hint_text("e.g. 3 habits that quietly wreck your sleep").desired_width(420.0));
            let busy = app.reels.writing.contains(&id);
            if ui.add_enabled(!busy && !app.reels.idea.trim().is_empty(), egui::Button::new(if busy { "Writing…" } else { "✨ Write script" })).clicked() {
                write = true;
            }
        });

        ui.add_space(8.0);
        ui.label("Script  (seconds | line — *word* highlights)");
        if ui.add(egui::TextEdit::multiline(text).code_editor().desired_rows(12).desired_width(f32::INFINITY)).changed() {
            reel.script = parse_script(text);
            changed = true;
        }
        ui.weak(format!("{} lines · {:.1}s", reel.script.len(), reel.duration()));

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let rendering = reel.status == ReelStatus::Rendering;
            if ui.add_enabled(!rendering && !reel.script.is_empty(), egui::Button::new("🎞 Render MP4")).clicked() {
                render = true;
            }
            if rendering {
                let p = app.reels.progress.get(&id).copied().unwrap_or(0.0);
                ui.add(egui::ProgressBar::new(p).show_percentage().desired_width(200.0));
            }
            if let Some(out) = &reel.output {
                if ui.button("📂 Open video").clicked() {
                    let _ = open::that(out);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("🗑 Delete").clicked() {
                    delete = true;
                }
            });
        });
    }

    if write {
        app.reels.writing.insert(id);
        app.jobs.write_script(app.store.db.settings.ai.clone(), id, app.reels.idea.clone());
    }
    if render {
        let out = app.store.media_dir().join(format!("{id}.mp4"));
        let _ = std::fs::create_dir_all(app.store.media_dir());
        let reel = &mut app.store.db.reels[idx];
        reel.status = ReelStatus::Rendering;
        let s = &app.store.db.settings;
        app.jobs.render(reel.clone(), out, s.ffmpeg_path.clone(), s.fps);
        changed = true;
    }
    if delete {
        app.store.db.reels.remove(idx);
        app.reels.selected = None;
        changed = true;
    }
    if changed {
        app.save();
    }
}

pub fn on_script(app: &mut PhantomApp, id: Uuid, result: anyhow::Result<String>) {
    app.reels.writing.remove(&id);
    match result {
        Ok(text) => {
            if let Some(r) = app.store.db.reels.iter_mut().find(|r| r.id == id) {
                r.script = parse_script(&text);
                if r.script.is_empty() {
                    app.toast = Some(("The AI's reply had no `seconds | line` rows. Try again or another model.".into(), true));
                    return;
                }
                app.reels.script_text.insert(id, script_to_text(r));
                app.save();
            }
        }
        Err(e) => app.toast = Some((format!("AI error: {e:#}"), true)),
    }
}

pub fn on_rendered(app: &mut PhantomApp, id: Uuid, result: anyhow::Result<std::path::PathBuf>) {
    app.reels.progress.remove(&id);
    if let Some(r) = app.store.db.reels.iter_mut().find(|r| r.id == id) {
        match result {
            Ok(p) => {
                r.status = ReelStatus::Ready;
                app.toast = Some((format!("Rendered {}", p.display()), false));
                r.output = Some(p);
            }
            Err(e) => {
                r.status = ReelStatus::Failed;
                app.toast = Some((format!("Render failed: {e:#}"), true));
            }
        }
    }
    app.save();
}
