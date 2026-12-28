//! Une nouvelle version est sortie : on propose, on n'impose pas.
use super::{Bandeau, etroit};
use crate::{
    etat::Etat,
    interface::{
        Contexte,
        composants::Bouton,
        icones,
        theme::{OR, ROUGE},
    },
    maj::{self, Annonce, Etape},
};
use eframe::egui::{OpenUrl, Ui};

pub fn afficher(ui: &mut Ui, contexte: &Contexte) {
    match contexte.etat.lire(&contexte.etat.maj) {
        Etape::Rien => {}
        Etape::Disponible(annonce) => proposer(ui, contexte, annonce),
        Etape::Telecharge(version, part) => telecharger(ui, contexte, &version, part),
        Etape::Echec(raison) => echouer(ui, contexte, &raison),
    }
}

fn proposer(ui: &mut Ui, contexte: &Contexte, annonce: Annonce) {
    let (installer, tard) = (
        Bouton::new("Installer").important(),
        Bouton::new("Plus tard"),
    );
    let boutons = installer.largeur(ui) + tard.largeur(ui) + ui.spacing().item_spacing.x;
    let mut accepte = false;
    Bandeau {
        couleur: OR,
        icone: icones::TELECHARGER,
        titre: &format!("Runavox {} est là", annonce.version),
        texte: "L'appli se ferme et se rouvre toute seule. Tes voix restent.",
        avancement: None,
        boutons,
    }
    .afficher(
        ui,
        &contexte.icones,
        |ui| {
            accepte = installer.afficher(ui, &contexte.icones).clicked();
            if tard.afficher(ui, &contexte.icones).clicked() {
                oublier(&contexte.etat);
            }
        },
        |_| {},
    );
    if accepte {
        contexte.etat.lancer_maj(annonce);
    }
}

fn telecharger(ui: &mut Ui, contexte: &Contexte, version: &str, part: u8) {
    Bandeau {
        couleur: OR,
        icone: icones::TELECHARGER,
        titre: &format!("Runavox {version} arrive : {part} %"),
        texte: "L'appli va se rouvrir toute seule.",
        avancement: Some(f32::from(part) / 100.0),
        boutons: 0.0,
    }
    .afficher(ui, &contexte.icones, |_| {}, |_| {});
}

fn echouer(ui: &mut Ui, contexte: &Contexte, raison: &str) {
    let main = if etroit(ui) {
        "La télécharger"
    } else {
        "La télécharger à la main"
    };
    let (main, fermer) = (Bouton::new(main).important(), Bouton::new("Fermer"));
    let boutons = main.largeur(ui) + fermer.largeur(ui) + ui.spacing().item_spacing.x;
    Bandeau {
        couleur: ROUGE,
        icone: icones::TELECHARGER,
        titre: "La mise à jour n'a pas marché",
        texte: &format!("Raison : {raison}. Tu peux continuer avec cette version."),
        avancement: None,
        boutons,
    }
    .afficher(
        ui,
        &contexte.icones,
        |ui| {
            if main.afficher(ui, &contexte.icones).clicked() {
                let adresse = format!("{}/releases/latest", maj::DEPOT);
                ui.ctx().open_url(OpenUrl::new_tab(adresse));
            }
            if fermer.afficher(ui, &contexte.icones).clicked() {
                oublier(&contexte.etat);
            }
        },
        |_| {},
    );
}

fn oublier(etat: &Etat) {
    if let Ok(mut etape) = etat.maj.lock() {
        *etape = Etape::Rien;
    }
}
