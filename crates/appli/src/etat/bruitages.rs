//! La table de bruitages : sons livrés et sons ajoutés par la personne.
use super::{
    Etat, nouvel_id,
    reglages::{Action, Son},
};
use crate::{
    coeur::{Ordre, verrou},
    sons,
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

const NOM_MAX: usize = 28;

/// Les ambiances (`l-`) tournent en boucle d'office ; les réglages notent les exceptions.
fn en_boucle(id: &str, inverses: &[String]) -> bool {
    id.starts_with("l-") != inverses.iter().any(|inverse| inverse == id)
}

impl Etat {
    /// Prépare tous les sons au démarrage, pour qu'ils partent au premier clic.
    pub(super) fn charger_sons(&self) {
        for livre in sons::LIVRES {
            let son = Arc::new(sons::fabriquer(livre.id));
            verrou(&self.banque).insert(livre.id.into(), son);
        }
        let ajoutes = self.r().sons.clone();
        for ajoute in ajoutes {
            if let Ok(son) = sons::charger(&self.dossier.son(&ajoute.fichier)) {
                verrou(&self.banque).insert(ajoute.id, Arc::new(son));
            }
        }
        self.repeindre();
    }

    /// Joue un son. Un son en boucle qui tourne déjà s'arrête.
    pub fn jouer(&self, id: &str) {
        let pret = verrou(&self.banque).get(id).cloned();
        let livre = || sons::LIVRES.iter().any(|livre| livre.id == id);
        let Some(son) = pret.or_else(|| livre().then(|| Arc::new(sons::fabriquer(id)))) else {
            self.dire("Ce son n'est pas encore chargé");
            return;
        };
        let (volume, boucle) = {
            let reglages = self.r();
            (
                reglages.vol_son.get(id).copied().unwrap_or(1.0),
                en_boucle(id, &reglages.boucles),
            )
        };
        let tourne = verrou(&self.partage.jouent)
            .iter()
            .any(|(nom, _)| nom == id);
        self.ordre(if boucle && tourne {
            Ordre::Arreter(Some(id.into()))
        } else {
            Ordre::Jouer {
                id: id.into(),
                son,
                volume,
                boucle,
            }
        });
    }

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
        verrou(&self.banque).insert(id.clone(), Arc::new(son));
        self.r().sons.push(Son { id, nom, fichier });
        Ok(())
    }

    pub fn supprimer_son(&self, id: &str) {
        self.ordre(Ordre::Arreter(Some(id.into())));
        let retire = {
            let mut reglages = self.r();
            reglages.vol_son.remove(id);
            reglages.boucles.retain(|boucle| boucle != id);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_ambiances_tournent_en_boucle_sauf_si_on_l_a_enleve() {
        assert!(en_boucle("l-pluie", &[]));
        assert!(!en_boucle("s-gong", &[]));
        assert!(!en_boucle("l-pluie", &["l-pluie".into()]));
        assert!(en_boucle("s-gong", &["s-gong".into()]));
    }
}
