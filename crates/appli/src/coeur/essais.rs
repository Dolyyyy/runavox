//! Le fil audio essayé sans carte son : on lui donne un micro et on regarde ce qui sort.
use super::*;
use crate::{
    effets::Chaine,
    essais::{appels_pendant, niveau, note, plus_grand_saut},
    phrase::{DUREE_MAX, Etape, Lecture},
};
use runavox_moteur::unites::{Decibels, FREQUENCE, Part};

const BLOC: usize = 480;
const SECONDE: usize = FREQUENCE as usize;
/// Une note de 200 Hz à 0,3 ne bouge jamais plus que ça d'un échantillon à l'autre.
const PENTE: f32 = std::f32::consts::TAU * 200.0 / FREQUENCE * 0.3;

struct Banc {
    coeur: Coeur,
    commande: Commande,
    partage: Arc<Partage>,
}

struct Rendu {
    jeu: Vec<f32>,
    casque: Vec<f32>,
}

impl Banc {
    /// Tous les volumes à 1, sans anti-bruit, ni porte, ni mise à niveau : ce qui entre ressort tel quel.
    fn new() -> Self {
        let partage = Partage::new();
        partage.anti_bruit.store(false, Relaxed);
        partage.regler_porte(Decibels(-80.0));
        partage.regler_volumes(Volumes {
            micro: Part(1.0),
            casque: Part(1.0),
            bruitages: Part(1.0),
        });
        let (commande, reception) = liaison();
        Self {
            coeur: Coeur::new(reception, partage.clone(), &Recette::default()),
            commande,
            partage,
        }
    }

    fn passer(&mut self, micro: &[f32]) -> Rendu {
        let mut rendu = Rendu {
            jeu: vec![0.0; micro.len()],
            casque: vec![0.0; micro.len()],
        };
        for ((micro, jeu), casque) in micro
            .chunks(BLOC)
            .zip(rendu.jeu.chunks_mut(BLOC))
            .zip(rendu.casque.chunks_mut(BLOC))
        {
            self.coeur.traiter(micro, jeu, casque);
        }
        rendu
    }

    /// Une note de 200 Hz, à la suite de la précédente.
    fn parler(&mut self, secondes: f32) -> Rendu {
        self.passer(&note(200.0, 0.3, secondes))
    }

    fn se_taire(&mut self, secondes: f32) -> Rendu {
        self.passer(&vec![0.0; (secondes * FREQUENCE) as usize])
    }

    fn etape(&self) -> Etape {
        Etape::depuis(self.partage.phrase_etape.load(Relaxed))
    }
}

fn volume(decibels: f32) -> Recette {
    Recette {
        gain: decibels,
        ..Default::default()
    }
}
fn chaine(recette: &Recette) -> Box<Chaine> {
    Box::new(Chaine::new(recette))
}
fn bruitage(id: &str, longueur: usize, boucle: bool) -> Ordre {
    Ordre::Jouer {
        id: id.into(),
        son: Arc::new(vec![0.2; longueur]),
        volume: 1.0,
        boucle,
    }
}
fn temoin(recette: &Recette, boucle: bool, en_jeu: bool) -> Ordre {
    let phrase = Arc::new(note(200.0, 0.3, 0.5));
    Ordre::JouerPhrase(Box::new(Lecture::new(
        phrase,
        chaine(recette),
        boucle,
        en_jeu,
    )))
}
/// La fin d'un son, quand tout s'est stabilisé.
fn fin(son: &[f32]) -> &[f32] {
    &son[son.len() - BLOC * 5..]
}
fn proche(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.05 * b.abs().max(0.01)
}

