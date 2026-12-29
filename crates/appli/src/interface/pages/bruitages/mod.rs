//! La page Bruitages : les sons livrés et ceux qu'on ajoute.
mod tuile;

use crate::{
    etat::Etat,
    interface::{
        Contexte,
        cadrans::Glissiere,
        composants::{Bouton, carre, champ_recherche, puce},
        fenetres::Fenetre,
        icones,
        recherche::correspond,
        theme::{GRIS, OR, PARCHEMIN, ROUGE, couleur_rayon, gras, voile},
    },
    sons::Rayon,
};
use eframe::egui::{Align, Frame, Layout, Margin, RichText, ScrollArea, Sense, Ui, vec2};
use runavox_moteur::genres::{Reglage, Unite};
use std::sync::Arc;
use tuile::Tuile;

const ECART: f32 = 12.0;
/// Place laissée sous la dernière rangée : la barre des sons en cours passe devant.
const SOUS_LA_GRILLE: f32 = 64.0;

const fn volume(nom: &'static str, defaut: f32) -> Reglage {
    Reglage {
        cle: "",
        nom,
        min: 0.0,
        max: 1.5,
        defaut,
        unite: Unite::Part,
        aide: "",
    }
}
const VOLUME_GENERAL: Reglage = volume("Volume de tous les bruitages", 0.7);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Filtre {
    #[default]
    Tous,
    Favoris,
    Miens,
    Rayon(Rayon),
}

impl Filtre {
    fn nom(self) -> &'static str {
        match self {
            Self::Tous => "Tous",
            Self::Favoris => "Favoris",
            Self::Miens => "Mes sons",
            Self::Rayon(rayon) => rayon.nom(),
        }
    }

    /// Une recherche regarde dans tous les sons, quel que soit le filtre choisi.
    fn garde(self, tuile: &Tuile, recherche: &str) -> bool {
        if !recherche.trim().is_empty() {
            let rayon = tuile.rayon.map_or("Mes sons", Rayon::nom);
            return correspond(recherche, &[&tuile.nom, rayon]);
        }
        match self {
            Self::Tous => true,
            Self::Favoris => tuile.favori,
            Self::Miens => tuile.rayon.is_none(),
            Self::Rayon(rayon) => tuile.rayon == Some(rayon),
        }
    }
}

#[derive(Default)]
pub struct PageBruitages {
    pub filtre: Filtre,
    pub recherche: String,
}

impl PageBruitages {
    pub fn afficher(&mut self, ui: &mut Ui, contexte: &mut Contexte) {
        self.entete(ui, contexte);
        hors_du_jeu(ui, contexte);
        conseils(ui, contexte);
        self.filtres(ui);
        ui.add_space(4.0);
        let tuiles: Vec<Tuile> = Tuile::toutes(&contexte.etat)
            .into_iter()
            .filter(|tuile| self.filtre.garde(tuile, &self.recherche))
            .collect();
        if tuiles.is_empty() {
            self.vide(ui);
        }
        grille(ui, contexte, &tuiles);
    }

    fn entete(&mut self, ui: &mut Ui, contexte: &mut Contexte) {
        super::entete(ui, "Bruitages", |ui| {
            let ajouter = Bouton::new("Ajouter des sons")
                .important()
                .afficher(ui, &contexte.icones);
            if ajouter
                .on_hover_text("Des fichiers mp3, wav, ogg, flac ou m4a de ton PC")
                .clicked()
            {
                parcourir(contexte.etat.clone());
            }
            let enregistrer = Bouton::new("Enregistrer un son")
                .icone(icones::MICRO)
                .afficher(ui, &contexte.icones);
            if enregistrer
                .on_hover_text("Fabrique ton propre bruitage avec ton micro")
                .clicked()
            {
                contexte.fenetre = Some(Fenetre::Enregistrer);
            }
            let largeur = (ui.available_width() - 24.0).clamp(90.0, 190.0);
            champ_recherche(ui, &mut self.recherche, "Chercher un son", largeur);
        });
    }

    fn filtres(&mut self, ui: &mut Ui) {
        let tous = [Filtre::Tous, Filtre::Favoris, Filtre::Miens]
            .into_iter()
            .chain(Rayon::TOUS.map(Filtre::Rayon));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            ui.spacing_mut().button_padding.x = 10.0;
            for filtre in tous {
                let couleur = match filtre {
                    Filtre::Tous | Filtre::Favoris | Filtre::Miens => OR,
                    Filtre::Rayon(rayon) => couleur_rayon(rayon),
                };
                if puce(ui, filtre.nom(), self.filtre == filtre, couleur) {
                    self.filtre = filtre;
                    self.recherche.clear();
                }
            }
        });
    }

    fn vide(&self, ui: &mut Ui) {
        let message = if !self.recherche.trim().is_empty() {
            "Aucun son ne porte ce nom. Essaie un autre mot."
        } else if self.filtre == Filtre::Favoris {
            "Pas encore de favori : clique sur l'étoile d'un son pour le retrouver ici."
        } else {
            "Rien ici pour l'instant. Enregistre un son, ou glisse des mp3 dans la fenêtre."
        };
        ui.add_space(24.0);
        ui.vertical_centered(|ui| ui.label(RichText::new(message).font(gras(16.0)).color(GRIS)));
    }
}

