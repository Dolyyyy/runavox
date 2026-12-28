//! L'état de l'appli essayé sans fenêtre : un vrai dossier, et un fil audio qu'on fait avancer
//! à la main.
use super::*;
use crate::{
    coeur::{Coeur, liaison},
    essais::{DossierProvisoire, FausseSource, niveau, note},
    noeuds::Recette,
    phrase::Etape as EtapePhrase,
    touches::{ECHAP, Touche},
};

const F5: u16 = 0x74;

struct Banc {
    etat: Arc<Etat>,
    coeur: Coeur,
    _provisoire: DossierProvisoire,
}

impl Banc {
    fn new(nom: &str) -> Self {
        let provisoire = DossierProvisoire::new(nom);
        let etat = Arc::new(Etat::nouveau(provisoire.donnees()));
        etat.r().anti_bruit = false;
        etat.r().porte_db = -80.0;
        etat.r().vol_ecoute = 1.0;
        etat.appliquer();
        let (commande, reception) = liaison();
        *verrou(&etat.commande) = Some(commande);
        verrou(&etat.audio).marche = true;
        Self {
            coeur: Coeur::new(reception, etat.partage.clone(), &Recette::default()),
            etat,
            _provisoire: provisoire,
        }
    }

    /// Rend ce qu'on entend dans le casque.
    fn passer(&mut self, micro: &[f32]) -> Vec<f32> {
        let (mut jeu, mut casque) = (vec![0.0; micro.len()], vec![0.0; micro.len()]);
        self.coeur.traiter(micro, &mut jeu, &mut casque);
        casque
    }
    fn se_taire(&mut self, secondes: f32) -> Vec<f32> {
        self.passer(&note(1.0, 0.0, secondes))
    }
    fn message(&self) -> String {
        self.etat
            .lire(&self.etat.message)
            .map(|(message, _)| message)
            .unwrap_or_default()
    }
}

fn touche(vk: u16, ctrl: bool) -> Touche {
    Touche {
        vk,
        ctrl,
        ..Default::default()
    }
}

#[test]
fn les_reglages_se_retrouvent_au_demarrage_suivant() {
    let provisoire = DossierProvisoire::new("reglages");
    let etat = Etat::nouveau(provisoire.donnees());
    etat.choisir("demon");
    etat.r().vol_micro = 1.5;
    etat.r().pseudo = "Camille".into();
    etat.r().touches.push((Action::Muet, touche(F5, true)));
    let mut recette = etat.courante().recette;
    recette.gain = 3.0;
    etat.retoucher(recette.clone());
    etat.sauver();
    etat.ecrire();

    let relu = Etat::nouveau(provisoire.donnees());
    assert_eq!(relu.courante().id, "demon");
    assert_eq!(relu.courante().recette, recette);
    assert_eq!(relu.r().vol_micro, 1.5);
    assert_eq!(relu.partage.volumes().micro, Part(1.5));
    assert_eq!(relu.raccourci(&Action::Muet), Some(touche(F5, true)));
    assert!(!provisoire.donnees().reglages_abimes().exists());
    assert!(!provisoire.chemin().join("reglages.tmp").exists());
}

#[test]
fn des_reglages_abimes_sont_mis_de_cote_et_on_repart_de_zero() {
    let provisoire = DossierProvisoire::new("abimes");
    let dossier = provisoire.donnees();
    for abimes in [&b"{ \"voix\": \"dem"[..], b"", b"[1, 2]", &[0; 64]] {
        std::fs::write(dossier.reglages(), abimes).unwrap();
        let etat = Etat::nouveau(dossier.clone());
        assert_eq!(etat.courante().id, reglages::VOIX_DE_DEPART);
        assert!(etat.lire(&etat.message).is_some(), "on le dit");
        etat.ecrire();
        assert_eq!(std::fs::read(dossier.reglages_abimes()).unwrap(), abimes);
        let (_, encore_abimes) = Reglages::lire(&dossier, &etat.livrees);
        assert!(!encore_abimes, "le nouveau fichier est sain");
    }
}

