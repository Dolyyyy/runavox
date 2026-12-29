//! Les bruitages de la personne : fichiers ajoutés et sons enregistrés au micro.
use super::{
    Etat, nouvel_id,
    reglages::{Action, Son},
};
use crate::{
    coeur::{Ordre, PRISE_MAX, Source, verrou},
    phrase, sons,
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, atomic::Ordering::Relaxed},
};

pub const NOM_MAX: usize = 28;
/// En dessous de cette crête, le micro n'a rien entendu.
const SILENCE: f32 = 0.002;
/// Crête d'un enregistrement gardé : un micro faible perdrait du détail dans le fichier.
const CRETE: f32 = 0.9;

impl Etat {
    pub fn ajouter_sons(self: &Arc<Self>, fichiers: Vec<PathBuf>) {
        let etat = self.clone();
        std::thread::spawn(move || {
            let mut ajoutes = 0;
            for fichier in fichiers {
                match etat.ajouter_son(&fichier) {
                    Ok(()) => ajoutes += 1,
                    Err(erreur) => etat.dire(erreur),
                }
            }
            if ajoutes > 0 {
                etat.sauver();
                etat.dire(match ajoutes {
                    1 => "Son ajouté".to_string(),
                    _ => format!("{ajoutes} sons ajoutés"),
                });
            }
        });
    }

    fn ajouter_son(&self, source: &Path) -> Result<(), String> {
        let nom: String = source
            .file_stem()
            .map(|nom| nom.to_string_lossy().chars().take(NOM_MAX).collect())
            .unwrap_or_default();
        let son = sons::charger(source).map_err(|erreur| format!("{nom} : {erreur}"))?;
        let id = nouvel_id("u");
        let extension = source.extension().and_then(|e| e.to_str()).unwrap_or("son");
        let fichier = format!("{id}.{extension}");
        std::fs::copy(source, self.dossier.son(&fichier))
            .map_err(|_| format!("{nom} : impossible de copier ce son"))?;
        self.ranger_son(id, nom, fichier, son);
        Ok(())
    }

    fn ranger_son(&self, id: String, nom: String, fichier: String, son: Vec<f32>) {
        verrou(&self.banque).insert(id.clone(), Arc::new(son));
        let ajoute = Son {
            id,
            nom,
            fichier,
            coupe: None,
        };
        self.r().sons.push(ajoute);
    }

    /// Échantillons déjà enregistrés d'un nouveau bruitage, si un enregistrement tourne.
    pub fn prise_en_cours(&self) -> Option<usize> {
        let position = self.partage.prise_position.load(Relaxed) as usize;
        (position > 0).then_some(position)
    }

    pub fn enregistrer_bruitage(&self) {
        if !verrou(&self.audio).marche {
            self.dire("Aucun micro ouvert : regarde dans les réglages");
            return;
        }
        let source = if self.r().prise_transformee {
            Source::VoixTransformee
        } else {
            Source::Micro
        };
        // Un bruitage qui joue encore se retrouverait dans le micro.
        self.ordre(Ordre::ToutArreter);
        let reserve = Vec::with_capacity(PRISE_MAX.echantillons() as usize);
        self.ordre(Ordre::EnregistrerBruitage(source, reserve));
    }

    /// Range le bruitage que le fil audio vient de finir d'enregistrer, et propose de le retoucher.
    pub(super) fn ranger_prise(&self) {
        let Some(mut prise) = verrou(&self.partage.prise_faite).take() else {
            return;
        };
        if std::mem::take(&mut *verrou(&self.prise_jetee)) {
            return;
        }
        let crete = prise.iter().fold(0f32, |max, x| max.max(x.abs()));
        if crete < SILENCE {
            self.dire("Je n'ai rien entendu : vérifie ton micro et recommence");
            return;
        }
        prise.iter_mut().for_each(|x| *x *= CRETE / crete);
        let id = nouvel_id("u");
        let fichier = format!("{id}.wav");
        let chemin = self.dossier.son(&fichier);
        let garde = phrase::ecrire(&chemin, &prise)
            .ok()
            .and_then(|()| sons::charger(&chemin).ok());
        let Some(son) = garde else {
            self.dire("Impossible de garder ce bruitage sur ton PC");
            return;
        };
        let nom = self.nom_libre();
        self.ranger_son(id.clone(), nom, fichier, son);
        self.sauver();
        *verrou(&self.son_a_regler) = Some(id);
        self.repeindre();
    }

    /// Arrête l'enregistrement sans rien garder.
    pub fn jeter_prise(&self) {
        if self.prise_en_cours().is_some() {
            *verrou(&self.prise_jetee) = true;
            self.ordre(Ordre::FinBruitage);
        }
    }

    fn nom_libre(&self) -> String {
        let reglages = self.r();
        let pris = |nom: &String| reglages.sons.iter().any(|son| son.nom == *nom);
        (1..)
            .map(|numero| format!("Mon bruitage {numero}"))
            .find(|nom| !pris(nom))
            .unwrap_or_default()
    }

    /// Change le nom d'un son ajouté, et la partie qu'on en garde, en secondes.
    pub fn modifier_son(&self, id: &str, nom: &str, coupe: Option<(f32, f32)>) {
        if let Some(son) = self.r().sons.iter_mut().find(|son| son.id == id) {
            if !nom.trim().is_empty() {
                son.nom = nom.trim().into();
            }
            son.coupe = coupe;
        }
        self.sauver();
    }

    pub fn supprimer_son(&self, id: &str) {
        self.arreter_son(id);
        let retire = {
            let mut reglages = self.r();
            reglages.vol_son.remove(id);
            reglages.boucles.retain(|boucle| boucle != id);
            reglages.favoris_sons.retain(|favori| favori != id);
            reglages
                .touches
                .retain(|(action, _)| *action != Action::Son(id.into()));
            let rang = reglages.sons.iter().position(|son| son.id == id);
            rang.map(|rang| reglages.sons.remove(rang))
        };
        if let Some(son) = retire {
            let _ = std::fs::remove_file(self.dossier.son(&son.fichier));
        }
        verrou(&self.banque).remove(id);
        self.sauver();
    }
}
