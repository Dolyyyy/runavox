//! Ce que la personne a réglé, gardé d'une fois sur l'autre dans `reglages.json`.
use super::{
    dossier::{Dossier, ecrire_d_un_coup},
    nouvel_id,
};
use crate::{
    noeuds::Recette,
    params::Params,
    touches::Touche,
    voix::{self, Voix},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, io, time::Duration};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Action {
    Transformer,
    Maintenir,
    Ecouter,
    Muet,
    StopSons,
    Hasard,
    Voix(String),
    Son(String),
}

/// Un bruitage ajouté par la personne.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Son {
    pub id: String,
    pub nom: String,
    /// Nom de la copie dans le dossier `sons`.
    pub fichier: String,
    /// Partie gardée du son, en secondes : début et fin. Rien pour le garder entier.
    #[serde(default)]
    pub coupe: Option<(f32, f32)>,
}

/// Les noms des champs sont ceux du fichier : les changer ferait perdre des réglages.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Reglages {
    /// Appareils choisis ; vide pour suivre Windows.
    pub micro: String,
    pub jeu: String,
    pub casque: String,
    /// Voix en cours.
    pub voix: String,
    pub actif: bool,
    pub ecoute: bool,
    pub anti_bruit: bool,
    /// Remonter tout seul un micro trop faible. L'anti-bruit doit être allumé.
    pub volume_auto: bool,
    pub sons_micro: bool,
    pub vol_micro: f32,
    pub vol_ecoute: f32,
    pub vol_sons: f32,
    /// En dB. Sous ce niveau, le micro se coupe.
    pub porte_db: f32,
    pub mes_voix: Vec<Voix>,
    /// Voix livrées ou de la communauté modifiées par la personne.
    pub reglees: HashMap<String, Recette>,
    /// La voix livrée telle qu'elle était quand la personne l'a modifiée.
    pub d_origine: HashMap<String, Recette>,
    /// Retouches des versions 0.1 et 0.2 : gardées une seule fois, comme voix à part.
    #[serde(skip_serializing)]
    pub retouches: HashMap<String, Params>,
    /// Note habituelle de la personne, en hertz. 0 tant qu'elle n'est pas connue.
    pub ma_note: f32,
    pub favoris: Vec<String>,
    pub favoris_sons: Vec<String>,
    pub sons: Vec<Son>,
    pub vol_son: HashMap<String, f32>,
    /// Bruitages dont la boucle est inversée par rapport à d'habitude.
    pub boucles: Vec<String>,
    /// Un bruitage lancé arrête le précédent, sauf les ambiances.
    pub un_son_a_la_fois: bool,
    /// Enregistrer ses bruitages avec la voix choisie, et non la vraie.
    pub prise_transformee: bool,
    pub touches: Vec<(Action, Touche)>,
    /// Micro et sortie de Windows avant l'arrivée du câble, pour les remettre s'il a pris leur place.
    pub avant_cable: Option<(String, String)>,
    pub maj_auto: bool,
    pub pseudo: String,
    /// Rejouer la phrase témoin dès qu'on clique sur une voix.
    pub phrase_auto: bool,
    pub phrase_boucle: bool,
    /// Faire aussi entendre la phrase témoin en jeu, comme si on la disait.
    pub phrase_en_jeu: bool,
}

impl Default for Reglages {
    fn default() -> Self {
        Self {
            micro: String::new(),
            jeu: String::new(),
            casque: String::new(),
            voix: VOIX_DE_DEPART.into(),
            actif: true,
            ecoute: false,
            anti_bruit: true,
            volume_auto: true,
            sons_micro: true,
            vol_micro: 1.0,
            vol_ecoute: 0.8,
            vol_sons: 0.7,
            porte_db: -50.0,
            mes_voix: vec![],
            reglees: HashMap::new(),
            d_origine: HashMap::new(),
            retouches: HashMap::new(),
            ma_note: 0.0,
            favoris: vec![],
            favoris_sons: vec![],
            sons: vec![],
            vol_son: HashMap::new(),
            boucles: vec![],
            un_son_a_la_fois: false,
            prise_transformee: false,
            touches: vec![],
            avant_cable: None,
            maj_auto: true,
            pseudo: String::new(),
            phrase_auto: true,
            phrase_boucle: false,
            phrase_en_jeu: false,
        }
    }
}