#[test]
fn les_reglages_de_la_0_1_sont_repris() {
    let provisoire = DossierProvisoire::new("migration");
    let dossier = provisoire.donnees();
    let anciens = r#"{
        "micro": "wasapi:abc", "voix": "demon", "actif": false, "vol_sons": 0.4,
        "mes_voix": [{ "id": "v-1", "nom": "Ma voix", "desc": "", "cat": "Mes voix",
                       "icone": "ghost", "p": { "hauteur": -5.0, "reverb": 0.3 } }],
        "retouches": { "demon": { "hauteur": -7.0, "timbre": -4.0 }, "disparue": {} },
        "sons": [{ "id": "u-1", "nom": "Klaxon", "fichier": "u-1.mp3" }],
        "touches": [["Muet", { "vk": 116 }], [{ "Voix": "demon" }, { "vk": 117, "ctrl": true }]],
        "reglage_d_un_autre_temps": 12
    }"#;
    std::fs::write(dossier.reglages(), anciens).unwrap();
    let etat = Etat::nouveau(dossier.clone());
    {
        let reglages = etat.r();
        assert_eq!(reglages.micro, "wasapi:abc");
        assert!(!reglages.actif);
        assert_eq!(reglages.vol_sons, 0.4);
        assert_eq!(reglages.vol_ecoute, 0.8, "valeur par défaut");
        assert_eq!(reglages.sons[0].nom, "Klaxon");
        assert_eq!(reglages.touches.len(), 2);
        let noms: Vec<_> = reglages.mes_voix.iter().map(|voix| &voix.nom).collect();
        assert_eq!(noms.len(), 2, "{noms:?}");
        assert_eq!(noms[0], "Ma voix");
        assert!(noms[1].ends_with("(avant 0.3)"));
        assert!(!reglages.mes_voix[0].recette.noeuds.is_empty());
    }
    // La reprise n'a lieu qu'une fois.
    etat.ecrire();
    assert_eq!(Etat::nouveau(dossier).r().mes_voix.len(), 2);
}

#[test]
fn un_volume_absurde_est_ramene_dans_ses_bornes() {
    let provisoire = DossierProvisoire::new("bornes");
    let dossier = provisoire.donnees();
    let json = r#"{ "vol_micro": 5000.0, "porte_db": 40.0, "vol_son": { "s-gong": -3.0 } }"#;
    std::fs::write(dossier.reglages(), json).unwrap();
    let (reglages, abimes) = Reglages::lire(&dossier, &[]);
    assert!(!abimes);
    assert_eq!(reglages.vol_micro, 3.0);
    assert_eq!(reglages.porte_db, -20.0);
    assert_eq!(reglages.vol_son["s-gong"], 0.0);
}

#[test]
fn la_phrase_temoin_suit_la_voix_choisie_et_survit_a_la_fermeture() {
    let mut banc = Banc::new("temoin");
    banc.etat.enregistrer_phrase();
    banc.passer(&note(200.0, 0.3, 1.0));
    assert_eq!(banc.etat.etape_phrase(), EtapePhrase::Enregistre);
    banc.etat.ordre(Ordre::FinEnregistrer);
    banc.se_taire(0.01);
    banc.etat.ranger_phrase();
    assert!(niveau(&banc.se_taire(0.5)) > 0.02, "elle se fait entendre");

    banc.etat.essayer("demon");
    banc.se_taire(0.1);
    assert_eq!(banc.etat.etape_phrase(), EtapePhrase::Joue);
    assert!(banc.etat.dossier.phrase().exists());
    let relue = Etat::nouveau(banc.etat.dossier.clone());
    assert!(relue.lire(&relue.phrase).is_some());

    banc.etat.effacer_phrase();
    banc.se_taire(0.1);
    assert_eq!(banc.etat.etape_phrase(), EtapePhrase::Repos);
    assert!(!banc.etat.dossier.phrase().exists());
}

#[test]
fn un_enregistrement_silencieux_est_refuse_et_garde_l_ancienne_phrase() {
    let mut banc = Banc::new("silence");
    let ancienne = Arc::new(note(200.0, 0.3, 1.0));
    *verrou(&banc.etat.phrase) = Some(ancienne.clone());
    banc.etat.enregistrer_phrase();
    banc.se_taire(1.0);
    banc.etat.ordre(Ordre::FinEnregistrer);
    banc.se_taire(0.01);
    banc.etat.ranger_phrase();
    assert!(banc.message().contains("rien entendu"));
    assert_eq!(banc.etat.lire(&banc.etat.phrase), Some(ancienne));
    assert_eq!(banc.etat.etape_phrase(), EtapePhrase::Repos);
}

