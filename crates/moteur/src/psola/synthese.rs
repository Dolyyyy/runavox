//! Repose les périodes de la voix, plus serrées pour l'aigu, plus espacées pour le grave.
use super::{
    FE, RETARD,
    anneau::Anneau,
    gamme::accrocher,
    grain::{Grain, Lecture, Source},
    marques::{Marque, Marques, PERIODE_SOURDE},
    reglages::{Couche, Gorge},
};
use crate::{
    effets::hasard::{Derive, Hasard},
    unites::{DemiTons, Hertz},
};

/// Au-delà de ce retard, en échantillons, on saute au présent au lieu de rattraper.
const TROP_TARD: f64 = 4000.0;
/// Demi-largeur maximale d'un grain : il doit tenir dans le retard de la gorge.
const DEMI_GRAIN_MAX: f32 = RETARD as f32 * 0.52;
/// Grains du murmure : courts, posés au hasard autour de cet écart, en échantillons.
const DEMI_GRAIN_SOUFFLE: f32 = 150.0;
const ECART_SOUFFLE: f32 = 60.0;
/// Une voix plus aiguë vient aussi d'un corps plus petit : part de la hauteur donnée à la taille
/// quand on adapte le personnage à la personne.
const TAILLE_PAR_DEMI_TON: f32 = 0.27;
/// Une consonne sourde se fait au bord des lèvres, pas dans la gorge : elle ne prend que cette part
/// de la taille du personnage. C'est elle qui porte les mots.
const TAILLE_DES_CONSONNES: f32 = 0.35;
/// Part du chemin faite à chaque grain quand le timbre change : pas de cassure dans une syllabe.
const FONDU_DU_TIMBRE: f32 = 0.35;
/// Un double d'au moins autant de demi-tons se cale sur les périodes de la voix ; plus proche, c'est
/// son décalage qui fait le dédoublement.
const DOUBLE_FRANC: f32 = 2.0;
/// Au-delà, chacun parle de son côté : c'est une foule.
const FLOU_MAX: f32 = 0.1;
/// Écart que le calage peut corriger, en part de l'écart entre deux grains.
const JEU: f32 = 0.22;
/// Changements de direction par seconde de la justesse et du retard d'une voix ajoutée.
const HESITATIONS: f32 = 1.3;
/// Le retard d'une voix ajoutée flotte d'autant : fixe, il creuse toujours les mêmes fréquences et
/// sonne métallique. En part du retard, et au plus en millisecondes.
const FLOTTEMENT: (f32, f32) = (0.25, 5.0);

/// Tout ce que les voix lisent sans y toucher.
pub(super) struct Contexte<'a> {
    pub source: Source<'a>,
    pub gorge: &'a Gorge,
    /// Hauteur habituelle de la personne, en hertz.
    pub habitude: f32,
    /// Demi-tons ajoutés en tout à la voix de la personne.
    pub montee: DemiTons,
    /// Facteur du tremblement en ce moment.
    pub vibrato: f32,
    /// Secondes depuis le dernier passage.
    pub duree: f32,
    /// Prochain échantillon à sortir, et le premier qui peut encore attendre le passage suivant.
    pub sortie: (f64, f64),
    /// Plus longue période en vue, en échantillons.
    pub periode_en_vue: f32,
}

impl Contexte<'_> {
    /// Taille du personnage, une fois adaptée à la personne.
    pub fn taille(&self, couche: &Couche) -> DemiTons {
        let adaptation = self.montee.0 - self.gorge.hauteur.0;
        DemiTons(self.gorge.taille.0 + couche.taille.0 + adaptation * TAILLE_PAR_DEMI_TON)
    }
}

/// Endroits où la voix principale a posé ses dernières périodes. Une ombre qui tombe à côté bat avec
/// la voix comme deux moteurs mal accordés ; calée dessus, elle n'en fait plus qu'une.
#[derive(Default)]
pub(super) struct Reperes {
    places: [f64; 32],
    suivante: usize,
    /// Où tombera la prochaine période.
    a_venir: f64,
}

impl Reperes {
    fn noter(&mut self, place: f64) {
        self.places[self.suivante] = place;
        self.suivante = (self.suivante + 1) % self.places.len();
    }

