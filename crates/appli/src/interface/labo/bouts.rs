//! Les deux bouts de la chaîne : le micro au début, la voix finale et ses boutons à la fin.
use super::toile::Scene;
use crate::{
    etat::Action,
    interface::{
        Contexte,
        cadrans::{anneau, arc, symbole_marche},
        composants::{carre, disque, part_du_niveau, symbole_arret, symbole_lecture},
        icones,
        lecteur::ecoute::{self, Suivi},
        theme::{
            CARTE, CARTE_CLAIRE, GRIS, NUIT, OR, OR_CLAIR, PARCHEMIN, PRESSE, ROUGE, TOILE, TRAIT,
            VERT, couleur_categorie, gras, voile,
        },
    },
    phrase::Etape,
    voix::Voix,
};
use eframe::egui::{Align2, Color32, Id, Pos2, Stroke, Ui, vec2};

/// Rayon des deux boutons sous la voix finale.
const RAYON: f32 = 15.0;

struct Bout<'a> {
    centre: Pos2,
    icone: &'a str,
    nom: &'a str,
    niveau: f32,
    couleur: Color32,
}

pub fn afficher(ui: &Ui, contexte: &Contexte, scene: &Scene, voix: &Voix) {
    let (Some(debut), Some(fin)) = (scene.centres.first(), scene.centres.last()) else {
        return;
    };
    Bout {
        centre: *debut,
        icone: icones::MICRO,
        nom: "Ton micro",
        niveau: contexte.niveaux.micro,
        couleur: GRIS,
    }
    .peindre(contexte, scene, GRIS);
    let (couleur, encre) = if scene.actif {
        (couleur_categorie(&voix.categorie), PARCHEMIN)
    } else {
        (GRIS, GRIS)
    };
    Bout {
        centre: *fin,
        icone: &voix.icone,
        nom: "Voix finale",
        niveau: contexte.niveaux.sortie,
        couleur,
    }
    .peindre(contexte, scene, encre);
    // Assez bas pour laisser la place du nom.
    let ligne = *fin + vec2(0.0, 41.0 * scene.echelle + 50.0);
    marche(ui, contexte, scene, ligne - vec2(19.0, 0.0));
    ecouter(ui, contexte, scene, ligne + vec2(19.0, 0.0));
}

impl Bout<'_> {
    fn peindre(&self, contexte: &Contexte, scene: &Scene, encre: Color32) {
        let echelle = scene.echelle;
        let (peintre, centre) = (&scene.peintre, self.centre);
        peintre.circle_filled(centre, 38.0 * echelle, TOILE);
        peintre.circle_filled(centre, 32.0 * echelle, CARTE);
        peintre.circle_filled(centre, 32.0 * echelle, voile(self.couleur, 0.16));
        let rayon = 37.0 * echelle;
        arc(peintre, centre, rayon, 0.0, 1.0, Stroke::new(3.0, TRAIT));
        let part = part_du_niveau(self.niveau).max(0.001);
        let plume = Stroke::new(3.0, self.couleur);
        arc(peintre, centre, rayon, 0.0, part, plume);
        let cadre = carre(centre, 38.0 * echelle);
        contexte
            .icones
            .peindre(peintre, self.icone, cadre, self.couleur);
        let place = centre + vec2(0.0, 41.0 * echelle + 11.0);
        peintre.text(place, Align2::CENTER_TOP, self.nom, gras(14.5), encre);
    }
}

/// Couper tout, pour comparer avec sa vraie voix.
fn marche(ui: &Ui, contexte: &Contexte, scene: &Scene, place: Pos2) {
    let id = Id::unique("marche-finale");
    let fonds = (CARTE_CLAIRE, PRESSE);
    let reponse = disque(ui, &scene.peintre, id, place, RAYON, fonds);
    let (couleur, aide) = if scene.actif {
        (VERT, "Repasser à ta vraie voix")
    } else {
        (ROUGE, "Remettre la voix transformée")
    };
    symbole_marche(&scene.peintre, place, 6.0, couleur);
    if reponse.on_hover_text(aide).clicked() {
        contexte.etat.faire(&Action::Transformer, true);
    }
}

/// Entendre la phrase témoin dans cette voix.
fn ecouter(ui: &Ui, contexte: &Contexte, scene: &Scene, place: Pos2) {
    let peintre = &scene.peintre;
    let id = Id::unique("ecoute-finale");
    let reponse = disque(ui, peintre, id, place, RAYON, (OR, OR_CLAIR));
    let suivi = Suivi::lire(&contexte.etat);
    let aide = match suivi.etape {
        Etape::Repos if !suivi.prete() => {
            let cadre = carre(place, 17.0);
            contexte.icones.peindre(peintre, icones::MICRO, cadre, NUIT);
            "Enregistrer une phrase pour t'écouter"
        }
        Etape::Repos => {
            symbole_lecture(peintre, place, 6.0, NUIT);
            "Écouter ma phrase"
        }
        Etape::Joue | Etape::Enregistre => {
            symbole_arret(peintre, place, 4.5, NUIT);
            "Arrêter"
        }
    };
    if suivi.joue() {
        anneau(peintre, place, RAYON + 3.5, suivi.avancement(), OR);
    }
    if reponse.on_hover_text(aide).clicked() {
        ecoute::basculer(&contexte.etat);
    }
}
