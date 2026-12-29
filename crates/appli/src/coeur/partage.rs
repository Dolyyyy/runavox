//! Interrupteurs et compteurs partagés entre l'interface et le fil audio, sans jamais bloquer
//! le son.
use super::bruitages::{EnCours, LECTURES_MAX};
use runavox_moteur::unites::{Decibels, FREQUENCE, Part};
use std::sync::{
    Arc, Mutex, MutexGuard, PoisonError,
    atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
};

/// Ce que les jauges perdent en une seconde de silence : assez vite pour suivre les mots, assez
/// lentement pour que l'œil suive.
const RETOMBEE: Decibels = Decibels(-40.0);

/// Nombre à virgule lu et écrit sans verrou.
struct Reel(AtomicU32);

impl Reel {
    fn new(valeur: f32) -> Self {
        Self(AtomicU32::new(valeur.to_bits()))
    }
    fn lire(&self) -> f32 {
        f32::from_bits(self.0.load(Relaxed))
    }
    fn ecrire(&self, valeur: f32) {
        self.0.store(valeur.to_bits(), Relaxed);
    }
}

/// Volumes choisis par la personne.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volumes {
    pub micro: Part,
    pub casque: Part,
    pub bruitages: Part,
}

pub struct Partage {
    pub actif: AtomicBool,
    pub ecoute: AtomicBool,
    pub muet: AtomicBool,
    pub anti_bruit: AtomicBool,
    /// Remonter tout seul un micro trop faible.
    pub volume_auto: AtomicBool,
    /// Envoyer aussi les bruitages dans le micro virtuel.
    pub sons_micro: AtomicBool,
    volume_micro: Reel,
    volume_casque: Reel,
    volume_bruitages: Reel,
    seuil_porte: Reel,
    niveau_entree: Reel,
    niveau_sortie: Reel,
    /// Où en est la phrase témoin (`phrase::Etape`), et à combien d'échantillons.
    pub phrase_etape: AtomicU32,
    pub phrase_position: AtomicU32,
    /// Part du temps réel prise par le calcul, en millièmes.
    pub charge: AtomicU32,
    /// Échantillons reçus du micro depuis le démarrage.
    pub recus: AtomicU32,
    /// Bruitages en cours.
    pub jouent: Mutex<Vec<EnCours>>,
    /// Échantillons déjà enregistrés d'un nouveau bruitage. Zéro quand rien ne s'enregistre.
    pub prise_position: AtomicU32,
    /// Bruitage qui vient d'être enregistré, à ranger par l'état de l'appli.
    pub prise_faite: Mutex<Option<Vec<f32>>>,
    /// Phrase qui vient d'être enregistrée, à ranger par l'état de l'appli.
    pub phrase_dite: Mutex<Option<Vec<f32>>>,
}

impl Partage {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            actif: true.into(),
            ecoute: false.into(),
            muet: false.into(),
            anti_bruit: true.into(),
            volume_auto: true.into(),
            sons_micro: true.into(),
            volume_micro: Reel::new(1.0),
            volume_casque: Reel::new(0.8),
            volume_bruitages: Reel::new(0.7),
            seuil_porte: Reel::new(-50.0),
            niveau_entree: Reel::new(0.0),
            niveau_sortie: Reel::new(0.0),
            phrase_etape: 0.into(),
            phrase_position: 0.into(),
            charge: 0.into(),
            recus: 0.into(),
            jouent: Mutex::new(Vec::with_capacity(LECTURES_MAX)),
            prise_position: 0.into(),
            prise_faite: Mutex::default(),
            phrase_dite: Mutex::default(),
        })
    }

    pub fn volumes(&self) -> Volumes {
        Volumes {
            micro: Part(self.volume_micro.lire()),
            casque: Part(self.volume_casque.lire()),
            bruitages: Part(self.volume_bruitages.lire()),
        }
    }
    pub fn regler_volumes(&self, volumes: Volumes) {
        self.volume_micro.ecrire(volumes.micro.0);
        self.volume_casque.ecrire(volumes.casque.0);
        self.volume_bruitages.ecrire(volumes.bruitages.0);
    }

    pub fn seuil_porte(&self) -> Decibels {
        Decibels(self.seuil_porte.lire())
    }
    pub fn regler_porte(&self, seuil: Decibels) {
        self.seuil_porte.ecrire(seuil.0);
    }

    /// Niveau du micro, pour les jauges. Il redescend doucement, à la même vitesse quel que soit
    /// le nombre d'images par seconde à l'écran.
    pub fn niv_e(&self) -> f32 {
        self.niveau_entree.lire()
    }
    /// Niveau de ce qui part au jeu.
    pub fn niv_s(&self) -> f32 {
        self.niveau_sortie.lire()
    }
    /// Le plus fort de ce qui vient de passer, et combien d'échantillons cela a duré.
    pub(super) fn noter_niveaux(&self, entree: f32, sortie: f32, duree: usize) {
        let retombee = Decibels(RETOMBEE.0 * duree as f32 / FREQUENCE).gain();
        self.niveau_entree
            .ecrire(entree.max(self.niv_e() * retombee));
        self.niveau_sortie
            .ecrire(sortie.max(self.niv_s() * retombee));
    }

    /// Oublie ce que faisait l'ancien fil audio : après un débranchement, l'écran ne doit pas
    /// montrer un enregistrement ou un bruitage qui n'existe plus.
    pub fn remettre_a_zero(&self) {
        self.niveau_entree.ecrire(0.0);
        self.niveau_sortie.ecrire(0.0);
        self.phrase_etape.store(0, Relaxed);
        self.phrase_position.store(0, Relaxed);
        self.prise_position.store(0, Relaxed);
        self.charge.store(0, Relaxed);
        verrou(&self.jouent).clear();
    }
}

/// Un fil qui a planté ne doit pas empêcher les autres de continuer.
pub fn verrou<T>(donnee: &Mutex<T>) -> MutexGuard<'_, T> {
    donnee.lock().unwrap_or_else(PoisonError::into_inner)
}