/// L'option coupée se fait oublier : on entend ses sons, et les autres n'ont rien.
fn hors_du_jeu(ui: &mut Ui, contexte: &Contexte) {
    if contexte.etat.r().sons_micro {
        return;
    }
    Frame::new()
        .fill(voile(ROUGE, 0.16))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let alerte = "Toi seul entends les bruitages : ils ne partent pas dans le jeu.";
                ui.label(RichText::new(alerte).font(gras(15.0)).color(PARCHEMIN));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let envoyer = Bouton::new("Les envoyer dans le jeu").important();
                    if envoyer.afficher(ui, &contexte.icones).clicked() {
                        contexte.etat.envoyer_les_bruitages();
                    }
                });
            });
        });
    ui.add_space(4.0);
}

/// Comment s'en servir, et les deux réglages qui valent pour tous les sons.
fn conseils(ui: &mut Ui, contexte: &Contexte) {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            volume_general(ui, contexte);
            un_a_la_fois(ui, &contexte.etat);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let aide = "Un clic lance le son, un autre l'arrête. Clic droit : depuis le début.";
                ui.add(eframe::egui::Label::new(RichText::new(aide).color(GRIS)).wrap());
            });
        });
    });
}

fn volume_general(ui: &mut Ui, contexte: &Contexte) {
    let mut volume = contexte.etat.r().vol_sons;
    let mut position = VOLUME_GENERAL.position(volume);
    let reponse = ui
        .allocate_ui(vec2(120.0, 24.0), |ui| {
            Glissiere::pour(&VOLUME_GENERAL, VOLUME_GENERAL.defaut).afficher(ui, &mut position)
        })
        .inner;
    if reponse.on_hover_text(VOLUME_GENERAL.nom).changed() {
        volume = VOLUME_GENERAL.valeur(position);
        contexte.etat.r().vol_sons = volume;
        contexte.etat.appliquer();
    }
    let (cadre, _) = ui.allocate_exact_size(vec2(20.0, 24.0), Sense::hover());
    let place = carre(cadre.center(), 18.0);
    contexte
        .icones
        .peindre(ui.painter(), icones::HAUT_PARLEUR, place, GRIS);
}

fn un_a_la_fois(ui: &mut Ui, etat: &Etat) {
    let allume = etat.r().un_son_a_la_fois;
    if puce(ui, "Un son à la fois", allume, OR) {
        etat.r().un_son_a_la_fois = !allume;
        etat.sauver();
    }
}

fn grille(ui: &mut Ui, contexte: &mut Contexte, tuiles: &[Tuile]) {
    let en_cours = contexte.etat.lire(&contexte.etat.partage.jouent);
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let largeur = ui.available_width() - 8.0;
        let colonnes = ((largeur + ECART) / 262.0).floor().max(1.0);
        let taille = vec2((largeur - ECART * (colonnes - 1.0)) / colonnes, 112.0);
        for rangee in tuiles.chunks(colonnes as usize) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ECART;
                for tuile in rangee {
                    let (cadre, _) = ui.allocate_exact_size(taille, Sense::hover());
                    if ui.is_rect_visible(cadre) {
                        let joue = en_cours.iter().find(|joue| joue.id == tuile.id);
                        tuile.afficher(ui, contexte, cadre, joue);
                    }
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(SOUS_LA_GRILLE);
    });
}

#[cfg(windows)]
fn parcourir(etat: Arc<Etat>) {
    std::thread::spawn(move || {
        let choisis = rfd::FileDialog::new()
            .set_title("Ajouter des sons")
            .add_filter("Sons", &["mp3", "wav", "ogg", "flac", "m4a", "aac"])
            .pick_files();
        if let Some(fichiers) = choisis {
            etat.ajouter_sons(fichiers);
        }
    });
}
#[cfg(not(windows))]
fn parcourir(_: Arc<Etat>) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sons;

    #[test]
    fn les_filtres_et_la_recherche_trouvent_les_bons_sons() {
        let tuile = |nom: &str, rayon, favori| Tuile {
            id: nom.into(),
            nom: nom.into(),
            icone: icones::NOTES,
            rayon,
            favori,
        };
        let porte = tuile("Porte qui grince", Some(Rayon::Chateau), true);
        let klaxon = tuile("Klaxon", None, false);
        for filtre in [Filtre::Tous, Filtre::Favoris, Filtre::Rayon(Rayon::Chateau)] {
            assert!(filtre.garde(&porte, ""), "{filtre:?}");
        }
        assert!(!Filtre::Miens.garde(&porte, ""));
        assert!(Filtre::Miens.garde(&klaxon, ""));
        assert!(!Filtre::Favoris.garde(&klaxon, ""));
        // Chercher « château » donne tout le rayon, même depuis un autre filtre.
        assert!(Filtre::Miens.garde(&porte, "chateau"));
        assert!(!Filtre::Miens.garde(&klaxon, "chateau"));
    }

    #[test]
    fn chaque_rayon_a_ses_sons() {
        for rayon in Rayon::TOUS {
            assert!(sons::LIVRES.iter().any(|son| son.rayon == rayon));
        }
    }
}
