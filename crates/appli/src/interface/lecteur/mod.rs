//! Le lecteur de la barre du bas : on enregistre une phrase une fois, puis on l'entend dans
//! toutes les voix.
pub mod ecoute;
pub mod onde;
mod options;

use super::{
    Contexte,
    cadrans::anneau,
    composants::{Bouton, carre, disque, outil, part_du_niveau, symbole_arret, symbole_lecture},
    icones,
    theme::{
        CARTE, GRIS, NUIT, OR, OR_CLAIR, PANNEAU, PARCHEMIN, ROUGE, ROUGE_CLAIR, TRAIT, gras,
        texte, voile,
    },
};
use crate::{coeur::Ordre, phrase::Etape};
use ecoute::Suivi;
use eframe::egui::{
    Align, Color32, CursorIcon, Frame, Id, Layout, Margin, Popup, PopupCloseBehavior, Rect,
    RectAlign, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2,
};
use options::OptionPhrase;
use runavox_moteur::unites::FREQUENCE;
use std::sync::{Arc, atomic::Ordering::Relaxed};

/// Au-delà, les trois interrupteurs tiennent dans la barre ; sinon, ils se rangent.
const LARGEUR_CONFORT: f32 = 700.0;
const HAUTEUR: f32 = 46.0;
/// Crêtes gardées en mémoire, de quoi remplir un très grand écran.
const FINESSE: usize = 800;
/// En échantillons : trente barres par seconde pendant l'enregistrement.
const DUREE_D_UNE_BARRE: usize = FREQUENCE as usize / 30;

#[derive(Default)]
pub struct Lecteur {
    phrase: Option<Arc<Vec<f32>>>,
    cretes: Vec<f32>,
    /// Niveaux entendus depuis le début de l'enregistrement.
    direct: Vec<f32>,
    /// Les options rangées sont ouvertes.
    options: bool,
}

