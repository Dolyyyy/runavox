//! Le son : micro virtuel à installer, ou panne.
use super::{Bandeau, etroit};
use crate::{
    cable::Pose,
    etat::EtatAudio,
    interface::{
        Contexte, Page,
        composants::Bouton,
        icones,
        theme::{GRIS, OR, ROUGE, gras, texte},
    },
};
use eframe::egui::{RichText, Spinner, Ui};

pub fn afficher(ui: &mut Ui, contexte: &mut Contexte) {
    let audio = contexte.etat.lire(&contexte.etat.audio);
    if let Some(erreur) = &audio.erreur {
        panne(ui, contexte, &audio, erreur);
    }
    if !audio.marche || audio.cable || audio.cable_occupe() {
        return;
    }
    if contexte.page == Page::Labo {
        rappel(ui, contexte);
    } else {
        installation(ui, contexte);
    }
}

fn panne(ui: &mut Ui, contexte: &mut Contexte, audio: &EtatAudio, erreur: &str) {
    let (couleur, titre) = if audio.cable_occupe() {
        (ROUGE, "Personne ne t'entend")
    } else if audio.marche {
        (OR, "Un appareil manque")
    } else {
        (ROUGE, "Le son est arrêté")
    };
    let bouton = Bouton::new("Régler les appareils");
    let mut ouvrir = false;
    Bandeau {
        couleur,
        icone: icones::MICRO,
        titre,
        texte: erreur,
        avancement: None,
        boutons: bouton.largeur(ui),
    }
    .afficher(
        ui,
        &contexte.icones,
        |ui| ouvrir = bouton.afficher(ui, &contexte.icones).clicked(),
        |_| {},
    );
    if ouvrir {
        contexte.page = Page::Reglages;
    }
}

/// Dans le Labo, une ligne suffit : la place est pour la toile.
fn rappel(ui: &mut Ui, contexte: &mut Contexte) {
    ui.horizontal(|ui| {
        let absent = "Micro virtuel absent : le jeu ne t'entend pas encore.";
        ui.label(RichText::new(absent).color(OR));
        if contexte.etat.lire(&contexte.etat.pose) == Pose::EnCours {
            ui.add(Spinner::new().color(OR).size(18.0));
            return;
        }
        let lien = RichText::new("L'installer").font(gras(15.5));
        if ui.link(lien).clicked() {
            contexte.page = Page::Voix;
        }
    });
}

fn installation(ui: &mut Ui, contexte: &Contexte) {
    let pose = contexte.etat.lire(&contexte.etat.pose);
    let (titre, texte) = expliquer(&pose);
    let (nom, visible) = match pose {
        Pose::Redemarrer | Pose::Rate(_) => ("Installeur VB-Audio", true),
        _ if etroit(ui) => ("Installer", false),
        _ => ("Installer le micro virtuel", false),
    };
    let bouton = Bouton::new(nom).icone(icones::MICRO).important();
    Bandeau {
        couleur: OR,
        icone: icones::MICRO,
        titre,
        texte: &texte,
        avancement: None,
        boutons: bouton.largeur(ui),
    }
    .afficher(
        ui,
        &contexte.icones,
        |ui| {
            if pose == Pose::EnCours {
                ui.add(Spinner::new().color(OR).size(28.0));
            } else if bouton.afficher(ui, &contexte.icones).clicked() {
                contexte.etat.installer_cable(visible);
            }
        },
        remercier,
    );
}

fn expliquer(pose: &Pose) -> (&'static str, String) {
    match pose {
        Pose::Rien => (
            "Dernière étape : le micro virtuel",
            "Un clic suffit. Windows te demandera une autorisation : accepte.".into(),
        ),
        Pose::EnCours => (
            "Installation en cours…",
            "Accepte la demande de Windows. Ça prend moins d'une minute.".into(),
        ),
        Pose::Redemarrer => (
            "Redémarre ton PC pour finir",
            "Si rien ne change ensuite, lance l'installeur de VB-Audio et clique sur \
             «\u{a0}Install Driver\u{a0}»."
                .into(),
        ),
        Pose::Refuse => (
            "Autorisation refusée",
            "Sans l'accord de Windows, rien ne s'installe. Tu peux réessayer.".into(),
        ),
        Pose::Rate(erreur) => (
            "L'installation n'a pas marché",
            format!("{erreur} Essaie avec l'installeur de VB-Audio."),
        ),
    }
}

/// VB-Audio demande que leur nom et leur site restent visibles.
fn remercier(ui: &mut Ui) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let petit = |mots: &str| RichText::new(mots).font(texte(13.5)).color(GRIS);
        ui.label(petit(
            "VB-CABLE, donationware de VB-Audio. Soutiens-les sur",
        ));
        let site = RichText::new("www.vb-cable.com").font(texte(13.5));
        ui.hyperlink_to(site, "https://www.vb-cable.com");
    });
}
