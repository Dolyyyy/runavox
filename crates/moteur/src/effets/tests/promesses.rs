//! Chaque effet fait ce que son nom promet.
use super::*;

/// Ce qu'une chaîne fait au volume d'une note, en décibels, une fois en régime.
fn gain_a(chaine: &str, frequence: f32) -> f32 {
    let son = note(frequence, 0.6);
    let apres = passer(chaine, &son);
    let regime = echantillons(0.3)..;
    volume_a(&apres[regime.clone()], frequence) - volume_a(&son[regime], frequence)
}

#[test]
fn le_filtre_coupe_ce_qu_on_lui_demande() {
    let franc = "filtre b=400 h=4000";
    assert!(gain_a(franc, 100.0) < -40.0);
    assert!(gain_a(franc, 12_000.0) < -30.0);
    assert!(gain_a(franc, 1200.0).abs() < 1.0);
}

#[test]
fn le_filtre_doux_coupe_deux_fois_moins() {
    let (franc, doux) = (
        gain_a("filtre b=400", 100.0),
        gain_a("filtre b=400 p=Douce", 100.0),
    );
    assert!((franc / doux - 2.0).abs() < 0.1, "{franc} {doux}");
}

#[test]
fn l_egaliseur_regle_chaque_bande() {
    for (reglage, frequence) in [
        ("g", 50.0),
        ("b", 380.0),
        ("m", 1200.0),
        ("p", 3400.0),
        ("a", 14_000.0),
    ] {
        for db in [-12.0, 12.0] {
            let gain = gain_a(&format!("egal {reglage}={db}"), frequence);
            assert!((gain - db).abs() < 1.5, "{reglage}={db} donne {gain}");
        }
    }
}

#[test]
fn la_resonance_fait_une_bosse_etroite() {
    assert!((gain_a("nez f=12 n=1000", 1000.0) - 12.0).abs() < 0.5);
    assert!(gain_a("nez f=12 n=1000", 250.0).abs() < 1.5);
}

#[test]
fn le_volume_est_en_decibels() {
    assert!((gain_a("volume f=-6", 500.0) + 6.0).abs() < 0.05);
}

#[test]
fn le_compresseur_rapproche_les_murmures_des_cris() {
    let mut son = note(300.0, 2.0);
    let moitie = son.len() / 2;
    son[..moitie].iter_mut().for_each(|x| *x *= 0.1);
    let apres = passer("cinema f=0.8", &son);
    let regime = echantillons(0.6);
    let murmure = volume(&apres[regime..moitie]);
    let cri = volume(&apres[moitie + regime / 2..]);
    assert!((3.0..9.0).contains(&(cri - murmure)), "{murmure} {cri}");
}

#[test]
fn la_saturation_ajoute_des_harmoniques_sans_fausses_notes() {
    // Trois harmoniques impairs de 3,1 kHz dépassent 24 kHz : repliés, ils tomberaient à 4,6 kHz.
    let apres = passer("sature f=0.7 t=12000", &note(3100.0, 0.5));
    let regime = &apres[echantillons(0.1)..];
    let voulu = volume_a(regime, 3100.0);
    assert!(volume_a(regime, 9300.0) > voulu - 22.0);
    let replie = volume_a(regime, 48_000.0 - 14.0 * 3100.0) - voulu;
    assert!(replie < -40.0, "{replie}");
}

#[test]
fn le_metal_deplace_les_notes() {
    let apres = passer("metal f=1 n=200", &note(1000.0, 0.5));
    let regime = &apres[echantillons(0.1)..];
    assert!(volume_a(regime, 800.0) > -20.0 && volume_a(regime, 1200.0) > -20.0);
    assert!(volume_a(regime, 1000.0) < -50.0);
}

#[test]
fn le_son_abime_a_peu_de_niveaux() {
    let apres = passer("abime f=1", &note(200.0, 0.3));
    let changements = apres.windows(2).filter(|w| w[0] != w[1]).count();
    assert!(changements < apres.len() / 20);
}