#[test]
fn sans_micro_on_explique_pourquoi_rien_ne_s_enregistre() {
    let banc = Banc::new("sans-micro");
    verrou(&banc.etat.audio).marche = false;
    banc.etat.enregistrer_phrase();
    assert!(banc.message().contains("micro"));
}

#[test]
fn un_clic_sur_un_son_en_boucle_l_arrete() {
    let mut banc = Banc::new("boucle");
    let jouent = |banc: &Banc| verrou(&banc.etat.partage.jouent).len();
    verrou(&banc.etat.banque).insert("l-pluie".into(), Arc::new(vec![0.1; 4800]));
    banc.etat.jouer("l-pluie");
    banc.se_taire(1.0);
    assert_eq!(jouent(&banc), 1);
    banc.etat.jouer("l-pluie");
    banc.se_taire(0.3);
    assert_eq!(jouent(&banc), 0);
    banc.etat.jouer("inconnu");
    assert!(banc.message().contains("pas encore chargé"));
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
fn supprimer_une_voix_ne_change_pas_celle_en_cours() {
    let banc = Banc::new("voix");
    let etat = &banc.etat;
    etat.ajouter_voix(Voix::default());
    let mienne = etat.courante().id;
    etat.choisir("demon");
    etat.supprimer_voix(&mienne);
    assert_eq!(etat.courante().id, "demon");
    etat.ajouter_voix(Voix::default());
    etat.supprimer_voix(&etat.courante().id);
    assert_eq!(etat.courante().id, reglages::VOIX_DE_DEPART);
    assert!(etat.r().mes_voix.is_empty());
}

#[test]
fn retablir_rend_la_voix_livree() {
    let banc = Banc::new("retablir");
    let etat = &banc.etat;
    etat.choisir("demon");
    let livree = etat.courante().recette;
    let mut changee = livree.clone();
    changee.gain += 3.0;
    etat.retoucher(changee.clone());
    assert_eq!(etat.courante().recette, changee);
    etat.retablir();
    assert_eq!(etat.courante().recette, livree);
    // Revenir à la main au réglage d'origine n'est pas une retouche.
    etat.retoucher(changee);
    etat.retoucher(livree);
    assert!(etat.r().reglees.is_empty());
}

#[test]
fn un_reglage_survit_a_un_redemarrage_sans_mise_a_jour() {
    let provisoire = DossierProvisoire::new("reglage-garde");
    let dossier = provisoire.donnees();
    let etat = Etat::nouveau(dossier.clone());
    let ids: Vec<String> = etat.livrees.iter().map(|voix| voix.id.clone()).collect();
    for id in &ids {
        etat.choisir(id);
        let mut changee = etat.courante().recette;
        changee.gain += 1.0;
        etat.retoucher(changee);
    }
    etat.ecrire();
    let apres = Etat::nouveau(dossier);
    assert_eq!(apres.r().reglees.len(), ids.len());
    assert!(apres.r().mes_voix.is_empty());
}

#[test]
fn une_voix_refaite_s_entend_meme_si_on_avait_modifie_l_ancienne() {
    let provisoire = DossierProvisoire::new("voix-refaite");
    let dossier = provisoire.donnees();
    // « fauve » vient d'une version qui ne notait pas l'original, « demon » d'un original dépassé.
    let anciens = r#"{ "voix": "fauve",
        "reglees": { "fauve": { "n": [{ "m": "gnome" }] }, "demon": { "n": [{ "m": "ogre" }] } },
        "d_origine": { "demon": { "n": [{ "m": "geant" }] } } }"#;
    std::fs::write(dossier.reglages(), anciens).unwrap();
    let etat = Etat::nouveau(dossier.clone());
    let livree = etat.livrees.iter().find(|voix| voix.id == "fauve").unwrap();
    assert_eq!(etat.courante().recette, livree.recette);
    let noms = |etat: &Etat| {
        let reglages = etat.r();
        let mut noms: Vec<_> = reglages.mes_voix.iter().map(|v| v.nom.clone()).collect();
        noms.sort();
        noms
    };
    assert_eq!(
        noms(&etat),
        ["Démon (mon réglage)", "Homme-fauve (mon réglage)"]
    );
    // Le rangement n'a lieu qu'une fois.
    etat.ecrire();
    assert_eq!(noms(&Etat::nouveau(dossier)).len(), 2);
}