#[test]
fn changer_de_voix_ne_fait_jamais_de_clic() {
    let mut banc = Banc::new();
    let normal = niveau(fin(&banc.parler(0.5).jeu));
    let mut sorti = vec![];
    // Dix voix en un quart de seconde, bien plus vite que les fondus.
    for tour in 0..10 {
        let recette = volume(if tour % 2 == 0 { -12.0 } else { 0.0 });
        banc.commande.envoyer(Ordre::Voix(chaine(&recette)));
        sorti.extend(banc.parler(0.025).jeu);
    }
    banc.commande.envoyer(Ordre::Voix(chaine(&volume(-6.0))));
    sorti.extend(banc.parler(0.5).jeu);
    let saut = plus_grand_saut(&sorti);
    assert!(saut < PENTE * 1.3, "saut de {saut}, attendu {PENTE}");
    assert!(
        proche(niveau(fin(&sorti)), normal * Decibels(-6.0).gain()),
        "la dernière voix demandée doit gagner"
    );
}

#[test]
fn un_reglage_s_entend_en_direct_et_sans_clic() {
    let mut banc = Banc::new();
    let normal = niveau(fin(&banc.parler(0.5).jeu));
    banc.commande.envoyer(Ordre::Regler(volume(-12.0)));
    let rendu = banc.parler(0.5);
    assert!(proche(
        niveau(fin(&rendu.jeu)),
        normal * Decibels(-12.0).gain()
    ));
    assert!(plus_grand_saut(&rendu.jeu) < PENTE * 1.3);
}

#[test]
fn un_reglage_pendant_un_changement_vise_la_derniere_voix() {
    let mut banc = Banc::new();
    let normal = niveau(fin(&banc.parler(0.5).jeu));
    banc.commande.envoyer(Ordre::Voix(chaine(&volume(0.0))));
    banc.commande.envoyer(Ordre::Voix(chaine(&volume(0.0))));
    banc.commande.envoyer(Ordre::Regler(volume(-12.0)));
    let rendu = banc.parler(0.5);
    assert!(proche(
        niveau(fin(&rendu.jeu)),
        normal * Decibels(-12.0).gain()
    ));
}

#[test]
fn les_interrupteurs_et_les_volumes_glissent() {
    let mut banc = Banc::new();
    banc.partage.ecoute.store(true, Relaxed);
    let mut sorti = banc.parler(0.5).casque.split_off(SECONDE / 4);
    for tour in 0..8 {
        banc.partage.actif.fetch_xor(true, Relaxed);
        banc.partage.anti_bruit.fetch_xor(tour % 4 == 0, Relaxed);
        banc.partage.regler_volumes(Volumes {
            micro: Part(if tour % 2 == 0 { 0.5 } else { 1.0 }),
            casque: Part(if tour % 3 == 0 { 0.2 } else { 1.0 }),
            bruitages: Part(1.0),
        });
        sorti.extend(banc.parler(0.1).casque);
    }
    let saut = plus_grand_saut(&sorti);
    assert!(saut < PENTE * 1.5, "saut de {saut}, attendu {PENTE}");
}

#[test]
fn un_bruitage_en_boucle_tourne_jusqu_a_ce_qu_on_l_arrete() {
    let mut banc = Banc::new();
    banc.commande.envoyer(bruitage("vent", 1000, true));
    let rendu = banc.se_taire(1.0);
    assert!(proche(niveau(fin(&rendu.jeu)), 0.2));
    assert_eq!(verrou(&banc.partage.jouent)[0].0, "vent");

    banc.commande.envoyer(Ordre::Volume {
        id: "vent".into(),
        volume: 0.5,
    });
    let plus_bas = banc.se_taire(0.5);
    assert!(proche(niveau(fin(&plus_bas.jeu)), 0.1));

    banc.commande.envoyer(Ordre::Arreter(Some("vent".into())));
    let mut arret = plus_bas.jeu[plus_bas.jeu.len() - 1..].to_vec();
    arret.extend(banc.se_taire(0.5).jeu);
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
    let (nom, avancement) = verrou(&banc.partage.jouent)[0].clone();
    assert_eq!(nom, "gong");
    assert!(proche(avancement, 0.5), "{avancement}");
    banc.se_taire(0.06);
    assert!(verrou(&banc.partage.jouent).is_empty());
}

