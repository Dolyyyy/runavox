//! Chaque effet fait ce que son nom promet.
use super::*;

/// La voix dans une chaîne qui ne change rien.
fn nue(son: &[f32]) -> Vec<f32> {
    passer("volume f=0", son)
}

/// Ce qu'une chaîne ajoute à la voix.
fn ajout(chaine: &str, son: &[f32]) -> Vec<f32> {
    let apres = passer(chaine, son);
    apres.iter().zip(nue(son)).map(|(a, b)| a - b).collect()
}

/// Ce qu'une chaîne fait au volume d'une note, en décibels, une fois en régime. On compare à une
/// chaîne qui ne fait rien : toutes coupent les notes trop basses pour une voix.
fn gain_a(chaine: &str, frequence: f32) -> f32 {
    let brut = note(frequence, 0.6);
    let (son, apres) = (nue(&brut), passer(chaine, &brut));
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
fn un_micro_mal_regle_ne_bourdonne_pas() {
    // Un décalage continu, comme en ajoutent certains micros, puis un silence.
    let decalage = 0.1;
    let mut propre = HOMME.clone();
    propre.resize(propre.len() + echantillons(1.0), 0.0);
    let sale: Vec<f32> = propre.iter().map(|x| x + decalage).collect();
    for chaine in ["geant", "cinema", "ogre | cathedrale"] {
        let (propre, sale) = (passer(chaine, &propre), passer(chaine, &sale));
        let parole = echantillons(0.3)..HOMME.len();
        let ecart = volume(&sale[parole.clone()]) - volume(&propre[parole]);
        assert!(ecart.abs() < 0.5, "{chaine} : {ecart}");
    }
    let silence = passer("geant", &vec![decalage; echantillons(1.0)]);
    assert!(volume(&silence[echantillons(0.5)..]) < -80.0);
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
fn le_battement_palpite_a_sa_vitesse_sans_etre_regulier() {
    let apres = passer("battement f=1 v=5", &note(1000.0, 20.0));
    let volumes: Vec<f32> = apres.chunks(240).map(volume).collect();
    let creux: Vec<usize> = (3..volumes.len() - 3)
        .filter(|&i| volumes[i] < -18.0 && volumes[i - 3..=i + 3].iter().all(|v| *v >= volumes[i]))
        .collect();
    assert!((85..=115).contains(&creux.len()), "{}", creux.len());
    let durees = creux.windows(2).map(|w| w[1] - w[0]);
    let (court, long) = (durees.clone().min().unwrap(), durees.max().unwrap());
    assert!(long > court + 6, "{court} {long}");
}

#[test]
fn l_echo_revient_a_l_heure_sans_les_graves() {
    let revient = |frequence: f32| {
        let mut son = note(frequence, 0.1);
        son.resize(echantillons(1.2), 0.0);
        let apres = passer("echo f=0.5 d=300 r=0.5 e=0", &son);
        [0.0, 0.2, 0.3, 0.6].map(|t| {
            let i = echantillons(t + 0.02);
            volume_a(&apres[i..i + echantillons(0.06)], frequence)
        })
    };
    let [voix, vide, premier, deuxieme] = revient(1000.0);
    assert!(vide < voix - 50.0, "{vide}");
    assert!((premier - voix + 6.0).abs() < 1.0, "{premier}");
    assert!((deuxieme - premier + 6.0).abs() < 1.0, "{deuxieme}");
    let [voix, _, premier, _] = revient(90.0);
    assert!(premier < voix - 15.0, "{premier}");
}

#[test]
fn les_lieux_s_effacent_pendant_qu_on_parle() {
    // Une longue note, puis plus rien : la résonance doit être faible derrière la note, et remonter
    // une fois qu'elle s'arrête.
    let mut son = note(700.0, 1.5);
    let fin = son.len();
    son.resize(fin + echantillons(1.0), 0.0);
    for lieu in ["cathedrale", "montagne", "miroitement"] {
        let cle = if lieu == "miroitement" { "p" } else { "e" };
        let resonance = |effacement: f32| {
            let trainee = ajout(&format!("{lieu} f=0.5 {cle}={effacement}"), &son);
            let duree = echantillons(0.35);
            let silence = fin + echantillons(0.6);
            [fin - duree..fin, silence..silence + duree].map(|ou| volume(&trainee[ou]))
        };
        let [(pendant, silence), (pendant_efface, silence_efface)] =
            [resonance(0.0), resonance(1.0)].map(|[a, b]| (a, b));
        assert!((silence - silence_efface).abs() < 3.0, "{lieu}");
        // La voix baisse un peu pour laisser la place : cette part-là ne s'efface pas.
        assert!(
            pendant_efface < pendant - 1.5,
            "{lieu} : {pendant} {pendant_efface}"
        );
    }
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
    let cri = ajout("r-grogne f=1", &son);
    assert!(volume(&cri[fin..fin + echantillons(0.3)]) < -80.0);
    assert!(volume(&cri[fin + echantillons(0.7)..fin + echantillons(1.2)]) > -45.0);
}

#[test]
fn le_repos_s_efface_quand_on_reprend_la_parole() {
    let mut son = HOMME.clone();
    son.resize(son.len() + echantillons(1.5), 0.0);
    let reprise = son.len();
    son.extend(note(500.0, 0.5));
    let cri = ajout("r-grogne f=1 d=3", &son);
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

#[test]
fn le_feu_craque_sans_cliquer() {
    let feu = passer("f-feu f=1", &vec![0.0; echantillons(10.0)]);
    let crete = feu.iter().fold(0f32, |m, x| m.max(x.abs()));
    // Du bruit blanc coupé net ferait plus de trois fois sa crête.
    assert!(cassure(&feu) < 1.6 * crete, "{} {crete}", cassure(&feu));
    // Des braises, pas un souffle : les moments forts dépassent de loin le fond.
    let mut volumes: Vec<f32> = feu.chunks(480).map(volume).collect();
    volumes.sort_by(f32::total_cmp);
    assert!(volumes[volumes.len() * 97 / 100] > volumes[volumes.len() / 2] + 6.0);
}

#[test]
fn le_compresseur_ne_remonte_pas_les_sifflantes() {
    // Une voyelle forte et un « s » faible : le compresseur les rapproche, mais le « s » de moins.
    let faible = |frequence: f32| {
        let mut son = note(frequence, 1.0);
        son.iter_mut().for_each(|x| *x *= 0.2);
        volume(&passer("cinema f=0.6 c=0", &son)[echantillons(0.5)..]) - volume(&son)
    };
    let (voyelle, sifflante) = (faible(500.0), faible(7000.0));
    assert!(sifflante < voyelle - 3.0, "{voyelle} {sifflante}");
}

#[test]
fn le_compresseur_ne_remonte_pas_la_piece() {
    // Le bruit d'une chambre, 40 dB sous la voix, ne doit pas monter quand la voix devient dense.
    let mut piece = note(300.0, 1.5);
    piece.iter_mut().for_each(|x| *x *= 0.01);
    for force in ["0.4", "0.6", "0.9"] {
        let apres = passer(&format!("cinema f={force} c=0"), &piece);
        let montee = volume(&apres[echantillons(1.0)..]) - volume(&piece);
        assert!(montee < 0.5, "{force} : {montee}");
    }
}
