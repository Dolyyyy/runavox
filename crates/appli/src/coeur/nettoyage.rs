//! Du micro à la voix nue : volume, anti-bruit, puis porte qui ferme quand on ne parle pas.
use super::{Glissant, TAILLE_BLOC, partage::Partage};
use crate::effets::Porte;
use nnnoiseless::DenoiseState;
use runavox_moteur::unites::Decibels;
use std::{collections::VecDeque, sync::atomic::Ordering::Relaxed};

const TRAME: usize = DenoiseState::FRAME_SIZE;
/// L'anti-bruit attend des amplitudes d'entiers sur 16 bits.
const ECHELLE: f32 = 32768.0;
/// Tout en bas du réglage, la porte reste ouverte.
const PORTE_LIBRE: Decibels = Decibels(-79.0);
const TOUJOURS_OUVERTE: Decibels = Decibels(-200.0);

/// Anti-bruit par trames de 10 ms. Il rend la voix 10 ms plus tard, d'où le fondu quand on
/// l'allume ou l'éteint.
struct AntiBruit {
    etat: Box<DenoiseState<'static>>,
    trame: Vec<f32>,
    pret: VecDeque<f32>,
    dosage: Glissant,
}

impl AntiBruit {
    fn new() -> Self {
        let mut etat = DenoiseState::new();
        // Son premier passage prépare ses tables : autant que ce ne soit pas dans le fil audio.
        etat.process_frame(&mut [0.0; TRAME], &[0.0; TRAME]);
        Self {
            etat,
            trame: Vec::with_capacity(TRAME),
            pret: VecDeque::with_capacity(TRAME * 2),
            dosage: Glissant::new(0.0),
        }
    }

    fn tic(&mut self, brut: f32, allume: bool) -> f32 {
        if !allume && self.dosage.valeur() < 0.001 {
            self.dosage = Glissant::new(0.0);
            self.trame.clear();
            self.pret.clear();
            return brut;
        }
        self.trame.push(brut * ECHELLE);
        if self.trame.len() == TRAME {
            let mut propre = [0.0; TRAME];
            self.etat.process_frame(&mut propre, &self.trame);
            self.trame.clear();
            self.pret.extend(propre.iter().map(|x| x / ECHELLE));
        }
        // Rien n'est encore sorti : on garde la voix brute en attendant.
        let Some(propre) = self.pret.pop_front() else {
            return brut;
        };
        let dosage = self.dosage.vers(if allume { 1.0 } else { 0.0 });
        brut + (propre - brut) * dosage
    }
}

pub struct Nettoyage {
    volume: Glissant,
    anti_bruit: AntiBruit,
    porte: Porte,
}

impl Nettoyage {
    pub fn new(partage: &Partage) -> Self {
        Self {
            volume: Glissant::new(partage.volumes().micro.0),
            anti_bruit: AntiBruit::new(),
            porte: Porte::new(),
        }
    }

    /// Écrit la voix nue dans `nue` et rend le niveau le plus fort du micro.
    pub fn traiter(&mut self, micro: &[f32], nue: &mut [f32], partage: &Partage) -> f32 {
        debug_assert!(micro.len() == nue.len() && nue.len() <= TAILLE_BLOC);
        let volume = partage.volumes().micro.0;
        let allume = partage.anti_bruit.load(Relaxed);
        let seuil = match partage.seuil_porte() {
            seuil if seuil <= PORTE_LIBRE => TOUJOURS_OUVERTE,
            seuil => seuil,
        };
        let mut niveau = 0f32;
        for (recu, sortie) in micro.iter().zip(nue) {
            let brut = super::fini(*recu) * self.volume.vers(volume);
            niveau = niveau.max(brut.abs());
            let propre = self.anti_bruit.tic(brut, allume);
            *sortie = self.porte.tic(propre, seuil.0);
        }
        niveau
    }
}