#[test]
fn la_voix_au_hasard_change_toujours() {
    let banc = Banc::new("hasard");
    for _ in 0..20 {
        let avant = banc.etat.courante().id;
        banc.etat.faire(&Action::Hasard, true);
        assert_ne!(banc.etat.courante().id, avant);
    }
}

#[test]
fn un_raccourci_se_donne_en_appuyant_sur_la_touche() {
    let banc = Banc::new("capture");
    let etat = &banc.etat;
    let donner = |action: Action, vk: u16| {
        *verrou(&etat.capture) = Some(action);
        etat.touche(touche(vk, false), true);
    };
    donner(Action::Muet, F5);
    assert_eq!(etat.raccourci(&Action::Muet), Some(touche(F5, false)));
    assert!(!etat.partage.muet.load(Relaxed), "donner n'est pas appuyer");
    donner(Action::Ecouter, F5);
    assert_eq!(etat.raccourci(&Action::Muet), None, "touche reprise");
    donner(Action::Ecouter, ECHAP);
    assert_eq!(etat.raccourci(&Action::Ecouter), None);
}

#[test]
fn maintenir_ne_s_arrete_qu_avec_sa_propre_touche() {
    let banc = Banc::new("maintien");
    let etat = &banc.etat;
    etat.r().actif = false;
    let voix = Action::Voix("demon".into());
    etat.r().touches = vec![
        (Action::Maintenir, touche(F5, false)),
        (voix, touche(F5, true)),
    ];
    etat.touche(touche(F5, false), true);
    assert!(etat.r().actif);
    // On clique dans un champ de texte sans lâcher la touche : elle compte encore.
    etat.saisie.store(true, Relaxed);
    etat.touche(touche(F5, false), false);
    etat.saisie.store(false, Relaxed);
    assert!(!etat.r().actif);

    // Ctrl + F5 choisit une voix : relâcher F5 ne doit pas la couper.
    etat.touche(touche(F5, true), true);
    etat.touche(touche(F5, false), false);
    assert_eq!(etat.courante().id, "demon");
    assert!(etat.r().actif);
}

#[test]
fn en_ecrivant_dans_un_champ_les_raccourcis_se_taisent() {
    let banc = Banc::new("saisie");
    banc.etat.r().touches = vec![(Action::Muet, touche(0x41, false))];
    banc.etat.saisie.store(true, Relaxed);
    banc.etat.touche(touche(0x41, false), true);
    assert!(!banc.etat.partage.muet.load(Relaxed));
}

#[test]
fn le_catalogue_inaccessible_laisse_les_voix_de_la_communaute() {
    let banc = Banc::new("communaute");
    let etat = &banc.etat;
    let mut fiche = catalogue::Fiche::de(&etat.livrees[0], catalogue::Categorie::Creatures);
    fiche.id = "ogre-de-bob".into();
    let json = serde_json::to_vec(&[fiche]).unwrap();
    assert!(etat.actualiser_communaute(&FausseSource::avec("catalogue.json", &json)));
    etat.choisir("c-ogre-de-bob");
    assert_eq!(etat.courante().id, "c-ogre-de-bob");
    assert!(!etat.actualiser_communaute(&FausseSource::coupee()));
    assert_eq!(etat.courante().id, "c-ogre-de-bob");
}

#[test]
fn les_cartes_son_s_ouvrent_puis_se_rouvrent_a_la_demande() {
    let provisoire = DossierProvisoire::new("cartes");
    let etat = Etat::nouveau(provisoire.donnees());
    let mut gardien = cartes::Gardien::default();
    let attendre_du_son = || {
        let limite = Instant::now() + Duration::from_secs(10);
        while etat.partage.recus.swap(0, Relaxed) == 0 {
            assert!(Instant::now() < limite, "le fil audio ne tourne pas");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    gardien.passer(&etat);
    let audio = etat.lire(&etat.audio);
    assert!(audio.marche && audio.cable);
    assert_eq!(audio.erreur, None);
    attendre_du_son();
    etat.relancer.store(true, Relaxed);
    gardien.passer(&etat);
    assert!(verrou(&etat.audio).marche);
    attendre_du_son();
}
