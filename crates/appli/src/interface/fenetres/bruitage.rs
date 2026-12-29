//! Fabriquer son propre bruitage : l'enregistrer, le nommer, en garder la bonne partie.
use super::{Fenetre, Suite, champ_long, choisir, entete};
use crate::{
    coeur::{Ordre, PRISE_MAX},
    etat::{Etat, NOM_DE_SON_MAX, Public, Son},
    interface::{
        composants::{Bouton, option, part_du_niveau},
        icones::{self, Icones},
        lecteur::onde,
        theme::{CARTE, GRIS, NUIT, OR, PARCHEMIN, ROUGE, titre, voile},
    },
    sons::Echantillon,
};
use eframe::egui::{Align2, CursorIcon, Id, Rect, RichText, Sense, Ui, pos2, vec2};
use runavox_moteur::unites::FREQUENCE;

const HAUTEUR: f32 = 96.0;
/// Ce qu'on garde au moins d'un son coupé, en secondes.
const MORCEAU_MIN: f32 = 0.1;

/// La fenêtre d'enregistrement, avant et pendant.
pub(super) fn enregistrer(ui: &mut Ui, etat: &Etat, icones: &Icones) -> Suite {
    entete(ui, "Enregistrer un son");
    let Some(position) = etat.prise_en_cours() else {
        return avant(ui, etat, icones);
    };
    let secondes = position as f32 / FREQUENCE;
    let (cadre, _) = ui.allocate_exact_size(vec2(ui.available_width(), HAUTEUR), Sense::hover());
    let peintre = ui.painter();
    peintre.rect_filled(cadre, 12.0, voile(ROUGE, 0.12));
    let niveau = part_du_niveau(etat.partage.niv_e());
    peintre.circle_filled(cadre.center(), 24.0 + 20.0 * niveau, voile(ROUGE, 0.35));
    peintre.circle_filled(cadre.center(), 22.0, ROUGE);
    let duree = format!("{secondes:.0}");
    let police = titre(20.0);
    peintre.text(cadre.center(), Align2::CENTER_CENTER, duree, police, NUIT);
    let aide = format!(
        "Ça enregistre. Arrêt tout seul au bout de {:.0} s.",
        PRISE_MAX.0
    );
    ui.label(RichText::new(aide).color(GRIS));
    let choix = choisir(ui, icones, Bouton::new("C'est bon"), "Jeter");
    match choix {
        Some(true) => etat.ordre(Ordre::FinBruitage),
        Some(false) => etat.jeter_prise(),
        None => {}
    }
    Suite::fermer_si(choix.is_some())
}

fn avant(ui: &mut Ui, etat: &Etat, icones: &Icones) -> Suite {
    let aide = "Une porte, un cri, un rire, un objet qui tombe : fais-le devant ton micro. Tu \
                pourras ensuite le couper, le nommer et lui donner un raccourci.";
    ui.label(RichText::new(aide).color(GRIS));
    ui.add_space(4.0);
    let mut transformee = etat.r().prise_transformee;
    let voix = etat.courante().nom;
    if option(
        ui,
        &format!("Avec ma voix en «\u{a0}{voix}\u{a0}»"),
        &mut transformee,
    ) {
        etat.r().prise_transformee = transformee;
        etat.sauver();
    }
    ui.add_space(4.0);
    let commencer = Bouton::new("Commencer").icone(icones::MICRO);
    match choisir(ui, icones, commencer, "Annuler") {
        Some(true) => etat.enregistrer_bruitage(),
        Some(false) => return Suite::Fermer,
        None => {}
    }
    Suite::Rester
}

/// Un son de la personne en train d'être retouché.
pub struct Retouche {
    /// Tel qu'il était en ouvrant la fenêtre, pour tout annuler.
    avant: Son,
    nom: String,
    son: Echantillon,
    cretes: Vec<f32>,
    /// Bords de la partie gardée, en secondes.
    debut: f32,
    fin: f32,
    /// Il vient d'être enregistré : on peut encore le refaire.
    neuf: bool,
}