#[test]
fn les_bruitages_peuvent_rester_dans_le_casque() {
    let mut banc = Banc::new();
    banc.partage.sons_micro.store(false, Relaxed);
    banc.se_taire(0.1);
    banc.commande.envoyer(bruitage("vent", 1000, true));
    banc.se_taire(0.1);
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
    assert_eq!(verrou(&banc.partage.jouent).len(), bruitages::LECTURES_MAX);
    banc.commande.envoyer(Ordre::Arreter(None));
    assert_eq!(niveau(fin(&banc.se_taire(0.3).jeu)), 0.0);
}

#[test]
fn micro_muet_coupe_la_voix_mais_pas_les_bruitages() {
    let mut banc = Banc::new();
    banc.partage.ecoute.store(true, Relaxed);
    banc.partage.muet.store(true, Relaxed);
    let rendu = banc.parler(0.5);
    assert!(niveau(fin(&rendu.jeu)) < 1e-4);
    assert!(niveau(fin(&rendu.casque)) < 1e-4);
    banc.commande.envoyer(bruitage("vent", 1000, true));
    assert!(proche(niveau(fin(&banc.parler(0.2).jeu)), 0.2));
}

#[test]
fn s_ecouter_ne_change_rien_a_ce_que_le_jeu_entend() {
    let (mut seul, mut ecoute) = (Banc::new(), Banc::new());
    ecoute.partage.ecoute.store(true, Relaxed);
    let (sans, avec) = (seul.parler(0.5), ecoute.parler(0.5));
    assert_eq!(sans.jeu, avec.jeu);
    assert_eq!(niveau(&sans.casque), 0.0);
    assert!(proche(niveau(fin(&avec.casque)), niveau(fin(&avec.jeu))));
}

#[test]
fn sans_transformation_le_jeu_recoit_la_voix_nue() {
    let mut banc = Banc::new();
    let nue = niveau(fin(&banc.parler(0.5).jeu));
    banc.commande.envoyer(Ordre::Voix(chaine(&volume(-20.0))));
    assert!(niveau(fin(&banc.parler(0.5).jeu)) < nue * 0.2);
    banc.partage.actif.store(false, Relaxed);
    assert!(proche(niveau(fin(&banc.parler(0.5).jeu)), nue));
}

#[test]
fn un_micro_qui_deraille_ne_rend_pas_muet() {
    let mut banc = Banc::new();
    banc.partage.anti_bruit.store(true, Relaxed);
    let casse = banc.passer(&[f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.1].repeat(BLOC));
    assert!(casse.jeu.iter().chain(&casse.casque).all(|x| x.is_finite()));
    banc.partage.anti_bruit.store(false, Relaxed);
    let ensuite = banc.parler(1.0);
    assert!(niveau(fin(&ensuite.jeu)) > 0.1);
}

#[test]
fn la_phrase_temoin_s_enregistre_telle_que_dite() {
    let mut banc = Banc::new();
    banc.commande.envoyer(Ordre::Voix(chaine(&volume(-20.0))));
    banc.commande
        .envoyer(Ordre::Enregistrer(Vec::with_capacity(DUREE_MAX)));
    banc.parler(0.5);
    assert_eq!(banc.etape(), Etape::Enregistre);
    assert_eq!(
        banc.partage.phrase_position.load(Relaxed) as usize,
        SECONDE / 2
    );
    banc.commande.envoyer(Ordre::FinEnregistrer);
    // L'appli lit la phrase d'avant juste à ce moment : la nouvelle ne doit pas se perdre.
    let occupe = banc.partage.clone();
    let lecture = verrou(&occupe.phrase_dite);
    banc.se_taire(0.01);
    drop(lecture);
    banc.se_taire(0.01);
    assert_eq!(banc.etape(), Etape::Repos);
    let phrase = verrou(&banc.partage.phrase_dite).take().unwrap();
    assert_eq!(phrase.len(), SECONDE / 2);
    assert!(proche(niveau(fin(&phrase)), 0.3 / 2f32.sqrt()), "voix nue");
}

