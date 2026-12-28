//! La gorge change la hauteur, la taille et le grain de la voix, et rien d'autre.
use super::*;
use crate::{
    effets::tests::{echantillons, volume, volume_a},
    genres::{Gamme, Ton},
    unites::{Hertz, Millisecondes},
};

/// Échantillons entre l'entrée d'un son et sa sortie.
const ATTENTE: usize = RETARD - 1;

/// Voyelle tenue : tous les harmoniques de `frequence`, avec deux bosses de voyelle.
fn voyelle(frequence: f32, secondes: f32) -> Vec<f32> {
    let bosse = |f: f32, centre: f32| (-((f - centre) / 300.0).powi(2)).exp();
    let harmoniques: Vec<(f64, f32)> = (1..60)
        .map(|k| k as f32 * frequence)
        .filter(|f| *f < 8000.0)
        .map(|f| {
            (
                f64::from(f),
                0.02 + bosse(f, 700.0) + 0.5 * bosse(f, 1800.0),
            )
        })
        .collect();
    let son: Vec<f32> = (0..echantillons(secondes))
        .map(|i| {
            let temps = i as f64 / f64::from(FE) * std::f64::consts::TAU;
            harmoniques
                .iter()
                .map(|(f, force)| (f * temps).cos() as f32 * force)
                .sum()
        })
        .collect();
    let crete = son.iter().fold(0f32, |m, x| m.max(x.abs()));
    son.iter().map(|x| x * 0.4 / crete).collect()
}

fn chanter(son: &[f32], gorge: &Gorge) -> Vec<f32> {
    let mut psola = Psola::new();
    let mut son = son.to_vec();
    son.chunks_mut(480).for_each(|b| psola.traiter(b, gorge));
    son
}

/// Hauteur entendue à la fin d'un son, en hertz.
fn hauteur(son: &[f32]) -> f32 {
    let mut psola = Psola::new();
    psola.traiter(&mut son.to_vec(), &Gorge::default());
    psola.f0
}

fn hauteur_de(demi_tons: f32) -> Gorge {
    Gorge {
        hauteur: DemiTons(demi_tons),
        ..Gorge::default()
    }
}

#[test]
fn la_hauteur_est_bien_mesuree() {
    for frequence in [80.0, 118.0, 163.0, 220.0, 310.0, 440.0] {
        let mesuree = hauteur(&voyelle(frequence, 0.3));
        assert!(
            (mesuree / frequence - 1.0).abs() < 0.005,
            "{frequence} : {mesuree}"
        );
    }
    assert_eq!(hauteur(&vec![0.0; 9600]), 0.0);
}

#[test]
fn monter_d_une_octave_double_la_fondamentale() {
    for depart in [110.0, 200.0] {
        for demi_tons in [-12.0, -5.0, 0.0, 4.0, 12.0] {
            let voulue = depart * DemiTons(demi_tons).ratio();
            let apres = chanter(&voyelle(depart, 1.0), &hauteur_de(demi_tons));
            if (75.0..470.0).contains(&voulue) {
                let mesuree = hauteur(&apres);
                assert!(
                    (mesuree / voulue - 1.0).abs() < 0.006,
                    "{voulue} : {mesuree}"
                );
            }
        }
    }
}

#[test]
fn une_voyelle_tenue_reste_propre() {
    // Entre deux harmoniques, il ne doit rien y avoir : c'est là que s'entend un grain robotique.
    for demi_tons in [-7.0, -3.0, 3.0, 8.0] {
        let depart = 123.4;
        let frequence = depart * DemiTons(demi_tons).ratio();
        let apres = chanter(&voyelle(depart, 1.2), &hauteur_de(demi_tons));
        let regime = &apres[echantillons(0.4)..];
        for harmonique in 2..5 {
            let juste = volume_a(regime, harmonique as f32 * frequence);
            let entre = volume_a(regime, (harmonique as f32 + 0.5) * frequence);
            assert!(entre < juste - 40.0, "{demi_tons} : {juste} {entre}");
        }
    }
}

