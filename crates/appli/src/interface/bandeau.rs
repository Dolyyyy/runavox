//! Le bandeau du haut : micro virtuel à installer, ou panne de son.
use super::{
    Contexte, Page,
    composants::Bouton,
    icones,
    theme::{GRIS, OR, ROUGE, gras, texte, voile},
};
use crate::{cable::Pose, etat::EtatAudio};
use eframe::egui::{Frame, Margin, RichText, Spinner, Stroke, Ui};

pub fn afficher(ui: &mut Ui, contexte: &mut Contexte) {
    let audio = contexte.etat.lire(&contexte.etat.audio);
    if audio.marche && audio.cable && audio.erreur.is_none() {
        return;
    }
    if contexte.page == Page::Labo && audio.marche && !audio.cable {
        rappel(ui, contexte);
    } else {
        complet(ui, contexte, &audio);
    }
}

/// Dans le Labo, une ligne suffit : la place est pour la toile.
fn rappel(ui: &mut Ui, contexte: &mut Contexte) {
    ui.horizontal(|ui| {
        let absent = "Micro virtuel absent : le jeu n'entend pas encore ta voix transformée.";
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

fn complet(ui: &mut Ui, contexte: &Contexte, audio: &EtatAudio) {
    let couleur = if audio.marche { OR } else { ROUGE };
    Frame::new()
        .fill(voile(couleur, 0.13))
        .stroke(Stroke::new(1.0, voile(couleur, 0.5)))
        .corner_radius(12)
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(erreur) = &audio.erreur {
                ui.label(RichText::new(erreur).font(gras(16.0)));
            }
            if audio.marche && !audio.cable {
                installation(ui, contexte);
            }
        });
    ui.add_space(8.0);
}

fn installation(ui: &mut Ui, contexte: &Contexte) {
    let pose = contexte.etat.lire(&contexte.etat.pose);
    let (entete, suite) = expliquer(&pose);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - 270.0).max(200.0));
            ui.label(RichText::new(entete).font(gras(17.0)));
            ui.label(RichText::new(suite).color(GRIS));
            remercier(ui);
        });
        let (texte, visible) = match pose {
            Pose::EnCours => {
                ui.add(Spinner::new().color(OR).size(28.0));
                return;
            }
            Pose::Redemarrer | Pose::Rate(_) => ("Installeur VB-Audio", true),
            Pose::Rien | Pose::Refuse => ("Installer le micro virtuel", false),
        };
        let bouton = Bouton::new(texte).icone(icones::MICRO).important();
        if bouton.afficher(ui, &contexte.icones).clicked() {
            contexte.etat.installer_cable(visible);
        }
    });
}

fn expliquer(pose: &Pose) -> (&'static str, String) {
    match pose {
        Pose::Rien => (
            "Dernière étape : installer le micro virtuel",
            "Un clic et Runavox s'en occupe. Windows te demandera une autorisation : accepte. \
             Tu peux déjà essayer les voix avec « M'écouter »."
                .into(),
        ),
        Pose::EnCours => (
            "Installation en cours…",
            "Accepte la demande de Windows. Ça prend moins d'une minute.".into(),
        ),
        Pose::Redemarrer => (
            "Redémarre ton PC pour finir",
            "Si rien ne change après le redémarrage, lance l'installeur de VB-Audio et clique \
             sur « Install Driver »."
                .into(),
        ),
        Pose::Refuse => (
            "Autorisation refusée",
            "Sans l'accord de Windows, le micro virtuel ne peut pas s'installer. \
             Tu peux réessayer."
                .into(),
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
        let merci = "Micro virtuel : VB-CABLE, donationware de VB-Audio. \
                     Toute participation est la bienvenue :";
        ui.label(RichText::new(merci).font(texte(13.5)).color(GRIS));
        let site = RichText::new("www.vb-cable.com").font(texte(13.5));
        ui.hyperlink_to(site, "https://www.vb-cable.com");
    });
}