    /// Période de la voix principale la plus proche, si elle est à moins de `jeu`.
    fn caler(&self, place: f64, jeu: f64) -> f64 {
        let ecart = |p: f64| (p - place).abs();
        let proche = self.places.into_iter().fold(self.a_venir, |mieux, p| {
            if ecart(p) < ecart(mieux) { p } else { mieux }
        });
        if ecart(proche) < jeu { proche } else { place }
    }
}

/// Une voix qui avance sur la sortie, période après période.
#[derive(Clone, Copy)]
pub(super) struct Tete {
    prochain: f64,
    /// Descente du dernier grain posé.
    descente: f32,
    /// Écart entre les deux derniers grains.
    pas: f32,
    /// Voix rauque : périodes faibles encore à venir avant la prochaine forte.
    faibles: u8,
    /// Vitesse de lecture en cours : au-dessus de 1, un corps plus petit.
    etirement: f32,
    principale: bool,
    /// Glissement du dernier repère lu.
    glissement: f64,
    note_chantee: Hertz,
    justesse: Derive,
    flottement: Derive,
}

impl Tete {
    pub fn new(rang: usize) -> Self {
        let graine = 0x51F1_5EED ^ (rang as u32 * 0x0100_0193);
        Self {
            prochain: 0.0,
            descente: 0.0,
            pas: 0.0,
            faibles: 0,
            etirement: 1.0,
            principale: rang == 0,
            glissement: 0.0,
            note_chantee: Hertz(0.0),
            justesse: Derive::new(graine),
            flottement: Derive::new(graine.rotate_left(13)),
        }
    }

    /// Un grain se pose le plus tard possible, juste avant d'être entendu : la mesure de la hauteur
    /// a alors vu la suite de la voix. Rend le dernier centre qui ne peut plus attendre.
    pub fn echeance(&self, contexte: &Contexte, couche: &Couche) -> f64 {
        let en_vue = contexte.periode_en_vue / contexte.taille(couche).ratio();
        // La montée du grain suivant est la descente de celui-ci : il faut la voir venir.
        let montee = self.descente.max(en_vue).max(PERIODE_SOURDE);
        // Un grain calé sur un repère, ou rauque, peut avancer un peu.
        contexte.sortie.1 + (montee + JEU * self.pas).min(DEMI_GRAIN_MAX) as f64
    }

    /// Pose tous les grains qui ne peuvent plus attendre.
    pub fn avancer(
        &mut self,
        contexte: &Contexte,
        marques: &Marques,
        couche: &Couche,
        reperes: &mut Reperes,
        hasard: &mut Hasard,
        sortie: &mut Anneau,
    ) {
        let fin = self.echeance(contexte, couche);
        let taille = contexte.taille(couche).0;
        let calee =
            !self.principale && couche.hauteur.0.abs() >= DOUBLE_FRANC && couche.flou.0 <= FLOU_MAX;
        self.justesse.avancer(HESITATIONS * contexte.duree);
        let retard = self.retard(contexte, couche);
        if self.prochain + TROP_TARD < fin {
            self.prochain = fin;
        }
        while self.prochain <= fin {
            let (marque, voisin) = marques.autour(self.prochain);
            // Le repère a glissé vers le battement : la fenêtre le suit, pas la note.
            self.prochain += (marque.glissement - self.glissement) / f64::from(self.etirement);
            self.glissement = marque.glissement;
            if calee && marque.voisee {
                self.prochain = reperes.caler(self.prochain, (self.pas * JEU) as f64);
            } else if self.principale {
                reperes.noter(self.prochain);
            }
            let taille = if marque.voisee {
                taille
            } else {
                taille * TAILLE_DES_CONSONNES
            };
            self.etirement += FONDU_DU_TIMBRE * (DemiTons(taille).ratio() - self.etirement);
            let mut grain = self.grain(contexte, couche, marque, hasard);
            grain.gain *= couche.volume.0;
            let lecture = Lecture {
                repere: marque.position,
                voisin: voisin.map(|(voisin, part)| {
                    let glissement = voisin.glissement - marque.glissement;
                    (voisin.position - glissement, part)
                }),
                etirement: self.etirement,
                chantant: marque.chantant,
            };
            grain.poser(
                &lecture,
                retard,
                contexte.sortie.0 as i64,
                contexte.source,
                sortie,
            );
            self.descente = grain.descente;
            self.pas = grain.pas;
            self.prochain += grain.pas as f64;
            if self.principale {
                reperes.a_venir = self.prochain;
            }
        }
    }