#[test]
fn le_battement_palpite_a_sa_vitesse() {
    let apres = passer("battement f=1 v=5", &note(1000.0, 1.0));
    let creux = |t: f32| volume(&apres[echantillons(t)..echantillons(t + 0.004)]);
    assert!(creux(0.098) < creux(0.198) - 25.0);
    assert!(creux(0.298) < creux(0.398) - 25.0);
}

#[test]
fn l_echo_revient_a_l_heure() {
    let mut son = vec![0.0; echantillons(1.0)];
    son[0] = 0.5;
    let apres = passer("echo f=0.5 d=300 r=0.5", &son);
    let autour = |t: f32| {
        let i = echantillons(t);
        apres[i - 50..i + 50].iter().map(|x| x.abs()).sum::<f32>()
    };
    assert!((autour(0.3) - 0.25).abs() < 0.01, "{}", autour(0.3));
    assert!((autour(0.6) - 0.125).abs() < 0.02, "{}", autour(0.6));
    assert!(autour(0.15) < 1e-6);
}

#[test]
fn le_tuyau_resonne_puis_se_tait() {
    let mut son = vec![0.0; echantillons(1.0)];
    son[10] = 0.8;
    let apres = passer("tuyau f=0.9 n=200", &son);
    let morceau = |t: f32| volume(&apres[echantillons(t)..echantillons(t + 0.02)]);
    assert!(morceau(0.02) > -60.0);
    assert!(morceau(0.5) < morceau(0.02) - 30.0);
}

#[test]
fn les_dedoublements_gardent_le_volume_et_ne_creusent_pas_les_graves() {
    for chaine in ["choeur f=1", "tourbillon f=0.6"] {
        let ecart = volume(&passer(chaine, &FEMME)) - volume(&FEMME);
        assert!(ecart.abs() < 4.0, "{chaine} : {ecart}");
    }
    let graves = [90.0, 110.0, 130.0, 150.0, 170.0].map(|f| gain_a("choeur f=0.6", f));
    assert!(graves.iter().all(|g| *g > -4.5), "{graves:?}");
}

#[test]
fn la_bete_se_tait_avec_la_voix() {
    let mut son = FEMME.clone();
    let fin = son.len();
    son.resize(fin + echantillons(0.5), 0.0);
    for articulation in ["0", "0.5", "1"] {
        let apres = passer(&format!("b-troll f=1 a={articulation}"), &son);
        let reste = volume(&apres[fin + echantillons(0.25)..]);
        assert!(reste < -55.0, "a={articulation} : {reste}");
        let ajout: Vec<f32> = apres.iter().zip(&son).map(|(a, b)| a - b).collect();
        assert!(volume(&ajout[..fin]) > volume(&FEMME) - 15.0);
    }
}

#[test]
fn le_repos_attend_la_fin_de_la_phrase() {
    let mut son = HOMME.clone();
    let fin = son.len();
    son.resize(fin + echantillons(2.0), 0.0);
    let apres = passer("r-grogne f=1", &son);
    assert!(volume(&apres[fin..fin + echantillons(0.3)]) < -80.0);
    assert!(volume(&apres[fin + echantillons(0.7)..fin + echantillons(1.2)]) > -45.0);
}

#[test]
fn le_repos_s_efface_quand_on_reprend_la_parole() {
    let mut son = HOMME.clone();
    son.resize(son.len() + echantillons(1.5), 0.0);
    let reprise = son.len();
    son.extend(note(500.0, 0.5));
    let apres = passer("r-grogne f=1 d=3", &son);
    let cri: Vec<f32> = apres.iter().zip(&son).map(|(a, b)| a - b).collect();
    assert!(volume(&cri[reprise - 4800..reprise]) > -45.0);
    assert!(volume(&cri[reprise + echantillons(0.2)..]) < -70.0);
}

#[test]
fn les_fonds_s_entendent_sans_parler() {
    for fond in crate::genres::FondSonore::NOMS {
        let chaine = format!("f-vent f=1 s={}", fond.replace(' ', "_"));
        let apres = passer(&chaine, &vec![0.0; echantillons(3.0)]);
        let volume = volume(&apres);
        assert!((-50.0..-8.0).contains(&volume), "{fond} : {volume}");
    }
}
