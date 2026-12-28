//! Réseau d'échos partagé par les effets de lieu : seize échos qui se renvoient les uns aux autres,
//! après des filtres qui étalent les attaques en nuage.
use super::{filtre::Biquad, hasard::Derive, rampe::Rampe, retard::LigneRetard};
use crate::unites::{FREQUENCE, Hertz, Part};

const ECHOS: usize = 16;
/// Durées des échos, en secondes. Sans rapport simple entre elles, sinon la salle sonne creux. Moins
/// nombreux, on entendrait leurs notes : une petite salle sonnerait comme un tuyau.
const DUREES: [f32; ECHOS] = [
    0.0211, 0.0239, 0.0263, 0.0293, 0.0331, 0.0367, 0.0401, 0.0439, 0.0479, 0.0523, 0.0569, 0.0617,
    0.0661, 0.0709, 0.0757, 0.0811,
];
/// Échos ajoutés les uns aux autres : le total garde le volume de huit.
const VOLUME: f32 = 0.707;
/// Agrandissement maximal des échos, avec de la marge pour leur balancement.
const ETIREMENT_MAX: f32 = 1.4;
/// Filtres passe-tout qui étalent les attaques, en échantillons.
const DIFFUSEURS: [usize; 4] = [142, 107, 379, 277];
const DIFFUSION: f32 = 0.62;
/// Chaque écho bouge à son rythme, sinon la queue sonne métallique : amplitude en échantillons et
/// changements de direction par seconde.
const BALANCEMENT: f32 = 9.0;
const HESITATIONS: f32 = 1.1;
/// Nombre d'échantillons à donner, au plus, entre deux [`Reverberation::preparer`].
pub(super) const PAS: usize = 32;

/// Comment le lieu renvoie le son. Vrai pour [`PAS`] échantillons.
pub(super) struct Lieu {
    retards: [f32; ECHOS],
    pertes: [f32; ECHOS],
    entree: f32,
    amorti: f32,
}

impl Lieu {
    pub fn new(taille: Part, clarte: Part) -> Self {
        let etirement = 0.22 + 1.1 * taille.0;
        let duree = duree(taille);
        let pertes = DUREES.map(|d| 10f32.powf(-3.0 * d * etirement / duree));
        Self {
            retards: DUREES.map(|d| d * etirement * FREQUENCE),
            pertes,
            // Une grande salle dure plus longtemps, elle ne doit pas être plus forte pour autant.
            entree: (1.0 - pertes[ECHOS / 2] * pertes[ECHOS / 2]).sqrt() * VOLUME,
            amorti: 0.62 - 0.52 * clarte.0,
        }
    }
}

/// Rapproche un réglage de lieu de sa cible, sur `longueur` échantillons. Changer de taille déplace
/// les échos : trop vite, on les entendrait changer de note.
pub(super) fn approcher(valeur: &mut f32, cible: f32, longueur: usize) {
    *valeur += (cible - *valeur) * longueur as f32 * 2e-4;
}

/// Temps pour perdre 60 dB, en secondes : de 0,16 (placard) à 5 (cathédrale).
pub(super) fn duree(taille: Part) -> f32 {
    0.16 * 32f32.powf(taille.0)
}

pub(super) struct Reverberation {
    diffuseurs: [LigneRetard; DIFFUSEURS.len()],
    echos: [LigneRetard; ECHOS],
    /// Ce que chaque écho garde une fois privé d'aigus.
    etouffes: [f32; ECHOS],
    balancements: [Derive; ECHOS],
    /// Longueur de chaque écho, qui bouge sans arrêt.
    retards: [Rampe; ECHOS],
    coupe_graves: Biquad,
    coupe_aigus: Biquad,
}

impl Reverberation {
    pub fn new(lieu: &Lieu) -> Self {
        Self {
            diffuseurs: DIFFUSEURS.map(LigneRetard::new),
            echos: DUREES.map(|d| LigneRetard::new((d * ETIREMENT_MAX * FREQUENCE) as usize + 64)),
            etouffes: [0.0; ECHOS],
            balancements: std::array::from_fn(|i| Derive::new(0x02F6_E2B1 + 7919 * i as u32)),
            retards: lieu.retards.map(Rampe::new),
            coupe_graves: Biquad::default(),
            coupe_aigus: Biquad::default(),
        }
    }