impl Retouche {
    /// Rien si le son n'est pas à la personne, ou pas encore chargé.
    pub(super) fn new(etat: &Etat, id: &str, neuf: bool) -> Option<Self> {
        let avant = etat.r().sons.iter().find(|son| son.id == id).cloned()?;
        let son = etat.son(id)?;
        let duree = son.len() as f32 / FREQUENCE;
        let (debut, fin) = avant.coupe.unwrap_or((0.0, duree));
        Some(Self {
            nom: avant.nom.clone(),
            cretes: onde::reduire(&son, 600),
            debut: debut.clamp(0.0, duree),
            fin: fin.clamp(0.0, duree),
            avant,
            son,
            neuf,
        })
    }

    fn duree(&self) -> f32 {
        self.son.len() as f32 / FREQUENCE
    }

    fn garder(&self, etat: &Etat) {
        let entier = self.debut <= 0.0 && self.fin >= self.duree();
        let coupe = (!entier).then_some((self.debut, self.fin));
        etat.modifier_son(&self.avant.id, &self.nom, coupe);
    }

    pub(super) fn annuler(&self, etat: &Etat) {
        etat.arreter_son(&self.avant.id);
        etat.modifier_son(&self.avant.id, &self.avant.nom, self.avant.coupe);
    }

    pub(super) fn afficher(&mut self, ui: &mut Ui, etat: &Etat, icones: &Icones) -> Suite {
        entete(
            ui,
            if self.neuf {
                "Ton nouveau son"
            } else {
                "Retoucher ce son"
            },
        );
        champ_long(ui, &mut self.nom, NOM_DE_SON_MAX);
        ui.add_space(4.0);
        let joue = etat.lire(&etat.partage.jouent);
        let joue = joue.into_iter().find(|joue| joue.id == self.avant.id);
        let lu = joue
            .as_ref()
            .map(|joue| self.debut + joue.position as f32 / FREQUENCE);
        if self.onde(ui, lu) {
            etat.arreter_son(&self.avant.id);
        }
        let garde = format!("{:.1} s", self.fin - self.debut).replace('.', ",");
        let aide = format!("{garde}. Glisse les deux bords pour ne garder que la bonne partie.");
        ui.label(RichText::new(aide).color(GRIS));
        ui.add_space(4.0);
        self.boutons(ui, etat, icones, joue.is_some())
    }

    fn boutons(&self, ui: &mut Ui, etat: &Etat, icones: &Icones, joue: bool) -> Suite {
        let id = &self.avant.id;
        ui.horizontal(|ui| {
            let garder = Bouton::new("Enregistrer").important();
            if garder.afficher(ui, icones).clicked() {
                etat.arreter_son(id);
                self.garder(etat);
                return Suite::Fermer;
            }
            let ecouter =
                Bouton::new(if joue { "Arrêter" } else { "Écouter" }).icone(icones::CASQUE);
            if ecouter.afficher(ui, icones).clicked() {
                if joue {
                    etat.arreter_son(id);
                } else {
                    self.garder(etat);
                    etat.lancer(id, Public::MoiSeul);
                }
            }
            if self.neuf && Bouton::new("Refaire").afficher(ui, icones).clicked() {
                etat.supprimer_son(id);
                return Suite::Ouvrir(Fenetre::Enregistrer);
            }
            if Bouton::new("Supprimer").afficher(ui, icones).clicked() {
                etat.arreter_son(id);
                if !self.neuf {
                    return Suite::Ouvrir(Fenetre::supprimer_son(id, &self.nom));
                }
                etat.supprimer_son(id);
                return Suite::Fermer;
            }
            Suite::Rester
        })
        .inner
    }

