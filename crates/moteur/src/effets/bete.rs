//! Une bête qui parle : la voix ouvre et ferme dix-huit bandes d'un vrai cri d'animal.
use super::{Effet, boucle::Boucle, filtre::Biquad, suiveur::Suiveur};
use crate::{
    genres::{Animal, reglages},
    sons,
};

const BANDES: usize = 18;
/// Bandes réparties entre ces deux fréquences, en hertz.
const GRAVE: f32 = 110.0;
const AIGU: f32 = 7600.0;
const FINESSE: f32 = 3.4;
/// Au-dessus, ce sont les consonnes.
const CONSONNES: f32 = 5200.0;
/// En dessous, c'est le grondement qui secoue la gorge.
const GRONDEMENT: f32 = 320.0;

impl Animal {
    /// Nom de l'enregistrement embarqué.
    pub(super) const fn enregistrement(self) -> &'static str {
        match self {
            Self::Troll => "b-troll",
            Self::Fauve => "b-fauve",
            Self::Loup => "b-loup",
            Self::Dragon => "b-dragon",
            Self::Bete => "b-bete",
            Self::Spectre => "b-spectre",
            Self::Insecte => "b-insecte",
            Self::Vase => "b-vase",
            Self::Souffle => "b-souffle",
            Self::Gnome => "b-gnome",
            Self::Monstre => "b-monstre",
        }
    }
}

/// Une bande du spectre, suivie dans la voix et dans le cri.
struct Bande {
    voix: [Biquad; 2],
    cri: [Biquad; 2],
    volume_voix: Suiveur,
    volume_cri: Suiveur,
}

impl Bande {
    fn new(rang: usize) -> Self {
        let place = rang as f32 / (BANDES - 1) as f32;
        let mut filtre = Biquad::default();
        filtre.passe_bande(GRAVE * (AIGU / GRAVE).powf(place), FINESSE);
        Self {
            voix: [filtre; 2],
            cri: [filtre; 2],
            volume_voix: Suiveur::new(0.02, 0.0022),
            volume_cri: Suiveur::moyenne(0.0009).depuis(0.01),
        }
    }

    /// Le cri, ramené au volume de la voix dans cette bande.
    fn articuler(&mut self, voix: f32, cri: f32) -> f32 {
        let [a, b] = &mut self.voix;
        let volume = self.volume_voix.suivre(b.tic(a.tic(voix)));
        let [a, b] = &mut self.cri;
        let cri = b.tic(a.tic(cri));
        cri * volume / (self.volume_cri.suivre(cri) + 0.004)
    }
}

pub(super) struct Bete {
    reglages: reglages::Bete,
    cri: Boucle,
    bandes: [Bande; BANDES],
    volume_voix: Suiveur,
    volume_cri: Suiveur,
    volume_grondement: Suiveur,
    consonnes: Biquad,
    grondement: Biquad,
}

impl Effet for Bete {
    type Reglages = reglages::Bete;

    fn new(reglages: &reglages::Bete) -> Self {
        let mut consonnes = Biquad::default();
        consonnes.passe_haut(CONSONNES);
        let mut grondement = Biquad::default();
        grondement.passe_bas(GRONDEMENT);
        Self {
            reglages: *reglages,
            cri: Boucle::new(sons::matiere(reglages.bete.enregistrement())),
            bandes: std::array::from_fn(Bande::new),
            volume_voix: Suiveur::new(0.02, 0.0018),
            volume_cri: Suiveur::moyenne(0.0009),
            volume_grondement: Suiveur::moyenne(0.0002).depuis(0.05),
            consonnes,
            grondement,
        }
    }

    fn regler(&mut self, reglages: &reglages::Bete) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        if self.cri.est_vide() {
            return;
        }
        let vitesse = 2f64.powf(self.reglages.hauteur.0 as f64 / 12.0);
        for x in bloc {
            let cri = self.cri.tic(vitesse);
            *x = self.meler(*x, cri);
        }
    }
}

impl Bete {
    fn meler(&mut self, voix: f32, cri: f32) -> f32 {
        let presence = self.reglages.presence.0;
        let articulation = self.reglages.articulation.0;
        let part_voix = self.reglages.voix.0;
        let articulee: f32 = self
            .bandes
            .iter_mut()
            .map(|bande| bande.articuler(voix, cri))
            .sum();
        let secousse = self.secouer(cri, presence);
        // Une bête qui n'articule pas suit au moins le volume de la voix.
        let brute = cri * self.volume_voix.suivre(voix) / (self.volume_cri.suivre(cri) + 0.02);
        // Les consonnes viennent toujours de la vraie voix, sinon on ne comprend plus rien.
        let consonnes = self.consonnes.tic(voix) * articulation * (1.0 - part_voix) * 0.8;
        voix * part_voix * secousse
            + consonnes
            + presence * (articulee * articulation * 1.3 + brute * (1.0 - articulation) * 1.1)
    }

    /// Le grondement de la bête secoue la voix elle-même : les deux ne font plus qu'une gorge.
    fn secouer(&mut self, cri: f32, presence: f32) -> f32 {
        let grondement = self.grondement.tic(cri);
        let volume = self.volume_grondement.suivre(grondement);
        let secousse = (grondement / (volume * 1.6 + 0.004)).clamp(-1.6, 1.6);
        1.0 + (presence * 1.1 * secousse).max(-0.95)
    }
}