pub const VOIX_DE_DEPART: &str = "narrateur";

impl Reglages {
    /// Lit les réglages. Le booléen est vrai si le fichier était abîmé : il est alors mis de
    /// côté et on repart des valeurs par défaut.
    pub fn lire(dossier: &Dossier, livrees: &[Voix]) -> (Self, bool) {
        let (mut reglages, abimes) = match lire_avec_patience(dossier) {
            Err(erreur) if erreur.kind() == io::ErrorKind::NotFound => (Self::default(), false),
            Err(_) => (Self::default(), true),
            Ok(contenu) => match serde_json::from_slice(&contenu) {
                Ok(reglages) => (reglages, false),
                Err(_) => (Self::default(), true),
            },
        };
        if abimes {
            let _ = std::fs::copy(dossier.reglages(), dossier.reglages_abimes());
        }
        reglages.reprendre_retouches(livrees);
        reglages.ranger_reglees(livrees);
        reglages.borner();
        (reglages, abimes)
    }

    pub fn ecrire(&self, dossier: &Dossier) -> io::Result<()> {
        ecrire_d_un_coup(&dossier.reglages(), &serde_json::to_vec_pretty(self)?)
    }

    /// Un fichier modifié à la main ne doit pas pouvoir casser les oreilles.
    fn borner(&mut self) {
        let normaux = Self::default();
        for (valeur, defaut, max) in [
            (&mut self.vol_micro, normaux.vol_micro, 3.0),
            (&mut self.vol_ecoute, normaux.vol_ecoute, 1.5),
            (&mut self.vol_sons, normaux.vol_sons, 1.5),
        ] {
            *valeur = borne(*valeur, 0.0, max, defaut);
        }
        self.porte_db = borne(self.porte_db, -80.0, -20.0, normaux.porte_db);
        for volume in self.vol_son.values_mut() {
            *volume = borne(*volume, 0.0, 1.5, 1.0);
        }
    }

    fn reprendre_retouches(&mut self, livrees: &[Voix]) {
        let mut retouches: Vec<_> = std::mem::take(&mut self.retouches).into_iter().collect();
        retouches.sort_by(|a, b| a.0.cmp(&b.0));
        for (id, anciens) in retouches {
            let Some(voix) = livrees.iter().find(|voix| voix.id == id) else {
                continue;
            };
            self.mes_voix.push(voix::nettoyer(Voix {
                id: nouvel_id("v"),
                nom: format!("{} (avant 0.3)", voix.nom),
                recette: Recette::ancienne(&anciens),
                ..voix.clone()
            }));
        }
    }

    /// Une voix refaite par une mise à jour doit s'entendre : l'ancienne version modifiée par la
    /// personne ne la cache plus, elle devient une voix à part.
    fn ranger_reglees(&mut self, livrees: &[Voix]) {
        for voix in livrees {
            let origine = self.d_origine.get(&voix.id);
            if origine == Some(&voix.recette) {
                continue;
            }
            self.d_origine.remove(&voix.id);
            if let Some(recette) = self.reglees.remove(&voix.id) {
                self.mes_voix.push(voix::nettoyer(Voix {
                    id: nouvel_id("v"),
                    nom: format!("{} (mon réglage)", voix.nom),
                    recette,
                    ..voix.clone()
                }));
            }
        }
    }
}

fn borne(valeur: f32, min: f32, max: f32, defaut: f32) -> f32 {
    if valeur.is_finite() {
        valeur.clamp(min, max)
    } else {
        defaut
    }
}

/// Un antivirus peut tenir le fichier un instant : on insiste avant de le croire perdu.
fn lire_avec_patience(dossier: &Dossier) -> io::Result<Vec<u8>> {
    let mut essais = 5;
    loop {
        match std::fs::read(dossier.reglages()) {
            Err(erreur) if erreur.kind() != io::ErrorKind::NotFound && essais > 0 => {
                essais -= 1;
                std::thread::sleep(Duration::from_millis(100));
            }
            resultat => return resultat,
        }
    }
}