    /// La forme du son et ses deux bords. Vrai si l'un d'eux vient de bouger.
    fn onde(&mut self, ui: &mut Ui, lu: Option<f32>) -> bool {
        let taille = vec2(ui.available_width(), HAUTEUR);
        let (cadre, _) = ui.allocate_exact_size(taille, Sense::hover());
        ui.painter().rect_filled(cadre, 12.0, CARTE);
        let zone = cadre.shrink2(vec2(14.0, 12.0));
        let duree = self.duree().max(MORCEAU_MIN);
        let x = |secondes: f32| zone.left() + zone.width() * secondes / duree;
        let cretes = onde::reduire(&self.cretes, onde::barres(zone.width()));
        onde::peindre(ui.painter(), zone, &cretes, 1.0);
        let cache = voile(NUIT, 0.72);
        let gauche = cadre.with_max_x(x(self.debut));
        let droite = cadre.with_min_x(x(self.fin));
        ui.painter().rect_filled(gauche, 12.0, cache);
        ui.painter().rect_filled(droite, 12.0, cache);
        if let Some(lu) = lu {
            let trait_ = Rect::from_center_size(pos2(x(lu), cadre.center().y), vec2(2.0, HAUTEUR));
            ui.painter().rect_filled(trait_, 1.0, PARCHEMIN);
        }
        let par_pixel = duree / zone.width();
        let debut = poignee(ui, "debut", x(self.debut), cadre) * par_pixel;
        let fin = poignee(ui, "fin", x(self.fin), cadre) * par_pixel;
        self.deplacer(debut, fin);
        debut != 0.0 || fin != 0.0
    }

    /// Bouge les bords d'autant de secondes, sans qu'ils se croisent ni sortent du son.
    fn deplacer(&mut self, debut: f32, fin: f32) {
        self.debut = (self.debut + debut).min(self.fin - MORCEAU_MIN).max(0.0);
        self.fin = (self.fin + fin)
            .max(self.debut + MORCEAU_MIN)
            .min(self.duree());
    }
}

/// Un bord à glisser. Rend son déplacement, en pixels.
fn poignee(ui: &Ui, nom: &str, x: f32, cadre: Rect) -> f32 {
    let place = Rect::from_center_size(pos2(x, cadre.center().y), vec2(20.0, cadre.height()));
    let reponse = ui
        .interact(place, Id::unique(("bord", nom)), Sense::drag())
        .on_hover_cursor(CursorIcon::ResizeHorizontal);
    let epaisseur = if reponse.hovered() || reponse.dragged() {
        5.0
    } else {
        3.0
    };
    let trait_ = Rect::from_center_size(place.center(), vec2(epaisseur, cadre.height()));
    ui.painter().rect_filled(trait_, 2.0, OR);
    ui.painter().circle_filled(place.center(), 7.0, OR);
    reponse.drag_delta().x
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn retouche(secondes: f32) -> Retouche {
        Retouche {
            avant: Son {
                id: "u-1".into(),
                nom: "Porte".into(),
                fichier: "u-1.wav".into(),
                coupe: None,
            },
            nom: "Porte".into(),
            son: Arc::new(vec![0.1; (secondes * FREQUENCE) as usize]),
            cretes: vec![],
            debut: 0.0,
            fin: secondes,
            neuf: false,
        }
    }

    #[test]
    fn les_bords_ne_se_croisent_pas_et_restent_dans_le_son() {
        let mut son = retouche(2.0);
        son.deplacer(0.5, -0.5);
        assert_eq!((son.debut, son.fin), (0.5, 1.5));
        son.deplacer(9.0, 0.0);
        assert!((son.fin - son.debut - MORCEAU_MIN).abs() < 1e-4);
        son.deplacer(-9.0, 9.0);
        assert_eq!((son.debut, son.fin), (0.0, 2.0));
        son.deplacer(0.0, -9.0);
        assert!(son.fin >= MORCEAU_MIN);
    }
}
