//! La page Voix : toutes les voix en cartes, à filtrer et à chercher.
use super::{
    carte,
    grille::{ECART, Grille},
    vide::{Suite, Vide},
};
use crate::{
    etat::Action,
    interface::{
        Contexte, Page,
        composants::{Bouton, champ_recherche, puce},
        fenetres::Fenetre,
        recherche::Filtre,
        theme::{OR, couleur_categorie},
    },
    voix::{Categorie, Voix},
};
use eframe::egui::{ScrollArea, Ui, vec2};

#[derive(Default)]
pub struct PageVoix {
    pub filtre: Filtre,
    recherche: String,
}

impl PageVoix {
    pub fn afficher(&mut self, ui: &mut Ui, contexte: &mut Contexte) {
        self.entete(ui, contexte);
        self.filtres(ui);
        ui.add_space(4.0);
        let (toutes, favoris) = {
            let reglages = contexte.etat.r();
            (contexte.etat.toutes(&reglages), reglages.favoris.clone())
        };
        let voix: Vec<Voix> = toutes
            .into_iter()
            .filter(|voix| self.filtre.garde(voix, &self.recherche, &favoris))
            .collect();
        if voix.is_empty() {
            self.vide(ui, contexte);
            return;
        }
        grille(ui, contexte, &voix, &favoris);
    }

    fn entete(&mut self, ui: &mut Ui, contexte: &mut Contexte) {
        super::entete(ui, "Voix", |ui| {
            let coller = Bouton::new("Coller un code").afficher(ui, &contexte.icones);
            if coller
                .on_hover_text("Ajoute une voix envoyée par un autre animateur")
                .clicked()
            {
                contexte.fenetre = Some(Fenetre::coller());
            }
            let hasard = Bouton::new("Au hasard").afficher(ui, &contexte.icones);
            if hasard.clicked() {
                contexte.etat.faire(&Action::Hasard, true);
                if contexte.etat.r().phrase_auto {
                    contexte.etat.jouer_phrase();
                }
            }
            champ_recherche(ui, &mut self.recherche, "Chercher une voix", 190.0);
        });
    }

    fn filtres(&mut self, ui: &mut Ui) {
        let categories = Categorie::DES_FICHES
            .into_iter()
            .chain([Categorie::Communaute, Categorie::MesVoix]);
        let tous = [Filtre::Toutes, Filtre::Favoris]
            .into_iter()
            .chain(categories.map(Filtre::Categorie));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            ui.spacing_mut().button_padding.x = 10.0;
            for filtre in tous {
                let couleur = match filtre {
                    Filtre::Toutes | Filtre::Favoris => OR,
                    Filtre::Categorie(categorie) => couleur_categorie(categorie),
                };
                if puce(ui, filtre.nom(), self.filtre == filtre, couleur) {
                    self.filtre = filtre;
                }
            }
        });
    }

    fn vide(&mut self, ui: &mut Ui, contexte: &mut Contexte) {
        let vide = if self.recherche.trim().is_empty() {
            Vide::du_filtre(self.filtre)
        } else {
            Vide::RECHERCHE
        };
        match vide.afficher(ui, &contexte.icones) {
            Some(Suite::Labo) => contexte.page = Page::Labo,
            Some(Suite::Coller) => contexte.fenetre = Some(Fenetre::coller()),
            Some(Suite::ToutVoir) => {
                self.recherche.clear();
                self.filtre = Filtre::Toutes;
            }
            None => {}
        }
    }
}

fn grille(ui: &mut Ui, contexte: &Contexte, voix: &[Voix], favoris: &[String]) {
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let grille = Grille::calculer(ui.available_width() - 8.0);
        for rangee in voix.chunks(grille.colonnes) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ECART;
                for voix in rangee {
                    carte::afficher(ui, contexte, voix, &grille, favoris.contains(&voix.id));
                }
            });
            ui.add_space(4.0);
        }
    });
}
