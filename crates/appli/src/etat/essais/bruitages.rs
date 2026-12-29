//! La table de bruitages vue de l'appli : clics, favoris, enregistrements.
use super::*;

#[test]
fn un_clic_sur_un_son_en_boucle_l_arrete() {
    let mut banc = Banc::new("boucle");
    let jouent = |banc: &Banc| verrou(&banc.etat.partage.jouent).len();
    verrou(&banc.etat.banque).insert("l-pluie".into(), Arc::new(vec![0.1; 4800]));
    banc.etat.jouer("l-pluie", Public::ToutLeMonde);
    banc.se_taire(1.0);
    assert_eq!(jouent(&banc), 1);
    banc.etat.jouer("l-pluie", Public::ToutLeMonde);
    banc.se_taire(0.3);
    assert_eq!(jouent(&banc), 0);
    banc.etat.jouer("inconnu", Public::ToutLeMonde);
    assert!(banc.message().contains("pas encore chargé"));
}

#[test]
fn un_clic_lance_un_son_un_autre_l_arrete() {
    let mut banc = Banc::new("clic");
    let jouent = |banc: &Banc| verrou(&banc.etat.partage.jouent).len();
    for (id, duree) in [
        ("long", 48_000 * 5),
        ("bref", 48_000),
        ("autre", 48_000 * 5),
    ] {
        verrou(&banc.etat.banque).insert(id.into(), Arc::new(vec![0.1; duree]));
    }
    banc.etat.jouer("long", Public::ToutLeMonde);
    banc.se_taire(0.1);
    assert_eq!(jouent(&banc), 1);
    banc.etat.jouer("long", Public::ToutLeMonde);
    banc.se_taire(0.1);
    assert_eq!(jouent(&banc), 0);

    banc.etat.jouer("bref", Public::ToutLeMonde);
    banc.se_taire(0.5);
    banc.etat.jouer("bref", Public::ToutLeMonde);
    banc.se_taire(0.1);
    let position = verrou(&banc.etat.partage.jouent)[0].position;
    assert!(position < 48_000 / 5, "il repart du début : {position}");

    banc.etat.r().un_son_a_la_fois = true;
    banc.etat.jouer("long", Public::ToutLeMonde);
    banc.se_taire(0.1);
    banc.etat.jouer("autre", Public::ToutLeMonde);
    banc.se_taire(0.1);
    assert_eq!(verrou(&banc.etat.partage.jouent)[0].id, "autre");
    assert_eq!(jouent(&banc), 1);
}

#[test]
fn les_ambiances_restent_derriere_un_son_a_la_fois() {
    let mut banc = Banc::new("ambiance");
    for id in ["l-pluie", "cri"] {
        verrou(&banc.etat.banque).insert(id.into(), Arc::new(vec![0.1; 48_000 * 5]));
    }
    banc.etat.r().un_son_a_la_fois = true;
    banc.etat.jouer("l-pluie", Public::ToutLeMonde);
    banc.se_taire(0.1);
    banc.etat.jouer("cri", Public::ToutLeMonde);
    banc.se_taire(0.1);
    assert_eq!(verrou(&banc.etat.partage.jouent).len(), 2);
}

#[test]
fn un_bruitage_enregistre_se_garde_se_coupe_et_se_retrouve() {
    let mut banc = Banc::new("prise");
    banc.etat.enregistrer_bruitage();
    banc.passer(&note(200.0, 0.05, 1.0));
    assert!(banc.etat.prise_en_cours().is_some());
    banc.etat.ordre(Ordre::FinBruitage);
    banc.se_taire(0.01);
    banc.etat.ranger_prise();
    assert!(banc.etat.prise_en_cours().is_none());
    let id = verrou(&banc.etat.son_a_regler).take().unwrap();
    assert_eq!(banc.etat.r().sons[0].nom, "Mon bruitage 1");

    banc.etat.modifier_son(&id, "  Porte ", Some((0.2, 0.6)));
    banc.etat.lancer(&id, Public::MoiSeul);
    let casque = banc.se_taire(0.2);
    assert!(niveau(&casque) > 0.05, "on s'entend");
    let longueur = verrou(&banc.etat.partage.jouent)[0].longueur as f32;
    assert!((longueur / 48_000.0 - 0.4).abs() < 0.01, "{longueur}");
    banc.etat.ecrire();

    let relu = Etat::nouveau(banc._provisoire.donnees());
    relu.charger_sons();
    assert_eq!(relu.r().sons[0].nom, "Porte");
    assert_eq!(relu.r().sons[0].coupe, Some((0.2, 0.6)));
    assert!(relu.son(&id).is_some());
}

#[test]
fn un_enregistrement_muet_ou_jete_ne_laisse_rien() {
    let mut banc = Banc::new("jete");
    banc.etat.enregistrer_bruitage();
    banc.passer(&[0.0; 48_000]);
    banc.etat.ordre(Ordre::FinBruitage);
    banc.passer(&[0.0; 480]);
    banc.etat.ranger_prise();
    assert!(banc.message().contains("rien entendu"));

    banc.etat.enregistrer_bruitage();
    banc.passer(&note(200.0, 0.3, 1.0));
    banc.etat.jeter_prise();
    banc.se_taire(0.01);
    banc.etat.ranger_prise();
    assert!(banc.etat.r().sons.is_empty());
    assert!(verrou(&banc.etat.son_a_regler).is_none());
}

#[test]
fn supprimer_un_son_oublie_tout_ce_qui_le_concerne() {
    let banc = Banc::new("suppression");
    let etat = &banc.etat;
    let fichier = etat.dossier.son("u-1.wav");
    std::fs::write(&fichier, "son").unwrap();
    {
        let mut reglages = etat.r();
        reglages.sons.push(reglages::Son {
            id: "u-1".into(),
            nom: "Klaxon".into(),
            fichier: "u-1.wav".into(),
            coupe: None,
        });
        reglages.vol_son.insert("u-1".into(), 0.5);
        reglages.boucles.push("u-1".into());
        let action = Action::Son("u-1".into());
        reglages.touches.push((action, touche(F5, false)));
    }
    etat.supprimer_son("u-1");
    let reglages = etat.r();
    assert!(reglages.sons.is_empty() && reglages.touches.is_empty());
    assert!(reglages.boucles.is_empty() && reglages.vol_son.is_empty());
    assert!(!fichier.exists());
}

#[test]
fn un_bruitage_que_personne_n_entendra_previent() {
    let banc = Banc::new("inaudible");
    let etat = &banc.etat;
    verrou(&etat.banque).insert("cri".into(), Arc::new(vec![0.1; 4800]));
    let message = || verrou(&etat.message).take().map(|(message, _)| message);
    etat.lancer("cri", Public::ToutLeMonde);
    assert_eq!(message(), None);
    etat.r().sons_micro = false;
    etat.lancer("cri", Public::ToutLeMonde);
    assert!(message().is_some_and(|m| m.contains("Toi seul")));
    etat.lancer("cri", Public::MoiSeul);
    assert_eq!(message(), None);
    etat.envoyer_les_bruitages();
    assert!(
        etat.partage
            .sons_micro
            .load(std::sync::atomic::Ordering::Relaxed)
    );
    etat.r().vol_son.insert("cri".into(), 0.0);
    etat.lancer("cri", Public::ToutLeMonde);
    assert!(message().is_some_and(|m| m.contains("zéro")));
}