impl Lecteur {
    /// Prend toute la largeur qui reste.
    pub fn afficher(&mut self, ui: &mut Ui, contexte: &Contexte) {
        self.suivre(contexte);
        let suivi = Suivi::lire(&contexte.etat);
        let largeur = match suivi.etape {
            Etape::Repos if !suivi.prete() => ui.available_width().min(430.0),
            _ => ui.available_width(),
        };
        let (cadre, _) = ui.allocate_exact_size(vec2(largeur, HAUTEUR), Sense::hover());
        let mut dedans = ui.new_child(
            UiBuilder::new()
                .id_salt("lecteur")
                .max_rect(cadre.shrink2(vec2(6.0, 0.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        let ui = &mut dedans;
        ui.spacing_mut().item_spacing.x = 8.0;
        match suivi.etape {
            Etape::Enregistre => self.enregistrement(ui, contexte, cadre, suivi),
            Etape::Repos | Etape::Joue if suivi.prete() => {
                self.lecture(ui, contexte, cadre, suivi);
            }
            Etape::Repos | Etape::Joue => invitation(ui, contexte, cadre),
        }
    }

    #[cfg(not(windows))]
    pub(super) fn montrer_options(&mut self, ouvertes: bool) {
        self.options = ouvertes;
    }

    /// Refait la forme d'onde quand la phrase change.
    fn suivre(&mut self, contexte: &Contexte) {
        let phrase = contexte.etat.lire(&contexte.etat.phrase);
        let meme = match (&self.phrase, &phrase) {
            (Some(ancienne), Some(nouvelle)) => Arc::ptr_eq(ancienne, nouvelle),
            (None, None) => true,
            (Some(_), None) | (None, Some(_)) => false,
        };
        if !meme {
            let son = phrase.as_deref().map_or(&[][..], Vec::as_slice);
            self.cretes = onde::reduire(son, FINESSE);
            self.phrase = phrase;
        }
        if contexte.etat.etape_phrase() == Etape::Enregistre {
            let partage = &contexte.etat.partage;
            // Selon le temps enregistré, et non le nombre d'images dessinées : l'onde défile
            // toujours à la même vitesse.
            let barres = partage.phrase_position.load(Relaxed) as usize / DUREE_D_UNE_BARRE;
            let niveau = part_du_niveau(partage.niv_e());
            self.direct.resize(barres, niveau);
        } else {
            self.direct.clear();
        }
    }

    fn enregistrement(&self, ui: &mut Ui, contexte: &Contexte, cadre: Rect, suivi: Suivi) {
        ui.painter().rect_filled(cadre, 12.0, voile(ROUGE, 0.14));
        let instant = ui.input(|entrees| entrees.time) as f32;
        let souffle = 0.5 + 0.5 * (instant * 4.0).sin();
        let finir = bouton_rond(ui, "finir", ROUGE, ROUGE_CLAIR);
        let centre = finir.rect.center();
        let lueur = voile(ROUGE, 0.25 * souffle);
        ui.painter()
            .circle_stroke(centre, 20.0, Stroke::new(5.0, lueur));
        symbole_arret(ui.painter(), centre, 5.0, NUIT);
        anneau(ui.painter(), centre, 20.0, suivi.reste(), ROUGE);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let fini = Bouton::new("C'est bon").afficher(ui, &contexte.icones);
            if fini.clicked() || finir.on_hover_text("J'ai fini de parler").clicked() {
                contexte.etat.ordre(Ordre::FinEnregistrer);
            }
            let reste = format!("{} s", suivi.secondes_restantes());
            chiffre(ui, &reste, PARCHEMIN)
                .on_hover_text("L'enregistrement s'arrête tout seul au bout de 30 secondes");
            let zone = ui.available_rect_before_wrap();
            let zone = zone.shrink2(vec2(4.0, 8.0));
            onde::peindre_direct(ui.painter(), zone, &self.direct, ROUGE);
        });
    }

    fn lecture(&mut self, ui: &mut Ui, contexte: &Contexte, cadre: Rect, suivi: Suivi) {
        ui.painter().rect_filled(cadre, 12.0, CARTE);
        let etat = &contexte.etat;
        let jouer = bouton_rond(ui, "jouer", OR, OR_CLAIR);
        let (centre, aide) = (jouer.rect.center(), "Ta phrase, dite par la voix choisie");
        if suivi.joue() {
            symbole_arret(ui.painter(), centre, 5.0, NUIT);
        } else {
            symbole_lecture(ui.painter(), centre, 7.0, NUIT);
        }
        if jouer.on_hover_text(aide).clicked() {
            ecoute::basculer(etat);
        }
        let confort = cadre.width() >= LARGEUR_CONFORT;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if confort {
                for option in OptionPhrase::TOUTES.into_iter().rev() {
                    option.puce(ui, contexte, suivi.joue());
                }
            } else {
                options_rangees(ui, contexte, suivi.joue(), &mut self.options);
            }
            if outil(ui, &contexte.icones, icones::CORBEILLE, "Effacer ma phrase").clicked() {
                etat.effacer_phrase();
            }
            if outil(
                ui,
                &contexte.icones,
                icones::MICRO,
                "Enregistrer une autre phrase",
            )
            .clicked()
            {
                ecoute::enregistrer(etat);
            }
            let duree = format!("{:.1} s", suivi.duree()).replace('.', ",");
            chiffre(ui, &duree, GRIS);
            self.forme_d_onde(ui, contexte, suivi);
        });
    }

    fn forme_d_onde(&self, ui: &mut Ui, contexte: &Contexte, suivi: Suivi) {
        let taille = vec2(ui.available_width(), HAUTEUR - 12.0);
        let (zone, reponse) = ui.allocate_exact_size(taille, Sense::click());
        let zone = zone.shrink2(vec2(4.0, 2.0));
        let cretes = onde::reduire(&self.cretes, onde::barres(zone.width()));
        onde::peindre(ui.painter(), zone, &cretes, suivi.avancement());
        if reponse
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Clique sur une voix pour l'entendre dire ta phrase")
            .clicked()
        {
            ecoute::basculer(&contexte.etat);
        }
    }
}