    /// Retard de la voix, en échantillons.
    fn retard(&mut self, contexte: &Contexte, couche: &Couche) -> i64 {
        let ecart = self.flottement.avancer(HESITATIONS * contexte.duree);
        let (part, maximum) = FLOTTEMENT;
        let flottement = ecart * (couche.retard.0 * part).min(maximum);
        ((couche.retard.0 + flottement) * 0.001 * FE) as i64
    }

    fn grain(
        &mut self,
        contexte: &Contexte,
        couche: &Couche,
        marque: Marque,
        hasard: &mut Hasard,
    ) -> Grain {
        let gorge = contexte.gorge;
        let mut grain = Grain {
            centre: self.prochain,
            montee: marque.periode,
            descente: marque.periode,
            gain: 1.0,
            pas: marque.periode,
        };
        if marque.voisee {
            let frequence = self.frequence(contexte, couche, marque.periode);
            grain.pas = (FE / (frequence * contexte.vibrato)).clamp(40.0, 2400.0);
            let entiere = marque.periode / self.etirement;
            // Serrés pour monter, des grains entiers mordraient chacun sur le battement du voisin :
            // le volume en palpiterait.
            grain.descente = entiere.min(0.5 * (entiere + grain.pas)).min(DEMI_GRAIN_MAX);
            // Des grains plus serrés s'ajoutent davantage : on garde le même volume.
            grain.gain = (grain.pas / grain.descente).sqrt().clamp(0.45, 1.5);
        }
        grain.montee = if self.descente > 0.0 {
            self.descente
        } else {
            grain.descente
        };
        // Voix soufflée : mêmes grains, mais posés au hasard et de signe aléatoire.
        let soufflee = gorge.souffle.0 > 0.0 && hasard.part() < gorge.souffle.0;
        if !marque.voisee {
            return grain;
        }
        if soufflee {
            grain.descente = grain.descente.min(DEMI_GRAIN_SOUFFLE);
            grain.montee = grain.descente;
            grain.pas = ECART_SOUFFLE * (0.4 + 1.2 * hasard.part());
            grain.gain = if hasard.part() < 0.5 { -0.55 } else { 0.55 };
        } else if gorge.rauque.0 > 0.0 {
            self.racler(&mut grain, gorge.rauque.0, hasard);
        }
        grain
    }

    /// Voix rauque : des périodes fortes suivies d'aucune, une, deux ou trois faibles, au hasard, et
    /// des repères qui tremblent. Une faible sur deux, toujours, sonnerait comme un rasoir.
    fn racler(&mut self, grain: &mut Grain, force: f32, hasard: &mut Hasard) {
        if self.faibles == 0 {
            self.faibles = (hasard.part() * 3.4) as u8;
        } else {
            self.faibles -= 1;
            grain.gain *= 1.0 - force * (0.35 + 0.55 * hasard.part());
        }
        grain.centre += ((hasard.part() - 0.5) * 0.14 * force * grain.pas) as f64;
        grain.gain *= 1.0 + 0.25 * force;
    }

    /// Fréquence voulue pour cette période de la voix, sans le tremblement.
    fn frequence(&mut self, contexte: &Contexte, couche: &Couche, periode: f32) -> f32 {
        let gorge = contexte.gorge;
        let naturelle = FE / periode;
        let elan = (naturelle / contexte.habitude)
            .powf(gorge.expression.0 - 1.0)
            .clamp(0.4, 2.5);
        let mut frequence = naturelle * elan * contexte.montee.ratio();
        if gorge.monotone.0 > 0.0 {
            frequence *= (gorge.note.0 / frequence).powf(gorge.monotone.0);
        }
        if gorge.chant.0 > 0.0 {
            let juste = accrocher(Hertz(frequence), gorge.gamme, gorge.ton).0;
            let note = &mut self.note_chantee.0;
            *note = if (*note - juste).abs() > juste * 0.4 {
                juste
            } else {
                *note + 0.35 * (juste - *note)
            };
            frequence *= (*note / frequence).powf(gorge.chant.0);
        }
        let hesitation = couche.flou.0 * self.justesse.valeur();
        frequence * DemiTons(couche.hauteur.0 + hesitation).ratio()
    }
}
