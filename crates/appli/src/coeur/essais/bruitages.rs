//! Les bruitages dans le fil audio : départ, arrêt, boucle, coupe et enregistrement.
use super::*;
use crate::coeur::bruitages::LECTURES_MAX;

#[test]
fn un_bruitage_en_boucle_tourne_jusqu_a_ce_qu_on_l_arrete() {
    let mut banc = Banc::new();
    banc.commande.envoyer(bruitage("vent", 1000, true));
    let rendu = banc.se_taire(1.0);
    assert!(proche(niveau(fin(&rendu.jeu)), 0.2));
    assert_eq!(verrou(&banc.partage.jouent)[0].id, "vent");

    banc.commande.envoyer(Ordre::Volume {
        id: "vent".into(),
        volume: 0.5,
    });
    let plus_bas = banc.se_taire(0.5);
    assert!(proche(niveau(fin(&plus_bas.jeu)), 0.1));

    banc.commande.envoyer(Ordre::Arreter("vent".into()));
    let mut arret = plus_bas.jeu[plus_bas.jeu.len() - 1..].to_vec();
    arret.extend(banc.se_taire(1.2).jeu);
    assert!(plus_grand_saut(&arret) < 0.002, "arrêt en fondu");
    assert_eq!(niveau(fin(&arret)), 0.0);
    assert!(verrou(&banc.partage.jouent).is_empty());
}

#[test]
fn un_bruitage_simple_finit_tout_seul() {
    let mut banc = Banc::new();
    banc.commande.envoyer(bruitage("gong", 4800, false));
    banc.commande.envoyer(bruitage("vide", 0, true));
    let rendu = banc.se_taire(0.05);
    assert!(proche(niveau(fin(&rendu.jeu)), 0.2));
    let gong = verrou(&banc.partage.jouent)[0].clone();
    assert_eq!(gong.id, "gong");
    assert!(proche(gong.avancement(), 0.5), "{gong:?}");
    banc.se_taire(0.06);
    assert!(verrou(&banc.partage.jouent).is_empty());
}

#[test]
fn les_bruitages_peuvent_rester_dans_le_casque() {
    let mut banc = Banc::new();
    banc.partage.sons_micro.store(false, Relaxed);
    banc.se_taire(0.1);
    banc.commande.envoyer(bruitage("vent", 1000, true));
    banc.se_taire(0.3);
    let rendu = banc.se_taire(0.2);
    assert!(niveau(fin(&rendu.jeu)) < 1e-3);
    assert!(proche(niveau(fin(&rendu.casque)), 0.2));
}

#[test]
fn trop_de_bruitages_ne_casse_rien_et_l_arret_les_coupe_tous() {
    let mut banc = Banc::new();
    for numero in 0..60 {
        banc.commande
            .envoyer(bruitage(&format!("son {numero}"), 1000, true));
    }
    let rendu = banc.se_taire(0.2);
    assert!(rendu.jeu.iter().all(|x| x.abs() <= 1.0));
    assert_eq!(verrou(&banc.partage.jouent).len(), LECTURES_MAX);
    banc.commande.envoyer(Ordre::ToutArreter);
    assert_eq!(niveau(fin(&banc.se_taire(0.5).jeu)), 0.0);
}

#[test]
fn un_bruitage_pour_moi_seul_ne_part_jamais_au_jeu() {
    let mut banc = Banc::new();
    banc.commande.envoyer(Ordre::Jouer(Depart {
        pour_moi: true,
        ..Depart::new("essai", Arc::new(vec![0.2; SECONDE]))
    }));
    let rendu = banc.se_taire(0.5);
    assert_eq!(niveau(&rendu.jeu), 0.0);
    assert!(proche(niveau(fin(&rendu.casque)), 0.2));
    assert!(verrou(&banc.partage.jouent)[0].pour_moi);
}

/// Un son dont les deux bouts n'ont rien à voir claquerait à chaque tour.
#[test]
fn une_boucle_reprend_sans_claquer() {
    let mut banc = Banc::new();
    let montee: Vec<f32> = (0..SECONDE / 2)
        .map(|i| 0.6 * i as f32 / (SECONDE / 2) as f32 - 0.3)
        .collect();
    banc.commande.envoyer(Ordre::Jouer(Depart {
        boucle: true,
        ..Depart::new("rampe", Arc::new(montee))
    }));
    let rendu = banc.se_taire(3.0);
    let saut = plus_grand_saut(&rendu.jeu);
    assert!(saut < 0.001, "saut de {saut}");
}

#[test]
fn un_son_coupe_ne_joue_que_la_partie_gardee_en_douceur() {
    let mut banc = Banc::new();
    let mut son = vec![0.9; SECONDE];
    son[SECONDE / 4..SECONDE / 2].fill(0.2);
    banc.commande.envoyer(Ordre::Jouer(Depart {
        plage: SECONDE / 4..SECONDE / 2,
        ..Depart::new("coupe", Arc::new(son))
    }));
    let rendu = banc.se_taire(0.5);
    assert!(rendu.jeu.iter().all(|x| x.abs() < 0.21));
    assert!(proche(niveau(&rendu.jeu[2_000..10_000]), 0.2));
    assert!(plus_grand_saut(&rendu.jeu) < 0.002, "bords adoucis");
    assert_eq!(niveau(fin(&rendu.jeu)), 0.0);
}

#[test]
fn une_plage_hors_du_son_ne_casse_rien() {
    let mut banc = Banc::new();
    for plage in [500..9_000, 9_000..10_000] {
        banc.commande.envoyer(Ordre::Jouer(Depart {
            plage,
            boucle: true,
            ..Depart::new("trop loin", Arc::new(vec![0.2; 1_000]))
        }));
        assert!(banc.se_taire(0.1).jeu.iter().all(|x| x.is_finite()));
    }
}

#[test]
fn on_enregistre_un_bruitage_au_micro_ou_avec_sa_voix_transformee() {
    let mut banc = Banc::new();
    banc.commande.envoyer(Ordre::Voix(chaine(&volume(-20.0))));
    banc.se_taire(0.2);
    let mut enregistrer = |source| {
        let reserve = Vec::with_capacity(SECONDE);
        banc.commande
            .envoyer(Ordre::EnregistrerBruitage(source, reserve));
        banc.parler(0.5);
        assert!(banc.partage.prise_position.load(Relaxed) > 0);
        banc.commande.envoyer(Ordre::FinBruitage);
        banc.se_taire(0.01);
        assert_eq!(banc.partage.prise_position.load(Relaxed), 0);
        assert_eq!(
            banc.etape(),
            Etape::Repos,
            "la phrase témoin n'est pas touchée"
        );
        niveau(fin(&verrou(&banc.partage.prise_faite).take().unwrap()))
    };
    let nue = enregistrer(Source::Micro);
    let transformee = enregistrer(Source::VoixTransformee);
    assert!(proche(nue, 0.3 / 2f32.sqrt()));
    assert!(proche(transformee, nue * Decibels(-20.0).gain()));
}