    /// Ce que le lieu ne renvoie pas : les graves, qui rendraient la voix boueuse, et les aigus,
    /// que mangent les tentures.
    pub fn regler(&mut self, graves: Hertz, clarte: Part) {
        self.coupe_graves.passe_haut(graves);
        self.coupe_aigus.passe_bas(2600.0 + 9000.0 * clarte.0);
    }

    /// Fait bouger les échos, pour les `longueur` échantillons qui viennent.
    pub fn preparer(&mut self, lieu: &Lieu, longueur: usize) {
        let pas = HESITATIONS * longueur as f32 / FREQUENCE;
        for (i, derive) in self.balancements.iter_mut().enumerate() {
            let ecart = (1.0 + derive.avancer(pas)) * BALANCEMENT;
            self.retards[i].viser(lieu.retards[i] + ecart, longueur);
        }
    }

    pub fn tic(&mut self, x: f32, lieu: &Lieu) -> f32 {
        let filtree = self.coupe_aigus.tic(self.coupe_graves.tic(x));
        let entree = self.diffuser(filtree) * lieu.entree;
        self.echo(entree, lieu)
    }

    /// Étale une attaque en nuage, sans changer son timbre.
    fn diffuser(&mut self, mut x: f32) -> f32 {
        for (ligne, retard) in self.diffuseurs.iter_mut().zip(DIFFUSEURS) {
            let ancien = ligne.lire(retard as f32);
            let nouveau = x - ancien * DIFFUSION;
            ligne.ecrire(nouveau);
            x = ancien + nouveau * DIFFUSION;
        }
        x
    }

    /// Un tour du réseau : chaque écho renvoie un peu de lui-même à tous les autres.
    fn echo(&mut self, entree: f32, lieu: &Lieu) -> f32 {
        for i in 0..ECHOS {
            let lu = self.echos[i].lire(self.retards[i].tic()) * lieu.pertes[i];
            self.etouffes[i] = lu + (self.etouffes[i] - lu) * lieu.amorti;
        }
        let somme: f32 = self.etouffes.iter().sum();
        let mut sortie = 0.0;
        for (i, (echo, etouffe)) in self.echos.iter_mut().zip(self.etouffes).enumerate() {
            let signe_entree = if i & 1 == 0 { 1.0 } else { -1.0 };
            let signe_sortie = if i & 2 == 0 { 1.0 } else { -1.0 };
            echo.ecrire(entree * signe_entree + etouffe - somme * (2.0 / ECHOS as f32));
            sortie += etouffe * signe_sortie;
        }
        sortie
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effets::tests::{echantillons, volume};

    /// Queue laissée par un claquement de bruit de 50 ms.
    fn queue(taille: f32, graves: f32) -> Vec<f32> {
        let lieu = Lieu::new(Part(taille), Part(1.0));
        let mut lieu_sonore = Reverberation::new(&lieu);
        lieu_sonore.regler(Hertz(graves), Part(1.0));
        let mut hasard = crate::effets::hasard::Hasard::new(9);
        (0..echantillons(4.0))
            .map(|i| {
                if i % PAS == 0 {
                    lieu_sonore.preparer(&lieu, PAS);
                }
                let x = if i < 2400 { hasard.bruit() } else { 0.0 };
                lieu_sonore.tic(x, &lieu)
            })
            .collect()
    }

    #[test]
    fn la_queue_dure_le_temps_prevu() {
        for taille in [0.4, 0.6, 0.8] {
            let son = queue(taille, 100.0);
            let duree = duree(Part(taille));
            let a = |t: f32| volume(&son[echantillons(t)..echantillons(t + 0.05)]);
            // Perte entre un dixième et la moitié de la durée, ramenée à 60 dB.
            let (debut, fin) = (0.1 + 0.1 * duree, 0.1 + 0.5 * duree);
            let mesuree = 60.0 * (fin - debut) / (a(debut) - a(fin));
            assert!(
                (0.6..1.25).contains(&(mesuree / duree)),
                "{taille} : {mesuree} s au lieu de {duree}"
            );
        }
    }

    #[test]
    fn le_lieu_ne_renvoie_pas_les_graves() {
        let grave = |son: &[f32]| crate::effets::tests::volume_a(&son[4800..24_000], 90.0);
        assert!(grave(&queue(0.7, 260.0)) < grave(&queue(0.7, 20.0)) - 10.0);
    }
}