#[test]
fn la_taille_deplace_le_timbre_sans_toucher_a_la_note() {
    let voix = voyelle(110.0, 1.0);
    let petit = chanter(
        &voix,
        &Gorge {
            taille: DemiTons(12.0),
            ..Gorge::default()
        },
    );
    assert!((hauteur(&petit) / 110.0 - 1.0).abs() < 0.006);
    // La bosse de 700 Hz passe à 1400 Hz.
    let regime = echantillons(0.4)..;
    let bosse = |son: &[f32], f: f32| volume_a(&son[regime.clone()], f);
    assert!(bosse(&voix, 660.0) > bosse(&voix, 1320.0) + 10.0);
    assert!(bosse(&petit, 1320.0) > bosse(&petit, 660.0) + 6.0);
}

#[test]
fn au_repos_la_gorge_rend_la_voix_en_retard() {
    let voix = &crate::effets::tests::FEMME;
    let apres = chanter(voix, &Gorge::default());
    let (avant, apres) = (&voix[..voix.len() - ATTENTE], &apres[ATTENTE..]);
    // Chaque période peut glisser d'une fraction d'elle-même : on compare les volumes, pas les ondes.
    for (avant, apres) in avant
        .as_chunks::<2400>()
        .0
        .iter()
        .zip(apres.as_chunks::<2400>().0)
    {
        let ecart = volume(apres) - volume(avant);
        assert!(volume(avant) < -45.0 || ecart.abs() < 4.0, "{ecart}");
    }
    assert!((volume(avant) - volume(apres)).abs() < 1.5);
}

