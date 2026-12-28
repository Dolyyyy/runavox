//! Les effets posés sur la voix, un fichier par effet, et la chaîne qui les enfile.
//!
//! Un effet reçoit ses réglages déjà typés et transforme le son bloc par bloc, sur le fil audio :
//! il réserve toute sa mémoire dans [`Effet::new`].
mod abime;
mod battement;
mod bete;
mod boucle;
mod bruitage;
mod chaine;
mod choeur;
mod compresseur;
mod diffusion;
mod douceur;
mod echo;
mod effacement;
mod etage;
mod filtre;
mod fond;
pub(crate) mod hasard;
mod inverse;
mod limiteur;
mod metal;
mod miroitement;
mod mise_a_niveau;
mod octave;
pub(crate) mod oscillation;
mod phase;
mod porte;
mod rampe;
mod repos;
mod retard;
mod reverberation;
mod salle;
mod saturation;
mod suiveur;
#[cfg(test)]
pub(crate) mod tests;
mod tonalite;
mod tourbillon;
mod tuyau;
mod volume;

pub use chaine::Chaine;
pub use filtre::Biquad;
pub(crate) use filtre::Cote;
pub use limiteur::Limiteur;
pub use mise_a_niveau::MiseANiveau;
pub use porte::Porte;

/// Un effet qui transforme la voix.
trait Effet {
    /// Ses réglages, décrits dans `genres.rs`.
    type Reglages;

    /// Prépare l'effet, hors du fil audio.
    fn new(reglages: &Self::Reglages) -> Self;

    /// Change les réglages en direct, sans interrompre le son. La chaîne s'occupe de les faire
    /// glisser par petits pas : un effet peut les appliquer tels quels.
    fn regler(&mut self, reglages: &Self::Reglages);

    /// Transforme un morceau de son, sur place.
    fn traiter(&mut self, bloc: &mut [f32]);
}
