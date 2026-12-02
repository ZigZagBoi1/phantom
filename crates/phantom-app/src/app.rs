use eframe::egui;
use phantom_core::Store;

use crate::jobs::{JobResult, Jobs};
use crate::pages;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Reels,
    Settings,
}

pub struct PhantomApp {
    pub store: Store,
    pub jobs: Jobs,
    pub page: Page,
    pub reels: pages::reels::State,
    pub settings: pages::settings::State,
    pub toast: Option<(String, bool)>,
}

impl PhantomApp {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let store = Store::open_default().unwrap_or_else(|e| {
            tracing::error!("could not open store: {e:#}; starting empty");
            Store::open(Store::default_dir().join("phantom.recovered.json")).expect("fallback store")
        });
        Self {
            store,
            jobs: Jobs::new(cc.egui_ctx.clone()),
            page: Page::Reels,
            reels: Default::default(),
            settings: Default::default(),
            toast: None,
        }
    }

    pub fn save(&mut self) {
        if let Err(e) = self.store.save() {
            self.toast = Some((format!("Could not save: {e:#}"), true));
        }
    }

    fn drain_jobs(&mut self) {
        while let Ok(r) = self.jobs.rx.try_recv() {
            match r {
                JobResult::Script { reel, result } => pages::reels::on_script(self, reel, result),
                JobResult::RenderProgress { reel, progress } => {
                    self.reels.progress.insert(reel, progress);
                }
                JobResult::Rendered { reel, result } => pages::reels::on_rendered(self, reel, result),
                JobResult::Models(r) => pages::settings::on_models(self, r),
                JobResult::ConnectionTest(r) => pages::settings::on_test(self, r),
            }
        }
    }
}

impl eframe::App for PhantomApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_jobs();

        egui::SidePanel::left("nav").exact_width(170.0).show(ctx, |ui| {
            ui.add_space(12.0);
            ui.heading("👻 Phantom");
            ui.add_space(16.0);
            ui.selectable_value(&mut self.page, Page::Reels, "🎬  Reels");
            ui.selectable_value(&mut self.page, Page::Settings, "⚙  Settings");
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                ui.weak(format!("v{}", env!("CARGO_PKG_VERSION")));
            });
        });

        if let Some((msg, is_err)) = self.toast.clone() {
            egui::TopBottomPanel::bottom("toast").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let c = if is_err { egui::Color32::LIGHT_RED } else { egui::Color32::LIGHT_GREEN };
                    ui.colored_label(c, msg);
                    if ui.small_button("✕").clicked() {
                        self.toast = None;
                    }
                });
            });
        }

        egui::CentralPanel::default().show(ctx, |ui| match self.page {
            Page::Reels => pages::reels::show(self, ui),
            Page::Settings => pages::settings::show(self, ui),
        });
    }
}
