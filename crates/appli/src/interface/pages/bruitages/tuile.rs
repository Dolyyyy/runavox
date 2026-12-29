//! Un bruitage à l'écran : on clique, ça joue ; on reclique, ça s'arrête.
use super::volume;
use crate::{
    coeur::{EnCours, Ordre},
    etat::{Action, Etat, Public, s_arrete_au_clic},
    interface::{
        Contexte,
        cadrans::{Glissiere, anneau},
        composants::{carre, etoile, symbole_arret},
        en_cours::temps_restant,
        fenetres::Fenetre,
        icones::{self, Icones},
        pages::raccourci_court,
        theme::{
            CARTE, CARTE_CLAIRE, GRIS, NUIT, OR, PARCHEMIN, ROSE, SURVOL, VERT, couleur_rayon,
            gras, voile,
        },
    },
    sons::{self, Rayon},
};
use eframe::egui::{
    Align, Align2, Color32, CursorIcon, Id, Layout, Rect, Response, Sense, Ui, UiBuilder, Vec2,
    pos2, text::LayoutJob, vec2,
};
use runavox_moteur::genres::Reglage;

const VOLUME: Reglage = volume("Volume de ce son", 1.0);

pub struct Tuile {
    pub id: String,
    pub nom: String,
    pub icone: &'static str,
    /// Rien pour un son ajouté par la personne.
    pub rayon: Option<Rayon>,
    pub favori: bool,
}

impl Tuile {
    /// Les sons de la personne d'abord, puis les sons livrés.
    pub fn toutes(etat: &Etat) -> Vec<Self> {
        let reglages = etat.r();
        let favori = |id: &str| reglages.favoris_sons.iter().any(|favori| favori == id);
        let miens = reglages.sons.iter().map(|son| Self {
            id: son.id.clone(),
            nom: son.nom.clone(),
            icone: icones::NOTES,
            rayon: None,
            favori: favori(&son.id),
        });
        let livres = sons::LIVRES.iter().map(|bruit| Self {
            id: bruit.id.into(),
            nom: bruit.nom.into(),
            icone: bruit.icone,
            rayon: Some(bruit.rayon),
            favori: favori(bruit.id),
        });
        miens.chain(livres).collect()
    }

    pub fn afficher(
        &self,
        ui: &mut Ui,
        contexte: &mut Contexte,
        cadre: Rect,
        joue: Option<&EnCours>,
    ) {
        self.jouable(ui, contexte, cadre, joue);
        self.outils(ui, contexte, cadre, joue);
    }

