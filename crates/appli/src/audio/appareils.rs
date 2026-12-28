//! Les cartes son du PC, et le choix de celles qu'on ouvre.

#[derive(Clone, PartialEq, Debug)]
pub struct Appareil {
    pub id: String,
    pub nom: String,
}

#[derive(Default, Clone)]
pub struct Liste {
    pub micros: Vec<Appareil>,
    pub sorties: Vec<Appareil>,
    pub micro_defaut: String,
    pub sortie_defaut: String,
}

impl Liste {
    /// Le câble virtuel : ce qu'on y joue ressort comme un micro dans le jeu.
    pub fn cable(&self) -> Option<&Appareil> {
        let cables = || {
            self.sorties
                .iter()
                .filter(|appareil| est_cable(&appareil.nom))
        };
        cables()
            .find(|appareil| contient(&appareil.nom, &["cable input"]))
            .or_else(|| cables().next())
    }
    /// L'autre entrée du même câble. VB-CABLE en a deux, « CABLE Input » et « CABLE In 16ch »,
    /// qui sortent au même endroit, mais Windows refuse d'ouvrir l'une quand un programme joue
    /// déjà dans l'autre.
    pub fn jumelle(&self, id: &str) -> Option<&Appareil> {
        let choisie = self.sorties.iter().find(|appareil| appareil.id == id)?;
        let cable = pilote(&choisie.nom)?;
        self.sorties.iter().find(|appareil| {
            appareil.id != id && est_cable(&appareil.nom) && pilote(&appareil.nom) == Some(cable)
        })
    }
    pub fn micro_normal(&self) -> String {
        normal(&self.micros, &self.micro_defaut)
    }
    pub fn casque_normal(&self) -> String {
        normal(&self.sorties, &self.sortie_defaut)
    }
}

/// Identifiants des trois cartes à ouvrir. Vide : on s'en passe.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Choix {
    pub micro: String,
    pub jeu: String,
    pub casque: String,
}

impl Choix {
    /// Ce que la personne a choisi, ou le meilleur appareil présent si elle n'a rien choisi ou si
    /// le sien n'est plus branché. VB-CABLE se met souvent par défaut à l'installation :
    /// s'écouter ou parler dedans ferait une boucle.
    pub fn parmi(liste: &Liste, voulu: &Self) -> Self {
        let present = |appareils: &[Appareil], id: &String| {
            appareils
                .iter()
                .any(|appareil| appareil.id == *id)
                .then(|| id.clone())
        };
        Self {
            micro: present(&liste.micros, &voulu.micro).unwrap_or_else(|| liste.micro_normal()),
            jeu: present(&liste.sorties, &voulu.jeu).unwrap_or_else(|| {
                liste
                    .cable()
                    .map(|cable| cable.id.clone())
                    .unwrap_or_default()
            }),
            casque: present(&liste.sorties, &voulu.casque).unwrap_or_else(|| liste.casque_normal()),
        }
    }
}

/// L'appareil par défaut de Windows, sauf si c'est un câble virtuel.
fn normal(appareils: &[Appareil], defaut: &str) -> String {
    let reels = || appareils.iter().filter(|appareil| !virtuel(&appareil.nom));
    reels()
        .find(|appareil| appareil.id == defaut)
        .or_else(|| reels().next())
        .map(|appareil| appareil.id.clone())
        .unwrap_or_default()
}

/// Ce qui est entre parenthèses à la fin du nom.
fn pilote(nom: &str) -> Option<&str> {
    nom.split_once('(').map(|(_, pilote)| pilote)
}

pub fn virtuel(nom: &str) -> bool {
    est_cable(nom) || contient(nom, &["cable output", "voicemeeter", "voicemod"])
}

pub fn est_cable(nom: &str) -> bool {
    contient(
        nom,
        &["cable input", "cable in ", "vb-audio", "voicemeeter input"],
    )
}

fn contient(nom: &str, morceaux: &[&str]) -> bool {
    let nom = nom.to_lowercase();
    morceaux.iter().any(|morceau| nom.contains(morceau))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn appareil(nom: &str) -> Appareil {
        Appareil {
            id: format!("id:{nom}"),
            nom: nom.into(),
        }
    }
    fn liste() -> Liste {
        Liste {
            micros: vec![
                appareil("CABLE Output (VB-Audio Virtual Cable)"),
                appareil("Micro USB"),
                appareil("Micro du casque"),
            ],
            sorties: vec![
                appareil("CABLE Input (VB-Audio Virtual Cable)"),
                appareil("Casque"),
            ],
            micro_defaut: "id:CABLE Output (VB-Audio Virtual Cable)".into(),
            sortie_defaut: "id:CABLE Input (VB-Audio Virtual Cable)".into(),
        }
    }

    #[test]
    fn le_cable_n_est_jamais_pris_pour_le_micro_ou_le_casque() {
        let choix = Choix::parmi(&liste(), &Choix::default());
        assert_eq!(choix.micro, "id:Micro USB");
        assert_eq!(choix.casque, "id:Casque");
        assert_eq!(choix.jeu, "id:CABLE Input (VB-Audio Virtual Cable)");
    }

    #[test]
    fn l_entree_ordinaire_du_cable_passe_avant_celle_a_16_canaux() {
        let mut liste = liste();
        // L'ordre dans lequel Windows les donne.
        let seize = appareil("CABLE In 16ch (VB-Audio Virtual Cable)");
        liste.sorties.insert(0, seize.clone());
        liste
            .sorties
            .push(appareil("CABLE-A Input (VB-Audio Cable A)"));
        let choix = Choix::parmi(&liste, &Choix::default());
        assert_eq!(choix.jeu, "id:CABLE Input (VB-Audio Virtual Cable)");
        assert_eq!(liste.jumelle(&choix.jeu), Some(&seize));
        assert_eq!(liste.jumelle(&seize.id).map(|a| &a.id), Some(&choix.jeu));
        assert_eq!(liste.jumelle("id:CABLE-A Input (VB-Audio Cable A)"), None);
        assert_eq!(liste.jumelle("id:Casque"), None);
    }

    #[test]
    fn un_appareil_choisi_est_garde_tant_qu_il_est_branche() {
        let voulu = Choix {
            micro: "id:Micro du casque".into(),
            casque: "id:Enceintes parties".into(),
            ..Default::default()
        };
        let choix = Choix::parmi(&liste(), &voulu);
        assert_eq!(choix.micro, "id:Micro du casque");
        assert_eq!(choix.casque, "id:Casque");
    }

    #[test]
    fn sans_appareil_rien_n_est_invente() {
        assert_eq!(
            Choix::parmi(&Liste::default(), &Choix::default()),
            Choix::default()
        );
    }
}