#[test]
fn l_enregistrement_s_arrete_tout_seul_a_trente_secondes() {
    let mut banc = Banc::new();
    banc.commande
        .envoyer(Ordre::Enregistrer(Vec::with_capacity(DUREE_MAX)));
    banc.parler(31.0);
    assert_eq!(banc.etape(), Etape::Repos);
    let phrase = verrou(&banc.partage.phrase_dite).take().unwrap();
    assert_eq!(phrase.len(), SECONDE * 30);
}

#[test]
fn la_phrase_se_rejoue_dans_chaque_voix_et_reste_dans_le_casque() {
    let mut banc = Banc::new();
    let mut entendue = |recette: &Recette| {
        banc.commande.envoyer(temoin(recette, false, false));
        let rendu = banc.se_taire(0.4);
        assert_eq!(banc.etape(), Etape::Joue);
        assert_eq!(niveau(&rendu.jeu), 0.0, "rien ne part au jeu");
        niveau(fin(&rendu.casque))
    };
    let normale = entendue(&volume(0.0));
    let basse = entendue(&volume(-12.0));
    assert!(normale > 0.1);
    assert!(proche(basse, normale * Decibels(-12.0).gain()));
}

#[test]
fn la_phrase_peut_aussi_partir_au_jeu() {
    let mut banc = Banc::new();
    banc.commande.envoyer(temoin(&volume(0.0), false, true));
    let rendu = banc.se_taire(0.4);
    assert!(niveau(fin(&rendu.jeu)) > 0.1);
    assert!(niveau(fin(&rendu.casque)) > 0.1);
}

#[test]
fn la_phrase_s_arrete_seule_ou_tourne_en_boucle_jusqu_a_la_coupure() {
    let mut banc = Banc::new();
    banc.commande.envoyer(temoin(&volume(0.0), false, false));
    banc.se_taire(4.0);
    assert_eq!(banc.etape(), Etape::Repos);

    banc.commande.envoyer(temoin(&volume(0.0), true, false));
    banc.se_taire(4.2);
    assert_eq!(banc.etape(), Etape::Joue);
    assert!(niveau(fin(&banc.se_taire(0.1).casque)) > 0.1);
    banc.commande.envoyer(Ordre::CouperPhrase);
    let coupure = banc.se_taire(0.1);
    assert_eq!(banc.etape(), Etape::Repos);
    assert!(plus_grand_saut(&coupure.casque) < PENTE * 1.3);
    assert!(niveau(fin(&coupure.casque)) < 1e-4);
}

#[test]
fn regler_la_voix_regle_aussi_la_phrase_en_cours() {
    let mut banc = Banc::new();
    banc.commande.envoyer(temoin(&volume(0.0), false, false));
    let avant = niveau(fin(&banc.se_taire(0.2).casque));
    banc.commande.envoyer(Ordre::Regler(volume(-12.0)));
    let apres = niveau(fin(&banc.se_taire(0.2).casque));
    assert!(proche(apres, avant * Decibels(-12.0).gain()));
}

#[test]
fn un_nouveau_fil_audio_efface_ce_que_l_ancien_affichait() {
    let mut banc = Banc::new();
    banc.commande.envoyer(bruitage("vent", 1000, true));
    banc.commande
        .envoyer(Ordre::Enregistrer(Vec::with_capacity(DUREE_MAX)));
    banc.parler(0.1);
    assert_eq!(banc.etape(), Etape::Enregistre);
    let (_commande, reception) = liaison();
    let _neuf = Coeur::new(reception, banc.partage.clone(), &Recette::default());
    assert_eq!(banc.etape(), Etape::Repos);
    assert!(verrou(&banc.partage.jouent).is_empty());
}

