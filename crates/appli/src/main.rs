#![cfg_attr(windows, windows_subsystem = "windows")]
mod audio;
mod cable;
mod coeur;
mod commandes;
mod communaute;
#[cfg(test)]
mod essais;
mod etat;
mod interface;
mod maj;
mod phrase;
mod reseau;
mod touches;

use eframe::egui;
use etat::{Dossier, Etat, Instance};
use interface as ui;
use runavox_moteur::{ancien as params, effets, noeuds, psola, sons, voix};
use std::time::Duration;

const TAILLE_ICONE: u32 = 64;

fn main() -> eframe::Result {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if commandes::lancer(&arguments) {
        return Ok(());
    }
    let apres_maj = arguments.iter().any(|argument| argument == maj::APRES_MAJ);
    let patience = Duration::from_secs(if apres_maj { 15 } else { 0 });
    let dossier = Dossier::personnel();
    // Déjà ouverte : sa fenêtre passe devant et celle-ci s'arrête là.
    let Some(_instance) = Instance::prendre(&dossier, patience) else {
        return Ok(());
    };
    let etat = Etat::demarrer(dossier, apres_maj);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Runavox")
            .with_inner_size([1220.0, 780.0])
            .with_min_inner_size([980.0, 600.0])
            .with_icon(egui::IconData {
                rgba: ui::icone_appli(TAILLE_ICONE),
                width: TAILLE_ICONE,
                height: TAILLE_ICONE,
            }),
        ..Default::default()
    };
    eframe::run_native(
        "Runavox",
        options,
        Box::new(move |contexte| Ok(Box::new(ui::App::new(contexte, etat)))),
    )
}
