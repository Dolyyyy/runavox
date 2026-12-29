//! Enregistrer son propre bruitage au micro.
use super::{dictaphone::Dictaphone, liaison::Reception, partage::Partage};
use runavox_moteur::unites::Secondes;
use std::sync::atomic::Ordering::Relaxed;

/// Au-delà, l'enregistrement s'arrête tout seul.
pub const DUREE_MAX: Secondes = Secondes(60.0);

/// Ce qu'on enregistre.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Source {
    /// Le micro tel quel : l'anti-bruit effacerait une porte ou un claquement de doigts.
    #[default]
    Micro,
    /// La voix passée dans la voix choisie.
    VoixTransformee,
}

#[derive(Default)]
pub struct Prise {
    source: Source,
    dictaphone: Dictaphone,
}

impl Prise {
    pub fn commencer(&mut self, source: Source, reserve: Vec<f32>, reception: &mut Reception) {
        self.source = source;
        self.dictaphone.commencer(reserve, reception);
    }

    pub fn finir(&mut self) {
        self.dictaphone.finir();
    }

    pub fn traiter(
        &mut self,
        micro: &[f32],
        transformee: &[f32],
        partage: &Partage,
        reception: &mut Reception,
    ) {
        let son = match self.source {
            Source::Micro => micro,
            Source::VoixTransformee => transformee,
        };
        self.dictaphone
            .ecouter(son, DUREE_MAX.echantillons() as usize);
        self.dictaphone.publier(&partage.prise_faite, reception);
        // Zéro veut dire « rien ne s'enregistre » : une prise qui commence compte déjà pour un.
        let position = self.dictaphone.position().map_or(0, |duree| duree.max(1));
        partage.prise_position.store(position as u32, Relaxed);
    }
}
