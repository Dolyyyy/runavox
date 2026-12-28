//! La page Voix : toutes les voix en cartes, à filtrer et à chercher.
use crate::{
    etat::Action,
    interface::{
        Contexte,
        cadrans::anneau,
        composants::{Bouton, carre, champ_recherche, etoile, puce},
        fenetres::Fenetre,
        lecteur::ecoute::Suivi,
        recherche::Filtre,
        theme::{CARTE, CARTE_CLAIRE, GRIS, OR, PARCHEMIN, couleur_categorie, gras, voile},
    },
    voix::{Categorie, Voix},
};
use eframe::egui::{
    Align2, Color32, CursorIcon, Rect, Response, RichText, ScrollArea, Sense, Stroke, StrokeKind,
    Ui, pos2, vec2,
};

const ECART: f32 = 12.0;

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
            self.vide(ui);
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
                contexte.fenetre = Some(Fenetre::Coller {
                    code: String::new(),
                });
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

    fn vide(&self, ui: &mut Ui) {
        let texte = match self.filtre {
            _ if !self.recherche.trim().is_empty() => "Aucune voix ne correspond.",
            Filtre::Favoris => "Pas encore de favori : clique sur l'étoile d'une voix.",
            Filtre::Categorie(Categorie::Communaute) => {
                "Aucune voix reçue pour l'instant. Crées-en une dans le Labo, \
                 puis « Proposer à tous »."
            }
            Filtre::Toutes | Filtre::Categorie(_) => {
                "Pas encore de voix à toi : crée-la dans le Labo ou colle un code reçu."
            }
        };
        ui.add_space(50.0);
        ui.vertical_centered(|ui| ui.label(RichText::new(texte).color(GRIS)));
    }
}

fn grille(ui: &mut Ui, contexte: &Contexte, voix: &[Voix], favoris: &[String]) {
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let largeur = ui.available_width() - 8.0;
        let colonnes = ((largeur + ECART) / 162.0).floor().max(1.0);
        let carte = (largeur - ECART * (colonnes - 1.0)) / colonnes;
        for rangee in voix.chunks(colonnes as usize) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ECART;
                for voix in rangee {
                    afficher_carte(ui, contexte, voix, carte, favoris.contains(&voix.id));
                }
            });
            ui.add_space(4.0);
        }
    });
}

fn afficher_carte(ui: &mut Ui, contexte: &Contexte, voix: &Voix, largeur: f32, favorite: bool) {
    let (cadre, reponse) = ui.allocate_exact_size(vec2(largeur, 148.0), Sense::click());
    if !ui.is_rect_visible(cadre) {
        return;
    }
    let reponse = reponse
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(&voix.description);
    peindre_carte(ui, contexte, voix, cadre, &reponse);
    if favorite || reponse.hovered() {
        let coin = pos2(cadre.right() - 17.0, cadre.top() + 17.0);
        if bouton_favori(ui, &reponse, carre(coin, 26.0), favorite) {
            basculer_favori(contexte, &voix.id);
            return;
        }
    }
    if reponse.clicked() {
        contexte.etat.essayer(&voix.id);
    }
}

fn peindre_carte(ui: &Ui, contexte: &Contexte, voix: &Voix, cadre: Rect, reponse: &Response) {
    let (choisie, actif) = {
        let reglages = contexte.etat.r();
        (reglages.voix == voix.id, reglages.actif)
    };
    let couleur = couleur_categorie(voix.categorie);
    let vif = ui
        .ctx()
        .animate_bool(reponse.id, reponse.hovered() || choisie);
    let peintre = ui.painter();
    peintre.rect_filled(cadre, 14.0, if choisie { CARTE_CLAIRE } else { CARTE });
    if choisie {
        let bord = Stroke::new(2.0, if actif { couleur } else { GRIS });
        peintre.rect_stroke(cadre, 14.0, bord, StrokeKind::Inside);
    }
    let centre = pos2(cadre.center().x, cadre.top() + 60.0);
    halo(ui, centre, vif, couleur);
    let suivi = Suivi::lire(&contexte.etat);
    if choisie && suivi.joue() {
        anneau(peintre, centre, 41.0, suivi.avancement(), couleur);
    }
    contexte.icones.peindre(
        peintre,
        &voix.icone,
        carre(centre, 46.0 + 4.0 * vif),
        couleur,
    );
    let nom = peintre.layout(
        voix.nom.clone(),
        gras(15.5),
        PARCHEMIN,
        cadre.width() - 14.0,
    );
    let coin = pos2(cadre.center().x, cadre.bottom() - 27.0) - nom.size() / 2.0;
    peintre.galley(coin, nom, PARCHEMIN);
    if let Some(touche) = contexte.etat.raccourci(&Action::Voix(voix.id.clone())) {
        peintre.text(
            cadre.min + vec2(10.0, 8.0),
            Align2::LEFT_TOP,
            touche.nom(),
            gras(12.5),
            OR,
        );
    }
}

fn halo(ui: &Ui, centre: eframe::egui::Pos2, vif: f32, couleur: Color32) {
    let peintre = ui.painter();
    for i in (0..6).rev() {
        let rayon = 36.0 + 4.0 * i as f32 * vif;
        peintre.circle_filled(centre, rayon, voile(couleur, 0.035 + 0.02 * vif));
    }
    peintre.circle_filled(centre, 36.0, voile(couleur, 0.14 + 0.10 * vif));
}

/// L'étoile d'une carte. Vrai si on vient de cliquer dessus.
fn bouton_favori(ui: &Ui, carte: &Response, cadre: Rect, favorite: bool) -> bool {
    let aide = if favorite {
        "Retirer des favoris"
    } else {
        "Ajouter aux favoris"
    };
    let reponse = ui
        .interact(cadre, carte.id.with("favori"), Sense::click())
        .on_hover_text(aide);
    let couleur = match (favorite, reponse.hovered()) {
        (true, _) => OR,
        (false, true) => PARCHEMIN,
        (false, false) => GRIS,
    };
    etoile(ui.painter(), cadre.center(), 8.0, couleur, favorite);
    reponse.clicked()
}

fn basculer_favori(contexte: &Contexte, id: &str) {
    {
        let mut reglages = contexte.etat.r();
        if reglages.favoris.iter().any(|favori| favori == id) {
            reglages.favoris.retain(|favori| favori != id);
        } else {
            reglages.favoris.push(id.into());
        }
    }
    contexte.etat.sauver();
}
