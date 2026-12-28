//! Hauteur habituelle de la personne qui parle, apprise en parlant et gardée d'une voix à l'autre :
//! l'expression et l'adaptation se règlent autour d'elle.
use crate::unites::{DemiTons, Part};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Les personnages sont réglés pour cette hauteur-là, en hertz.
const REFERENCE: f32 = 118.0;
/// Quoi qu'il arrive, il reste cette part de la hauteur demandée : une femme qui joue une sirène
/// doit monter un peu elle aussi, pas descendre vers la hauteur prévue pour un homme.
const PART_GARDEE: f32 = 0.35;
/// À partir d'autant de demi-tons, un personnage est franchement aigu ou grave.
const FRANC: f32 = 2.0;
/// Plus bas que cela, l'adaptation descend deux fois moins vite : la gorge finirait en crécelle.
const PLANCHER: f32 = -9.0;
/// Nombre de mesures au-delà duquel on connaît bien la personne.
const BIEN_CONNUE: u32 = 1250;

struct Memoire {
    /// Hauteur apprise, rangée par ses bits ; hors des bornes d'une voix tant qu'on ne sait rien.
    hauteur: AtomicU32,
    mesures: AtomicU32,
}

impl Memoire {
    const fn new() -> Self {
        Self {
            hauteur: AtomicU32::new(0),
            mesures: AtomicU32::new(1),
        }
    }
}

/// Une seule personne parle dans l'appli : toutes les voix partagent ce qu'on sait d'elle.
#[cfg(not(test))]
fn memoire<R>(lire: impl FnOnce(&Memoire) -> R) -> R {
    static MEMOIRE: Memoire = Memoire::new();
    lire(&MEMOIRE)
}

/// Les tests tournent en même temps, avec des personnes différentes : chacun la sienne.
#[cfg(test)]
fn memoire<R>(lire: impl FnOnce(&Memoire) -> R) -> R {
    thread_local!(static MEMOIRE: Memoire = const { Memoire::new() });
    MEMOIRE.with(lire)
}

/// Hauteur habituelle, en hertz ; la référence des personnages tant qu'on ne la connaît pas.
#[must_use]
pub fn habitude() -> f32 {
    let hauteur = f32::from_bits(memoire(|m| m.hauteur.load(Relaxed)));
    if (60.0..=500.0).contains(&hauteur) {
        hauteur
    } else {
        REFERENCE
    }
}

/// Demi-tons à ajouter à la voix de la personne pour que le personnage ne dépende pas d'elle. Un
/// personnage aigu ne fait jamais descendre la voix, un personnage grave jamais monter.
pub(super) fn adapter(hauteur: DemiTons, adaptation: Part, habitude: f32) -> DemiTons {
    let libre = hauteur.0 + 12.0 * (REFERENCE / habitude).log2() * adaptation.0;
    let plancher = hauteur.0.min(PLANCHER);
    let libre = libre.max(plancher + 0.5 * (libre - plancher));
    // Près de zéro, la limite s'éloigne jusqu'à disparaître : le bouton ne saute pas au milieu.
    let hesitation = (1.0 - hauteur.0.abs() / FRANC).max(0.0) * 24.0;
    let limite = PART_GARDEE * hauteur.0.abs() - hesitation;
    DemiTons(if hauteur.0 < 0.0 {
        libre.min(-limite)
    } else {
        libre.max(limite)
    })
}

/// Reprend une hauteur apprise auparavant.
pub fn fixer_habitude(hauteur: f32) {
    memoire(|m| {
        m.hauteur.store(hauteur.to_bits(), Relaxed);
        m.mesures.store(BIEN_CONNUE, Relaxed);
    });
}

/// Tient compte d'une mesure : vite au début, puis très lentement.
pub(super) fn apprendre(mesure: f32) {
    let poids = (1.0 / memoire(|m| m.mesures.fetch_add(1, Relaxed)) as f32).clamp(0.0008, 0.05);
    let actuelle = habitude();
    let nouvelle = actuelle * (mesure / actuelle).powf(poids);
    memoire(|m| m.hauteur.store(nouvelle.to_bits(), Relaxed));
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOMMES: [f32; 3] = [90.0, 118.0, 150.0];
    const FEMMES: [f32; 3] = [175.0, 206.0, 250.0];

    fn montee(hauteur: f32, adaptation: f32, habitude: f32) -> f32 {
        adapter(DemiTons(hauteur), Part(adaptation), habitude).0
    }

    #[test]
    fn un_personnage_garde_son_sens_pour_un_homme_comme_pour_une_femme() {
        for habitude in HOMMES.into_iter().chain(FEMMES) {
            for adaptation in [0.0, 0.5, 1.0] {
                for hauteur in [2.0, 5.0, 8.5, 15.0] {
                    let aigu = montee(hauteur, adaptation, habitude);
                    let grave = montee(-hauteur, adaptation, habitude);
                    assert!(
                        aigu >= 0.35 * hauteur - 1e-4,
                        "{habitude} {hauteur} : {aigu}"
                    );
                    assert!(
                        grave <= -0.35 * hauteur + 1e-4,
                        "{habitude} -{hauteur} : {grave}"
                    );
                }
            }
        }
    }

    #[test]
    fn le_personnage_se_ressemble_d_une_personne_a_l_autre() {
        // Une sorcière : un homme et une femme doivent finir plus près l'un de l'autre qu'au départ.
        let note = |habitude: f32| habitude * DemiTons(montee(7.0, 0.9, habitude)).ratio();
        assert!(note(206.0) / note(118.0) < 1.45);
        let geant = |habitude: f32| habitude * DemiTons(montee(-6.0, 0.8, habitude)).ratio();
        assert!(geant(206.0) / geant(118.0) < 1.45);
        // Une voix d'homme pour tout le monde.
        for habitude in HOMMES.into_iter().chain(FEMMES) {
            let note = habitude * DemiTons(montee(0.0, 1.0, habitude)).ratio();
            assert!((100.0..=135.0).contains(&note), "{habitude} : {note}");
        }
    }

    #[test]
    fn tourner_le_bouton_de_hauteur_ne_saute_pas() {
        for habitude in [90.0, 206.0] {
            for pas in -240..240 {
                let a = montee(pas as f32 * 0.1, 1.0, habitude);
                let b = montee((pas + 1) as f32 * 0.1, 1.0, habitude);
                assert!((b - a).abs() < 1.4, "{habitude} {pas} : {a} {b}");
            }
        }
    }

    #[test]
    fn une_autre_personne_ailleurs_ne_change_pas_l_habitude_d_un_test() {
        fixer_habitude(110.0);
        std::thread::spawn(|| fixer_habitude(220.0)).join().unwrap();
        assert!((habitude() - 110.0).abs() < 1e-3);
    }

    #[test]
    fn sans_adaptation_la_hauteur_est_celle_qu_on_demande() {
        for hauteur in [-20.0, -12.0, -0.5, 0.0, 1.0, 12.0] {
            assert!((montee(hauteur, 0.0, 206.0) - hauteur).abs() < 1e-4);
        }
    }
}
