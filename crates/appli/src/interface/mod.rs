//! L'interface : une fenêtre, un rail à gauche, une barre en bas, une page au milieu.
mod avis;
mod bandeau;
mod barre;
mod cadrans;
#[cfg(not(windows))]
mod captures;
mod composants;
mod embleme;
mod en_cours;
mod fenetres;
mod fiche;
mod icones;
mod labo;
mod lecteur;
mod pages;
mod rail;
mod recherche;
mod theme;

pub use embleme::{ico, icone_appli, logo};

use crate::{coeur::Partage, etat::Etat};
use composants::part_du_niveau;
use eframe::egui::{self, Color32, Frame, Margin, Panel, Ui};
use fenetres::Fenetre;
use icones::Icones;
use labo::Labo;
use lecteur::Lecteur;
use pages::{PageBruitages, PageVoix};
use std::{
    sync::{Arc, atomic::Ordering::Relaxed},
    time::Duration,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Page {
    #[default]
    Voix,
    Bruitages,
    Labo,
    Reglages,
}

/// Niveaux du micro et de la sortie. C'est le fil audio qui les fait retomber en douceur.
#[derive(Clone, Copy, Default)]
struct Niveaux {
    micro: f32,
    sortie: f32,
}

impl Niveaux {
    fn lire(partage: &Partage) -> Self {
        Self {
            micro: partage.niv_e(),
            sortie: partage.niv_s(),
        }
    }

    /// Du son part vers le jeu : les jauges bougent.
    fn vivants(self) -> bool {
        part_du_niveau(self.sortie) > 0.0
    }
}

/// Ce que toutes les parties de l'écran partagent.
struct Contexte {
    etat: Arc<Etat>,
    icones: Icones,
    niveaux: Niveaux,
    page: Page,
    fenetre: Option<Fenetre>,
}

pub struct App {
    contexte: Contexte,
    voix: PageVoix,
    bruitages: PageBruitages,
    labo: Labo,
    lecteur: Lecteur,
    #[cfg(not(windows))]
    captures: Option<captures::Captures>,
}

impl App {
    pub fn new(creation: &eframe::CreationContext<'_>, etat: Arc<Etat>) -> Self {
        theme::installer(&creation.egui_ctx);
        // Déjà posé si l'appli s'est rouverte : la fenêtre d'origine reste la bonne.
        let _ = etat.ctx.set(creation.egui_ctx.clone());
        Self {
            contexte: Contexte {
                etat,
                icones: Icones::default(),
                niveaux: Niveaux::default(),
                page: Page::default(),
                fenetre: None,
            },
            voix: PageVoix::default(),
            bruitages: PageBruitages::default(),
            labo: Labo::default(),
            lecteur: Lecteur::default(),
            #[cfg(not(windows))]
            captures: captures::Captures::demandees(),
        }
    }

    fn panneaux(&mut self, ui: &mut Ui) {
        let contexte = &mut self.contexte;
        // La barre d'abord : elle prend toute la largeur, sous le rail.
        let marge = Margin::symmetric(14, 10);
        fixe(Panel::bottom("barre"), 66.0, theme::PANNEAU, marge)
            .show(ui, |ui| barre::afficher(ui, contexte, &mut self.lecteur));
        fixe(Panel::left("rail"), 212.0, theme::PANNEAU, Margin::same(14))
            .show(ui, |ui| rail::afficher(ui, contexte));
        let largeur = largeur_fiche(ui.ctx().content_rect().width());
        let fiche = fixe(
            Panel::right("fiche"),
            largeur,
            theme::FICHE,
            Margin::same(18),
        );
        match contexte.page {
            Page::Voix => {
                fiche.show(ui, |ui| fiche::afficher(ui, contexte));
            }
            Page::Labo => {
                fiche.show(ui, |ui| self.labo.fiche(ui, contexte));
            }
            Page::Bruitages | Page::Reglages => {}
        }
        egui::CentralPanel::default()
            .frame(fond(
                theme::NUIT,
                Margin {
                    left: 22,
                    right: 14,
                    top: 16,
                    bottom: 6,
                },
            ))
            .show(ui, |ui| self.page(ui));
    }

    fn page(&mut self, ui: &mut Ui) {
        let contexte = &mut self.contexte;
        bandeau::afficher(ui, contexte);
        match contexte.page {
            Page::Voix => self.voix.afficher(ui, contexte),
            Page::Bruitages => self.bruitages.afficher(ui, contexte),
            Page::Labo => self.labo.afficher(ui, contexte),
            Page::Reglages => pages::reglages(ui, contexte),
        }
    }

    /// Des sons lâchés sur la fenêtre, d'où qu'ils viennent.
    fn recevoir_fichiers(&mut self, ctx: &egui::Context) {
        let fichiers: Vec<_> = ctx.input(|entrees| {
            let deposes = entrees.raw.dropped_files.iter();
            deposes.map(|f| f.path().to_path_buf()).collect()
        });
        if !fichiers.is_empty() {
            self.contexte.page = Page::Bruitages;
            self.contexte.etat.ajouter_sons(fichiers);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.contexte.niveaux = Niveaux::lire(&self.contexte.etat.partage);
        self.panneaux(ui);
        fenetres::afficher(&ctx, &mut self.contexte);
        self.recevoir_fichiers(&ctx);
        let des_sons = en_cours::afficher(&ctx, &self.contexte);
        avis::afficher(&ctx, &self.contexte.etat, des_sons);
        // Pendant qu'on écrit, une lettre n'est pas un raccourci.
        let saisie = ctx.egui_wants_keyboard_input();
        self.contexte.etat.saisie.store(saisie, Relaxed);
        #[cfg(not(windows))]
        self.photographier(&ctx);
        let devant = ctx.input(|entrees| entrees.focused) || cfg!(not(windows));
        let enregistre = self.contexte.etat.prise_en_cours().is_some();
        let vivants = self.contexte.niveaux.vivants() || des_sons || enregistre;
        ctx.request_repaint_after(cadence(devant, vivants));
    }

    #[cfg(not(windows))]
    fn raw_input_hook(&mut self, _: &egui::Context, entrees: &mut egui::RawInput) {
        self.poser_souris(&mut entrees.events);
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.contexte.etat.sauver();
        self.contexte.etat.ecrire();
    }
}

/// Fluide tant qu'il y a du son, même sur un second écran pendant qu'on joue ; presque rien quand
/// personne ne parle derrière le jeu. Fenêtre réduite, rien n'est dessiné du tout.
fn cadence(devant: bool, vivants: bool) -> Duration {
    Duration::from_millis(match (devant, vivants) {
        (true, true) => 16,
        (true, false) | (false, true) => 33,
        (false, false) => 150,
    })
}

/// Le panneau de droite s'élargit avec la fenêtre, sans jamais étouffer la page.
fn largeur_fiche(fenetre: f32) -> f32 {
    (fenetre * 0.18 + 70.0).clamp(246.0, 340.0)
}

fn fond(couleur: Color32, marge: Margin) -> Frame {
    Frame::new().fill(couleur).inner_margin(marge)
}

fn fixe(panneau: Panel, taille: f32, couleur: Color32, marge: Margin) -> Panel {
    panneau
        .exact_size(taille)
        .resizable(false)
        .show_separator_line(false)
        .frame(fond(couleur, marge))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_fiche_suit_la_fenetre() {
        assert!((246.0..250.0).contains(&largeur_fiche(980.0)));
        assert!((280.0..300.0).contains(&largeur_fiche(1220.0)));
        assert_eq!(largeur_fiche(1920.0), 340.0);
    }

    #[test]
    fn les_jauges_restent_fluides_derriere_une_autre_fenetre() {
        let parle = Niveaux {
            micro: 0.3,
            sortie: 0.3,
        };
        assert!(cadence(false, parle.vivants()) <= Duration::from_millis(33));
        let silence = Niveaux::default();
        assert!(cadence(false, silence.vivants()) >= Duration::from_millis(100));
    }
}
