#![cfg_attr(windows, windows_subsystem = "windows")]
mod audio;
mod cable;
mod coeur;
mod commandes;
mod communaute;
mod etat;
mod interface;
mod maj;
mod phrase;
mod reseau;
mod touches;
use eframe::egui;
use interface as ui;
use runavox_moteur::{ancien as params, effets, noeuds, psola, sons, voix};

fn main() -> eframe::Result {
    let a: Vec<String> = std::env::args().collect();
    if commandes::lancer(&a) {
        return Ok(());
    }
    let e = etat::Etat::demarrer();
    let o = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Runavox")
            .with_inner_size([1220.0, 780.0])
            .with_min_inner_size([980.0, 600.0])
            .with_icon(egui::IconData {
                rgba: ui::icone_appli(64),
                width: 64,
                height: 64,
            }),
        ..Default::default()
    };
    eframe::run_native(
        "Runavox",
        o,
        Box::new(move |cc| Ok(Box::new(ui::App::new(cc, e)))),
    )
}