    /// Le haut de la tuile, où l'on clique pour jouer.
    fn jouable(&self, ui: &Ui, contexte: &Contexte, cadre: Rect, joue: Option<&EnCours>) {
        let haut = cadre.with_max_y(cadre.top() + 62.0);
        let reponse = ui
            .interact(haut, Id::unique(("son", &self.id)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let vive = reponse.hovered() || joue.is_some();
        ui.painter()
            .rect_filled(cadre, 12.0, if vive { CARTE_CLAIRE } else { CARTE });
        self.pastille(ui, contexte, haut, joue);
        let droite = self.a_droite(ui, contexte, haut, &reponse, joue);
        self.ecrire_nom(ui, haut, droite);
        if reponse.clicked() {
            contexte.etat.jouer(&self.id, Public::ToutLeMonde);
        } else if reponse.secondary_clicked() {
            contexte.etat.lancer(&self.id, Public::ToutLeMonde);
        }
    }

    /// L'icône ; pendant la lecture, l'avancement et de quoi arrêter.
    fn pastille(&self, ui: &Ui, contexte: &Contexte, haut: Rect, joue: Option<&EnCours>) {
        let peintre = ui.painter();
        let centre = pos2(haut.left() + 34.0, haut.center().y);
        let Some(joue) = joue else {
            let couleur = self.rayon.map_or(ROSE, couleur_rayon);
            peintre.circle_filled(centre, 21.0, voile(couleur, 0.16));
            let icones = &contexte.icones;
            icones.peindre(peintre, self.icone, carre(centre, 26.0), couleur);
            return;
        };
        let couleur = couleur_en_cours(joue);
        peintre.circle_filled(centre, 21.0, voile(couleur, 0.2));
        let part = if joue.boucle { 1.0 } else { joue.avancement() };
        anneau(peintre, centre, 21.0, part, couleur);
        if s_arrete_au_clic(joue) {
            symbole_arret(peintre, centre, 7.0, couleur);
        } else {
            let icones = &contexte.icones;
            icones.peindre(peintre, self.icone, carre(centre, 26.0), couleur);
        }
    }

    /// Le temps qui reste ou l'étoile des favoris. Rend la largeur prise.
    fn a_droite(
        &self,
        ui: &Ui,
        contexte: &Contexte,
        haut: Rect,
        tuile: &Response,
        joue: Option<&EnCours>,
    ) -> f32 {
        let mut prise = 10.0;
        if self.favori || tuile.contains_pointer() {
            let centre = pos2(haut.right() - 18.0, haut.top() + 18.0);
            let aide = if self.favori {
                "Retirer des favoris"
            } else {
                "Ajouter aux favoris"
            };
            let reponse = ui
                .interact(carre(centre, 28.0), tuile.id.with("favori"), Sense::click())
                .on_hover_text(aide);
            let couleur = match (self.favori, reponse.hovered()) {
                (true, _) => OR,
                (false, true) => PARCHEMIN,
                (false, false) => GRIS,
            };
            etoile(ui.painter(), centre, 7.5, couleur, self.favori);
            if reponse.clicked() {
                contexte.etat.basculer_son_favori(&self.id);
            }
            prise = 32.0;
        }
        if let Some(reste) = joue.and_then(temps_restant) {
            let place = haut.right_bottom() - vec2(12.0, 6.0);
            let couleur = joue.map_or(OR, couleur_en_cours);
            ui.painter()
                .text(place, Align2::RIGHT_BOTTOM, reste, gras(14.0), couleur);
            prise = 46.0;
        }
        prise
    }

    fn ecrire_nom(&self, ui: &Ui, haut: Rect, droite: f32) {
        let largeur = haut.width() - 64.0 - droite;
        let mut travail = LayoutJob::simple(self.nom.clone(), gras(16.0), PARCHEMIN, largeur);
        travail.wrap.max_rows = 2;
        let nom = ui.painter().layout_job(travail);
        let coin = pos2(haut.left() + 64.0, haut.center().y - nom.size().y / 2.0);
        ui.painter().galley(coin, nom, PARCHEMIN);
    }

    /// Le bas de la tuile : boucle, écoute discrète, retouche, raccourci et volume.
    fn outils(&self, ui: &mut Ui, contexte: &mut Contexte, cadre: Rect, joue: Option<&EnCours>) {
        let bas = Rect::from_min_max(cadre.min + vec2(12.0, 68.0), cadre.max - vec2(10.0, 8.0));
        let mut enfant = ui.new_child(
            UiBuilder::new()
                .id_salt(&self.id)
                .max_rect(bas)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let ui = &mut enfant;
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.spacing_mut().button_padding = vec2(8.0, 4.0);
        let etat = contexte.etat.clone();
        let tourne = etat.tourne_en_boucle(&self.id);
        let aide = "Faire tourner ce son en boucle, jusqu'à ce que tu l'arrêtes";
        if petit(
            ui,
            &contexte.icones,
            icones::BOUCLE,
            aide,
            tourne.then_some(OR),
        )
        .clicked()
        {
            etat.basculer_boucle(&self.id);
        }
        let discret = joue.is_some_and(|joue| joue.pour_moi).then_some(VERT);
        let aide = "Écouter pour toi seul : le jeu ne l'entend pas";
        if petit(ui, &contexte.icones, icones::CASQUE, aide, discret).clicked() {
            etat.jouer(&self.id, Public::MoiSeul);
        }
        if self.rayon.is_none() {
            let aide = "Renommer, couper ou supprimer ce son";
            if petit(ui, &contexte.icones, icones::PLUME, aide, None).clicked() {
                contexte.fenetre = Fenetre::retoucher(&etat, &self.id);
            }
        }
        raccourci_court(ui, contexte, &Action::Son(self.id.clone()));
        if ui.available_width() > 30.0 {
            self.volume(ui, &etat);
        }
    }

    fn volume(&self, ui: &mut Ui, etat: &Etat) {
        let actuel = etat.r().vol_son.get(&self.id).copied();
        let mut position = VOLUME.position(actuel.unwrap_or(VOLUME.defaut));
        let glissiere = Glissiere::pour(&VOLUME, VOLUME.defaut);
        let reponse = glissiere.afficher(ui, &mut position);
        if reponse.on_hover_text(VOLUME.nom).changed() {
            let volume = VOLUME.valeur(position);
            etat.r().vol_son.insert(self.id.clone(), volume);
            let id = self.id.clone();
            etat.ordre(Ordre::Volume { id, volume });
            etat.sauver();
        }
    }
}

/// En vert ce qu'on est seul à entendre, en or ce que le jeu entend aussi.
fn couleur_en_cours(joue: &EnCours) -> Color32 {
    if joue.pour_moi { VERT } else { OR }
}

/// Petit bouton d'une tuile. Allumé, il prend sa couleur.
fn petit(
    ui: &mut Ui,
    icones: &Icones,
    icone: &str,
    aide: &str,
    allume: Option<Color32>,
) -> Response {
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    let reponse = reponse
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(aide);
    let (fond, encre) = match (allume, reponse.hovered()) {
        (Some(couleur), _) => (couleur, NUIT),
        (None, true) => (SURVOL, PARCHEMIN),
        (None, false) => (voile(SURVOL, 0.55), GRIS),
    };
    ui.painter().rect_filled(cadre, 7.0, fond);
    icones.peindre(ui.painter(), icone, carre(cadre.center(), 17.0), encre);
    reponse
}
