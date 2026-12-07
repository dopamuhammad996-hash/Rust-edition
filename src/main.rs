use eframe::egui;
use serde::Deserialize;
use std::process::Command;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

#[derive(Deserialize, Debug, Clone)]
struct VersionManifest {
    latest: LatestVersions,
    versions: Vec<VersionInfo>,
}

#[derive(Deserialize, Debug, Clone)]
struct LatestVersions {
    release: String,
    snapshot: String,
}

#[derive(Deserialize, Debug, Clone)]
struct VersionInfo {
    id: String,
    #[serde(rename = "type")]
    version_type: String,
    url: String,
}

struct MinecraftLauncherApp {
    username: String,
    ram_mb: u32,
    versions: Vec<VersionInfo>,
    selected_version: String,
    status_log: String,
    is_loading: bool,
    rx: Receiver<Result<VersionManifest, String>>,
}

impl MinecraftLauncherApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = channel();
        Self::fetch_versions(tx);

        Self {
            username: "Steve".to_owned(),
            ram_mb: 2048,
            versions: Vec::new(),
            selected_version: "Memuat versi...".to_owned(),
            status_log: "Menghubungkan ke server Mojang...".to_owned(),
            is_loading: true,
            rx,
        }
    }

    fn fetch_versions(tx: Sender<Result<VersionManifest, String>>) {
        thread::spawn(move || {
            let url = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
            match reqwest::blocking::get(url) {
                Ok(resp) => match resp.json::<VersionManifest>() {
                    Ok(manifest) => { let _ = tx.send(Ok(manifest)); }
                    Err(e) => { let _ = tx.send(Err(format!("Gagal membaca JSON: {}", e))); }
                },
                Err(e) => { let _ = tx.send(Err(format!("Gagal terhubung ke server: {}", e))); }
            }
        });
    }

    fn launch_game(&mut self) {
        self.status_log = format!(
            "Menyiapkan Minecraft {} untuk {} (RAM: {} MB)...",
            self.selected_version, self.username, self.ram_mb
        );

        let ram_arg = format!("-Xmx{}M", self.ram_mb);
        let result = Command::new("java").arg(&ram_arg).arg("-version").output();

        match result {
            Ok(output) => {
                let info = String::from_utf8_lossy(&output.stderr);
                self.status_log = format!(
                    "Java terdeteksi!\nSiap meluncurkan {} dengan alokasi {}.\nDetail Java: {}",
                    self.selected_version, ram_arg, info.lines().next().unwrap_or("OK")
                );
            }
            Err(_) => {
                self.status_log = "ERROR: Java tidak ditemukan di komputer! Silakan instal Java terlebih dahulu.".to_owned();
            }
        }
    }
}

impl eframe::App for MinecraftLauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Ok(result) = self.rx.try_recv() {
            self.is_loading = false;
            match result {
                Ok(manifest) => {
                    self.selected_version = manifest.latest.release.clone();
                    self.versions = manifest.versions.into_iter().filter(|v| v.version_type == "release").collect();
                    self.status_log = format!("Berhasil memuat {} versi rilis dari Mojang!", self.versions.len());
                }
                Err(err) => { self.status_log = err; }
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.heading(egui::RichText::new("MINECRAFT RUST LAUNCHER").size(24.0).strong().color(egui::Color32::from_rgb(85, 255, 85)));
                ui.label("Edisi Rust");
                ui.add_space(15.0);
            });

            ui.separator();
            ui.add_space(10.0);

            egui::Grid::new("launcher_grid").num_columns(2).spacing([20.0, 12.0]).show(ui, |ui| {
                ui.label("Username Pemain:");
                ui.text_edit_singleline(&mut self.username);
                ui.end_row();

                ui.label("Versi Minecraft:");
                egui::ComboBox::from_id_source("version_selector").selected_text(&self.selected_version).show_ui(ui, |ui| {
                    for v in &self.versions {
                        ui.selectable_value(&mut self.selected_version, v.id.clone(), &v.id);
                    }
                });
                ui.end_row();

                ui.label("Alokasi RAM (MB):");
                ui.add(egui::Slider::new(&mut self.ram_mb, 1024..=16384).step_by(512.0));
                ui.end_row();
            });

            ui.add_space(20.0);

            ui.vertical_centered(|ui| {
                let play_btn = egui::Button::new(egui::RichText::new("▶  MAIN SEKARANG").size(18.0).strong().color(egui::Color32::WHITE))
                    .fill(egui::Color32::from_rgb(46, 139, 87))
                    .min_size(egui::vec2(220.0, 45.0));

                if ui.add_enabled(!self.is_loading, play_btn).clicked() {
                    self.launch_game();
                }
            });

            ui.add_space(20.0);
            ui.separator();
            ui.label(egui::RichText::new("Status Konsol:").strong());
            egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.set_min_height(70.0);
                ui.label(egui::RichText::new(&self.status_log).monospace().color(egui::Color32::LIGHT_GRAY));
            });
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 380.0]).with_resizable(false),
        ..Default::default()
    };
    eframe::run_native("Minecraft Rust Launcher", options, Box::new(|cc| Box::new(MinecraftLauncherApp::new(cc))))
}