#[test]
fn la_voix_nue_passe_intacte() {
    let voix = voyelle(150.0, 0.5);
    let nue = Gorge {
        voix_nue: Part(1.0),
        ..hauteur_de(9.0)
    };
    let apres = chanter(&voix, &nue);
    let ecart = apres[ATTENTE + 1..]
        .iter()
        .zip(&voix[1..])
        .fold(0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(ecart < 1e-6, "{ecart}");
}

#[test]
fn une_seule_note_reste_sur_sa_note() {
    let note = Gorge {
        monotone: Part(1.0),
        note: Hertz(140.0),
        ..Gorge::default()
    };
    for depart in [100.0, 250.0] {
        let mesuree = hauteur(&chanter(&voyelle(depart, 0.8), &note));
        assert!((mesuree / 140.0 - 1.0).abs() < 0.006, "{mesuree}");
    }
}

#[test]
fn le_chant_accroche_la_gamme() {
    let chant = Gorge {
        chant: Part(1.0),
        gamme: Gamme::Majeure,
        ton: Ton::Do,
        ..Gorge::default()
    };
    // Entre le do# et le ré de do majeur : la voix doit aller au ré (146,83 Hz).
    let mesuree = hauteur(&chanter(&voyelle(142.0, 1.0), &chant));
    assert!((mesuree / 146.83 - 1.0).abs() < 0.006, "{mesuree}");
}

#[test]
fn le_murmure_n_a_plus_de_note() {
    let murmure = Gorge {
        souffle: Part(1.0),
        ..Gorge::default()
    };
    let voix = voyelle(150.0, 1.0);
    let apres = chanter(&voix, &murmure);
    let regime = echantillons(0.4)..;
    assert!(
        volume_a(&apres[regime.clone()], 750.0) < volume_a(&voix[regime.clone()], 750.0) - 12.0
    );
    assert!(volume(&apres[regime.clone()]) > volume(&voix[regime]) - 12.0);
}

#[test]
fn une_couche_ajoute_sa_note() {
    let mut double = Gorge::default();
    double.couches.ajouter(Couche {
        hauteur: DemiTons(-12.0),
        volume: Part(1.0),
        retard: Millisecondes(10.0),
        ..Couche::default()
    });
    let apres = chanter(&voyelle(200.0, 1.0), &double);
    // Trois demies de 200 Hz n'existe que dans l'octave grave.
    assert!(volume_a(&apres[echantillons(0.4)..], 300.0) > -50.0);
}

#[test]
fn les_couches_en_trop_sont_ignorees() {
    let mut couches = Couches::default();
    (0..MAX_COUCHES + 5).for_each(|_| couches.ajouter(Couche::default()));
    assert_eq!(couches.liste().len(), MAX_COUCHES);
}

#[test]
fn les_consonnes_ne_creusent_pas_le_volume() {
    // Souffle et voyelle s'enchaînent sans pause : le volume ne doit pas tomber entre les deux.
    let mut hasard = Hasard::new(77);
    let mut son = vec![];
    for _ in 0..5 {
        son.extend((0..7200).map(|_| hasard.bruit() * 0.2));
        son.extend(voyelle(115.0, 0.2));
    }
    let attendu = volume(&son);
    let apres = chanter(&son, &hauteur_de(-4.0));
    for morceau in apres[RETARD + 4800..].as_chunks::<960>().0 {
        assert!(volume(morceau) > attendu - 12.0, "{}", volume(morceau));
    }
}

#[test]
fn une_ombre_ne_bat_pas_avec_la_voix() {
    // Une octave et une quinte plus bas : leurs périodes tombent sur celles de la voix, le volume ne
    // palpite donc pas sur une voyelle tenue.
    for demi_tons in [-12.0, -7.0] {
        let mut double = Gorge::default();
        double.couches.ajouter(Couche {
            hauteur: DemiTons(demi_tons),
            volume: Part(0.8),
            flou: DemiTons(0.08),
            ..Couche::default()
        });
        let apres = chanter(&voyelle(200.0, 3.0), &double);
        let volumes: Vec<f32> = apres[echantillons(0.5)..]
            .chunks_exact(echantillons(0.06))
            .map(volume)
            .collect();
        let (bas, haut) = volumes
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(haut - bas < 0.8, "{demi_tons} : {bas} {haut}");
    }
}

#[test]
fn les_sifflantes_restent_a_leur_place() {
    let mut hasard = Hasard::new(31);
    let mut coupe = crate::effets::Biquad::default();
    coupe.passe_haut(6000.0);
    let souffle: Vec<f32> = (0..echantillons(1.0))
        .map(|_| coupe.tic(hasard.bruit() * 0.3))
        .collect();
    let bande = |son: &[f32], centre: f32| {
        let mut filtre = crate::effets::Biquad::default();
        filtre.passe_bande(centre, 3.0);
        let son: Vec<f32> = son.iter().map(|x| filtre.tic(*x)).collect();
        volume(&son[echantillons(0.3)..])
    };
    // Une grosse voix siffle un peu moins fort, pour que ses « s » ne couvrent pas le reste.
    for (taille, attendu) in [(-6.0, -6.0), (6.0, 0.0)] {
        let gorge = Gorge {
            taille: DemiTons(taille),
            ..hauteur_de(taille)
        };
        let apres = chanter(&souffle, &gorge);
        let ecart = bande(&apres, 9000.0) - bande(&souffle, 9000.0);
        assert!((ecart - attendu).abs() < 4.0, "{taille} : {ecart}");
    }
}

#[test]
fn une_voix_rauque_ne_ronfle_pas_comme_un_rasoir() {
    // Une période faible sur deux ferait une note une octave plus bas.
    let rauque = Gorge {
        rauque: Part(0.7),
        ..Gorge::default()
    };
    let apres = chanter(&voyelle(120.0, 3.0), &rauque);
    let regime = &apres[echantillons(0.4)..];
    let entre = volume_a(regime, 660.0);
    assert!(entre < volume_a(regime, 720.0) - 14.0, "{entre}");
}
