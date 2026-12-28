//! La phrase témoin : on l'enregistre une fois, puis on l'entend dans toutes les voix.
use super::{Contexte, composants::Bouton, icones};
use crate::{coeur::Ordre, phrase::Etape, psola::FE};
use eframe::egui::Ui;
use std::sync::atomic::Ordering::Relaxed;

pub fn afficher(ui: &mut Ui, contexte: &Contexte) {
    let etat = &contexte.etat;
    let etape = etat.etape_phrase();
    let secondes = etat.partage.phrase_position.load(Relaxed) as f32 / FE;
    let prete = etat.lire(&etat.phrase).is_some();
    let (texte, aide) = match etape {
        Etape::Enregistre => (
            format!("J'écoute… {secondes:.0} s"),
            "Clique quand tu as fini",
        ),
        Etape::Joue => ("Arrêter".into(), "Coupe la phrase témoin"),
        Etape::Repos if prete => (
            "Rejouer ma phrase".into(),
            "Clique sur une voix : elle dira ta phrase, dans ton casque seulement",
        ),
        Etape::Repos => (
            "Enregistrer une phrase".into(),
            "Dis-la une fois, puis écoute-la dans toutes les voix",
        ),
    };
    let mut bouton = Bouton::new(&texte).icone(icones::ONDES);
    if etape == Etape::Enregistre {
        bouton = bouton.important();
    }
    let reponse = bouton.afficher(ui, &contexte.icones).on_hover_text(aide);
    if reponse.clicked() {
        match etape {
            Etape::Enregistre => etat.ordre(Ordre::FinEnregistrer),
            Etape::Joue => etat.ordre(Ordre::CouperPhrase),
            Etape::Repos if prete => etat.jouer_phrase(),
            Etape::Repos => etat.enregistrer_phrase(),
        }
    }
    if prete && etape == Etape::Repos {
        let autre = Bouton::new("").icone(icones::MICRO);
        let reponse = autre.afficher(ui, &contexte.icones);
        if reponse
            .on_hover_text("Enregistrer une autre phrase")
            .clicked()
        {
            etat.enregistrer_phrase();
        }
    }
}
