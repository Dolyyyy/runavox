//! Hauteur habituelle de la personne qui parle, apprise en parlant et gardée d'une voix à l'autre :
//! l'expression et l'adaptation se règlent autour d'elle.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Les personnages sont réglés pour cette hauteur-là, en hertz.
pub(super) const REFERENCE: f32 = 118.0;
/// Nombre de mesures au-delà duquel on connaît bien la personne.
const BIEN_CONNUE: u32 = 1250;

static HABITUDE: AtomicU32 = AtomicU32::new(0);
static MESURES: AtomicU32 = AtomicU32::new(1);

/// Hauteur habituelle, en hertz ; la référence des personnages tant qu'on ne la connaît pas.
#[must_use]
pub fn habitude() -> f32 {
    let hauteur = f32::from_bits(HABITUDE.load(Relaxed));
    if (60.0..=500.0).contains(&hauteur) {
        hauteur
    } else {
        REFERENCE
    }
}

/// Reprend une hauteur apprise auparavant.
pub fn fixer_habitude(hauteur: f32) {
    HABITUDE.store(hauteur.to_bits(), Relaxed);
    MESURES.store(BIEN_CONNUE, Relaxed);
}

/// Tient compte d'une mesure : vite au début, puis très lentement.
pub(super) fn apprendre(mesure: f32) {
    let poids = (1.0 / MESURES.fetch_add(1, Relaxed) as f32).clamp(0.0008, 0.05);
    let actuelle = habitude();
    let nouvelle = actuelle * (mesure / actuelle).powf(poids);
    HABITUDE.store(nouvelle.to_bits(), Relaxed);
}