/// La règle d'or du fil audio : ni allouer ni libérer, même quand tout change en même temps.
#[test]
fn le_fil_audio_ne_touche_jamais_a_la_memoire() {
    let voix = crate::voix::livrees();
    let sans_gorge = crate::noeuds::ecrite("sature | choeur | salle | echo").unwrap();
    let mut banc = Banc::new();
    banc.partage.anti_bruit.store(true, Relaxed);
    let micro = note(200.0, 0.3, 0.05);
    let mut jeu = vec![0.0; micro.len()];
    let mut casque = vec![0.0; micro.len()];
    for (tour, voix) in voix.iter().enumerate() {
        // Le moteur finit de se faire de la place pendant sa première seconde de voix.
        let mut autre = chaine(&voix.recette);
        note(200.0, 0.3, 1.0)
            .chunks_mut(BLOC)
            .for_each(|bloc| autre.traiter(bloc));
        banc.commande.envoyer(Ordre::Voix(autre));
        banc.commande.envoyer(Ordre::Regler(voix.recette.clone()));
        banc.commande.envoyer(bruitage("court", 500, false));
        banc.commande.envoyer(bruitage("long", 5000, true));
        banc.commande.envoyer(Ordre::Volume {
            id: "long".into(),
            volume: 0.3,
        });
        banc.commande.envoyer(Ordre::Arreter(Some("court".into())));
        banc.commande
            .envoyer(temoin(&sans_gorge, tour % 2 == 0, tour % 3 == 0));
        if tour % 5 == 0 {
            let reserve = Vec::with_capacity(DUREE_MAX);
            banc.commande.envoyer(Ordre::Enregistrer(reserve));
            banc.commande.envoyer(Ordre::FinEnregistrer);
        }
        let appels = appels_pendant(|| banc.coeur.traiter(&micro, &mut jeu, &mut casque));
        assert_eq!(appels, 0, "voix {}", voix.id);
    }
}

/// Une vraie voix, car c'est l'anti-bruit qui reconnaît la parole : une simple note n'en est pas.
#[test]
fn un_micro_faible_arrive_aussi_fort_qu_un_bon_micro() {
    let extrait = concat!(env!("CARGO_MANIFEST_DIR"), "/../moteur/essais/homme.ogg");
    let voix = runavox_moteur::sons::lire(std::path::Path::new(extrait)).unwrap();
    let arrive = |baisse: Decibels, remonter: bool| {
        let mut banc = Banc::new();
        banc.partage.anti_bruit.store(true, Relaxed);
        banc.partage.volume_auto.store(remonter, Relaxed);
        let faible: Vec<f32> = voix.iter().map(|x| x * baisse.gain()).collect();
        // Une première écoute pour prendre la mesure, une seconde pour juger.
        banc.passer(&faible);
        Decibels::depuis_gain(niveau(&banc.passer(&faible).jeu)).0
    };
    let normal = arrive(Decibels(0.0), true);
    let faible = arrive(Decibels(-15.0), true);
    assert!((normal - faible).abs() < 4.0, "{normal} dB et {faible} dB");
    assert!(arrive(Decibels(-15.0), false) < normal - 12.0);
}

#[test]
fn les_jauges_retombent_a_la_meme_vitesse_quels_que_soient_les_paquets() {
    let apres_un_silence = |paquet: usize| {
        let mut banc = Banc::new();
        banc.parler(0.5);
        let avant = Decibels::depuis_gain(banc.partage.niv_e()).0;
        for bloc in vec![0.0; SECONDE / 2].chunks(paquet) {
            let (mut jeu, mut casque) = (vec![0.0; bloc.len()], vec![0.0; bloc.len()]);
            banc.coeur.traiter(bloc, &mut jeu, &mut casque);
        }
        avant - Decibels::depuis_gain(banc.partage.niv_e()).0
    };
    for paquet in [128, 480, 960] {
        let chute = apres_un_silence(paquet);
        assert!((chute - 20.0).abs() < 1.0, "{chute} dB par {paquet}");
    }
}
