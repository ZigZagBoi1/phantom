use eframe::egui;
use phantom_core::ProviderKind;

use crate::app::PhantomApp;

#[derive(Default)]
pub struct State {
    models: Vec<String>,
    loading_models: bool,
    testing: bool,
    test_result: Option<Result<String, String>>,
}

pub fn show(app: &mut PhantomApp, ui: &mut egui::Ui) {
    ui.heading("Settings");
    ui.separator();
    let mut changed = false;
    let ai = &mut app.store.db.settings.ai;

    ui.strong("AI provider");
    egui::Grid::new("ai").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
        ui.label("Provider");
        egui::ComboBox::from_id_salt("provider").selected_text(ai.provider.label()).width(320.0).show_ui(ui, |ui| {
            for k in ProviderKind::ALL {
                if ui.selectable_value(&mut ai.provider, k, k.label()).changed() {
                    ai.base_url = k.default_base_url().into();
                    changed = true;
                }
            }
        });
        ui.end_row();

        ui.label("Server URL");
        changed |= ui.add(egui::TextEdit::singleline(&mut ai.base_url).desired_width(320.0)).changed();
        ui.end_row();

        if ai.provider == ProviderKind::Local {
            ui.label("");
            ui.horizontal(|ui| {
                for (name, url) in [("Ollama", "http://localhost:11434/v1"), ("LM Studio", "http://localhost:1234/v1"), ("llama.cpp", "http://localhost:8080/v1")] {
                    if ui.small_button(name).clicked() {
                        ai.base_url = url.into();
                        changed = true;
                    }
                }
            });
            ui.end_row();
        }

        if ai.provider.needs_key() {
            ui.label("API key");
            changed |= ui.add(egui::TextEdit::singleline(&mut ai.api_key).password(true).desired_width(320.0)).changed();
            ui.end_row();
        }

        ui.label("Model");
        ui.horizontal(|ui| {
            changed |= ui.add(egui::TextEdit::singleline(&mut ai.model).desired_width(220.0).hint_text("qwen3:8b")).changed();
            egui::ComboBox::from_id_salt("models").selected_text("pick…").width(90.0).show_ui(ui, |ui| {
                for m in &app.settings.models {
                    if ui.selectable_label(&ai.model == m, m).clicked() {
                        ai.model = m.clone();
                        changed = true;
                    }
                }
                if app.settings.models.is_empty() {
                    ui.weak("Press ⟳ to load");
                }
            });
            if ui.add_enabled(!app.settings.loading_models, egui::Button::new("⟳")).on_hover_text("List models on the server").clicked() {
                app.settings.loading_models = true;
                app.jobs.list_models(ai.clone());
            }
        });
        ui.end_row();

        ui.label("Temperature");
        changed |= ui.add(egui::Slider::new(&mut ai.temperature, 0.0..=1.5)).changed();
        ui.end_row();

        ui.label("Max tokens");
        changed |= ui.add(egui::DragValue::new(&mut ai.max_tokens).range(256..=32768)).changed();
        ui.end_row();
    });

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if ui.add_enabled(!app.settings.testing, egui::Button::new("Test connection")).clicked() {
            app.settings.testing = true;
            app.settings.test_result = None;
            app.jobs.test_connection(app.store.db.settings.ai.clone());
        }
        match &app.settings.test_result {
            Some(Ok(r)) => { ui.colored_label(egui::Color32::LIGHT_GREEN, format!("✔ Model replied: {}", r.chars().take(60).collect::<String>())); }
            Some(Err(e)) => { ui.colored_label(egui::Color32::LIGHT_RED, format!("✖ {e}")); }
            None if app.settings.testing => { ui.spinner(); }
            None => {}
        }
    });
    if app.store.db.settings.ai.provider == ProviderKind::Local {
        ui.weak("Local models: install Ollama, run `ollama pull qwen3:8b`, then press ⟳. Reasoning models' <think> blocks are stripped automatically.");
    }

    ui.add_space(16.0);
    ui.strong("Rendering");
    let s = &mut app.store.db.settings;
    egui::Grid::new("render").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
        ui.label("ffmpeg");
        changed |= ui.add(egui::TextEdit::singleline(&mut s.ffmpeg_path).desired_width(320.0)).changed();
        ui.end_row();
        ui.label("FPS");
        changed |= ui.add(egui::DragValue::new(&mut s.fps).range(15..=60)).changed();
        ui.end_row();
    });

    if changed {
        app.save();
    }
}

pub fn on_models(app: &mut PhantomApp, r: anyhow::Result<Vec<String>>) {
    app.settings.loading_models = false;
    match r {
        Ok(m) => app.settings.models = m,
        Err(e) => app.toast = Some((format!("Could not list models: {e:#}"), true)),
    }
}

pub fn on_test(app: &mut PhantomApp, r: anyhow::Result<String>) {
    app.settings.testing = false;
    app.settings.test_result = Some(r.map_err(|e| format!("{e:#}")));
}
