//! La fiche de droite, sur la page Voix : la voix choisie, ses réglages et ce qu'on en fait.
use super::{
    Contexte, Page,
    cadrans::curseur,
    composants::{Bouton, carre},
    fenetres::{Cible, Fenetre},
    icones,
    lecteur::ecoute,
    pages::raccourci,
    theme::{GRIS, couleur_categorie, gras, titre, voile},
};
use crate::{
    etat::Action,
    noeuds::Recette,
    voix::{self, Categorie, Voix},
};
use eframe::egui::{Color32, RichText, ScrollArea, Sense, Ui, vec2};
use runavox_moteur::genres::{Reglage, Unite};

/// Volume général d'une voix.
pub const VOLUME: Reglage = Reglage {
    cle: "",
    nom: "Volume",
    min: -24.0,
    max: 24.0,
    defaut: 0.0,
    unite: Unite::Decibels,
    aide: "",
};

pub fn afficher(ui: &mut Ui, contexte: &mut Contexte) {
    let voix = contexte.etat.courante();
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.set_width(ui.available_width() - 6.0);
        let couleur = couleur_categorie(voix.categorie);
        medaillon(ui, contexte, &voix, couleur);
        presenter(ui, &voix, couleur);
        ui.add_space(6.0);
        ui.vertical_centered(|ui| ecoute::bouton(ui, contexte));
        ui.add_space(6.0);
        regler(ui, contexte, &voix);
        ui.add_space(6.0);
        ui.label(RichText::new("Raccourci").color(GRIS));
        raccourci(ui, contexte, &Action::Voix(voix.id.clone()));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| actions(ui, contexte, &voix));
    });
}

/// Le portrait de la voix, avec un halo qui suit ce qui sort.
fn medaillon(ui: &mut Ui, contexte: &Contexte, voix: &Voix, couleur: Color32) {
    let (cadre, _) = ui.allocate_exact_size(vec2(ui.available_width(), 128.0), Sense::hover());
    let instant = ui.input(|entrees| entrees.time) as f32;
    let force = 0.35 + contexte.niveaux.sortie * 1.6;
    let (peintre, centre) = (ui.painter(), cadre.center());
    for i in 0..4 {
        let i = i as f32;
        let vague = i * 6.0 + 2.0 * (instant * 2.0 + i).sin();
        peintre.circle_filled(centre, 46.0 + vague * force, voile(couleur, 0.06));
    }
    peintre.circle_filled(centre, 46.0, voile(couleur, 0.2));
    contexte
        .icones
        .peindre(peintre, &voix.icone, carre(centre, 64.0), couleur);
}

fn presenter(ui: &mut Ui, voix: &Voix, couleur: Color32) {
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(&voix.nom).font(titre(21.0)));
        ui.label(RichText::new(&voix.description).color(GRIS));
        if voix.categorie == Categorie::Communaute && !voix.auteur.is_empty() {
            let auteur = RichText::new(format!("par {}", voix.auteur));
            ui.label(auteur.font(gras(14.5)).color(couleur));
        }
    });
}

fn regler(ui: &mut Ui, contexte: &Contexte, voix: &Voix) {
    let mut recette = voix.recette.clone();
    boutons_rapides(ui, &mut recette);
    curseur(ui, &VOLUME, &mut recette.gain, 0.0);
    if recette != voix.recette {
        contexte.etat.retoucher(recette);
        ecoute::faire_entendre(&contexte.etat);
    }
}

/// Le bouton principal des premiers effets, sans passer par le Labo.
fn boutons_rapides(ui: &mut Ui, recette: &mut Recette) {
    let actifs = recette.noeuds.iter_mut().filter(|noeud| noeud.actif);
    for (i, noeud) in actifs.take(5).enumerate() {
        ui.push_id(("rapide", i), |ui| {
            let modele = noeud.modele;
            let reglage = Reglage {
                nom: modele.nom,
                aide: modele.description,
                ..modele.genre.reglages()[0]
            };
            curseur(ui, &reglage, &mut noeud.valeurs[0], modele.valeurs[0])
        });
    }
}

fn actions(ui: &mut Ui, contexte: &mut Contexte, voix: &Voix) {
    let mienne = voix.categorie == Categorie::MesVoix;
    let retouchee = contexte.etat.r().reglees.contains_key(&voix.id);
    let icones = &contexte.icones;
    let bouton = |ui: &mut Ui, texte| Bouton::new(texte).afficher(ui, icones);
    let labo = Bouton::new("Ouvrir dans le Labo").icone(icones::CHAUDRON);
    if labo.afficher(ui, icones).clicked() {
        contexte.page = Page::Labo;
    }
    if bouton(ui, "Copier le code")
        .on_hover_text("À coller dans Discord : l'autre fait « Coller un code »")
        .clicked()
    {
        ui.ctx().copy_text(voix::vers_code(voix));
        contexte.etat.dire("Code copié, colle-le dans Discord");
    }
    if retouchee && bouton(ui, "Rétablir").clicked() {
        contexte.etat.retablir();
    }
    if !mienne {
        return;
    }
    if bouton(ui, "Proposer à tous")
        .on_hover_text(
            "Envoie ta voix à la communauté : elle arrive chez tout le monde une fois acceptée",
        )
        .clicked()
    {
        contexte.fenetre = Some(Fenetre::proposer(&contexte.etat, voix));
    }
    if bouton(ui, "Renommer").clicked() {
        contexte.fenetre = Some(Fenetre::renommer(voix));
    }
    if bouton(ui, "Supprimer").clicked() {
        contexte.fenetre = Some(Fenetre::Supprimer {
            cible: Cible::Voix(voix.id.clone()),
            nom: voix.nom.clone(),
        });
    }
}
