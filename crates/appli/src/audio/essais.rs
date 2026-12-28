//! Des cartes son simulées, avec chacune son horloge.
use super::*;
use crate::{
    coeur::liaison,
    essais::{appels_pendant, niveau},
};
use runavox_moteur::unites::Decibels;
use std::sync::atomic::Ordering::Relaxed;

const NOTE: f64 = 440.0;

/// Un micro et une sortie qui avancent chacun par paquets de 10 ms de leur propre horloge.
struct Cartes {
    montage: Montage,
    _commande: crate::coeur::Commande,
    micro: Hertz,
    sortie: Hertz,
    phase: f64,
}

impl Cartes {
    fn new(micro: Hertz, sortie: Hertz) -> Self {
        let (commande, reception) = liaison();
        let partage = Partage::new();
        partage.anti_bruit.store(false, Relaxed);
        partage.regler_porte(Decibels(-80.0));
        let frequences = Frequences {
            micro,
            jeu: sortie,
            ..Default::default()
        };
        Self {
            montage: monter(reception, partage, &Recette::default(), frequences),
            _commande: commande,
            micro,
            sortie,
            phase: 0.0,
        }
    }

    fn parler(&mut self) {
        let pas = NOTE / f64::from(self.micro.0);
        let trames = self.micro.0 as usize / 100;
        let phase = &mut self.phase;
        self.montage.entree.recevoir((0..trames).map(|_| {
            *phase = (*phase + pas).fract();
            (*phase * std::f64::consts::TAU).sin() as f32 * 0.3
        }));
    }

    fn ecouter(&mut self) -> Vec<f32> {
        self.ecouter_paquet(self.sortie.0 as usize / 100)
    }

    fn ecouter_paquet(&mut self, trames: usize) -> Vec<f32> {
        let mut entendu = vec![0.0; trames];
        self.montage
            .jeu
            .remplir(entendu.len(), |rang, x| entendu[rang] = x);
        entendu
    }
}

/// Deux minutes avec des horloges qui s'écartent : pas un trou, pas de retard qui s'accumule, et
/// la note reste juste.
#[test]
fn des_horloges_decalees_ne_font_ni_trou_ni_retard() {
    // `derive` : durée réelle de 10 ms de la carte de sortie, par rapport au micro.
    for (micro, sortie, derive) in [
        (48_000.0, 48_000.0, 1.0),
        (44_100.0, 48_000.0, 1.0003),
        (16_000.0, 44_100.0, 0.9997),
        (48_000.0, 96_000.0, 1.0005),
        (96_000.0, 48_000.0, 0.9995),
        (48_000.0, 48_000.0, 0.9999),
        (48_000.0, 48_000.0, 1.0001),
    ] {
        let cas = format!("{micro} Hz vers {sortie} Hz, dérive {derive}");
        let mut cartes = Cartes::new(Hertz(micro), Hertz(sortie));
        let (mut temps_micro, mut temps_sortie) = (0.0, 0.0);
        let (mut demarree, mut reserve_max) = (false, 0);
        let mut seconde = vec![];
        while temps_micro < 120.0 {
            if temps_micro <= temps_sortie {
                cartes.parler();
                temps_micro += 0.01;
                continue;
            }
            reserve_max = reserve_max.max(cartes.montage.jeu.en_reserve());
            let entendu = cartes.ecouter();
            let prete = cartes.montage.jeu.prete();
            assert!(prete || !demarree, "{cas} : trou à {temps_sortie:.2} s");
            demarree |= prete;
            if (100.0..101.0).contains(&temps_sortie) {
                seconde.extend(entendu);
            }
            temps_sortie += 0.01 * derive;
        }
        assert!(demarree, "{cas} : rien n'est sorti");
        let retard = Hertz(FREQUENCE).periode() * reserve_max as f32 / FREQUENCE * 1000.0;
        assert!(retard < 60.0, "{cas} : {retard:.0} ms de retard");
        let montees = seconde
            .windows(2)
            .filter(|voisins| voisins[0] <= 0.0 && voisins[1] > 0.0)
            .count();
        let entendue = montees as f32 * sortie / seconde.len() as f32;
        assert!(
            (entendue - 440.0).abs() < 4.0,
            "{cas} : note à {entendue} Hz"
        );
        assert!((niveau(&seconde) - 0.212).abs() < 0.01, "{cas} : niveau");
    }
}

/// Un casque Bluetooth peut demander 40 ms d'un coup : après un premier trou, la réserve
/// s'adapte.
#[test]
fn une_carte_qui_lit_par_gros_paquets_finit_par_etre_servie() {
    let mut cartes = Cartes::new(Hertz(48_000.0), Hertz(48_000.0));
    let mut trous = 0;
    for _ in 0..500 {
        (0..4).for_each(|_| cartes.parler());
        cartes.ecouter_paquet(1920);
        trous = if cartes.montage.jeu.prete() {
            0
        } else {
            trous + 1
        };
    }
    assert_eq!(trous, 0);
    assert!(cartes.ecouter_paquet(1920).iter().any(|x| x.abs() > 0.1));
}

#[test]
fn apres_un_gel_du_pc_on_revient_au_present() {
    let mut cartes = Cartes::new(Hertz(48_000.0), Hertz(48_000.0));
    // La sortie s'est figée pendant que le micro continuait.
    for _ in 0..50 {
        cartes.parler();
    }
    cartes.ecouter();
    let jeu = &cartes.montage.jeu;
    assert!(jeu.en_reserve() as f64 <= jeu.reserve_visee());
}

#[test]
fn recevoir_et_remplir_ne_touchent_pas_a_la_memoire() {
    for micro in [16_000.0, 44_100.0, 48_000.0, 192_000.0] {
        let mut cartes = Cartes::new(Hertz(micro), Hertz(44_100.0));
        let appels = appels_pendant(|| {
            for _ in 0..20 {
                cartes.parler();
                cartes.montage.jeu.remplir(441, |_, _| {});
                cartes.montage.casque.remplir(480, |_, _| {});
            }
        });
        assert_eq!(appels, 0, "micro à {micro} Hz");
    }
}