/// Première fois : une phrase pour comprendre, un clic pour commencer.
fn invitation(ui: &Ui, contexte: &Contexte, cadre: Rect) {
    let reponse = ui
        .interact(cadre, Id::unique("invitation"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let instant = ui.input(|entrees| entrees.time) as f32;
    let souffle = 0.5 + 0.5 * (instant * 2.2).sin();
    let vif = ui.ctx().animate_bool(reponse.id, reponse.hovered());
    let peintre = ui.painter();
    peintre.rect_filled(cadre, 12.0, voile(OR, 0.10 + 0.08 * vif));
    let bord = Stroke::new(1.0, voile(OR, 0.35 + 0.35 * souffle));
    peintre.rect_stroke(cadre, 12.0, bord, StrokeKind::Inside);
    let centre = pos2(cadre.left() + 25.0, cadre.center().y);
    peintre.circle_filled(centre, 17.0, if reponse.hovered() { OR_CLAIR } else { OR });
    let icone = carre(centre, 20.0);
    contexte.icones.peindre(peintre, icones::MICRO, icone, NUIT);
    let largeur = cadre.width() - 62.0;
    let ligne = |y: f32, contenu: &str, police, couleur| {
        let coupe = peintre.layout(contenu.into(), police, couleur, largeur);
        let dedans = peintre.with_clip_rect(cadre.shrink2(vec2(10.0, 0.0)));
        dedans.galley(cadre.min + vec2(52.0, y), coupe, couleur);
    };
    ligne(4.0, "Enregistre une phrase", gras(16.0), PARCHEMIN);
    let suite = "Dis-la une fois, écoute-la dans toutes les voix.";
    ligne(24.0, suite, texte(14.0), GRIS);
    if reponse.clicked() {
        ecoute::enregistrer(&contexte.etat);
    }
}

/// Un bouton qui ouvre les trois interrupteurs, quand la barre est étroite.
fn options_rangees(ui: &mut Ui, contexte: &Contexte, joue: bool, ouvertes: &mut bool) {
    let bouton = outil(
        ui,
        &contexte.icones,
        icones::CURSEURS,
        "Options de la phrase",
    );
    if bouton.clicked() {
        *ouvertes = !*ouvertes;
    }
    // Ce que les autres entendent ne doit jamais être caché dans une petite fenêtre.
    if OptionPhrase::EnJeu.allumee(contexte) {
        OptionPhrase::EnJeu.puce(ui, contexte, joue);
    }
    let cadre = Frame::new()
        .fill(PANNEAU)
        .stroke(Stroke::new(1.0, TRAIT))
        .corner_radius(12)
        .inner_margin(Margin::same(8));
    Popup::from_response(&bouton)
        .open_bool(ouvertes)
        .align(RectAlign::TOP_END)
        .gap(12.0)
        .frame(cadre)
        .width(350.0)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(350.0);
            for option in OptionPhrase::TOUTES {
                option.ligne(ui, contexte, joue);
            }
        });
}

/// Le gros bouton rond à gauche du lecteur.
fn bouton_rond(ui: &mut Ui, nom: &str, repos: Color32, survol: Color32) -> Response {
    let (cadre, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
    let id = ui.scope_id().with(nom);
    disque(ui, ui.painter(), id, cadre.center(), 17.0, (repos, survol))
}

/// Un nombre qui change, sans faire bouger ce qui l'entoure.
fn chiffre(ui: &mut Ui, contenu: &str, couleur: Color32) -> Response {
    let (cadre, reponse) = ui.allocate_exact_size(vec2(46.0, 24.0), Sense::hover());
    let ecrit = ui
        .painter()
        .layout_no_wrap(contenu.into(), gras(15.0), couleur);
    let coin = cadre.center() - ecrit.size() / 2.0;
    ui.painter().galley(coin, ecrit, couleur);
    reponse
}
