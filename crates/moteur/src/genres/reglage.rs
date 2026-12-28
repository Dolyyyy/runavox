//! Un réglage d'effet : ses bornes, sa place sur un cadran, et comment l'écrire et le relire.

/// Ce qu'un réglage représente, pour l'afficher et le parcourir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unite {
    Part,
    DemiTons,
    Hertz,
    Millisecondes,
    Decibels,
    Secondes,
    Nombre,
    /// Un choix dans une liste ; la valeur est sa position.
    Choix(&'static [&'static str]),
}

/// Description d'un réglage.
#[derive(Debug)]
pub struct Reglage {
    /// Lettre utilisée dans les fichiers de voix et les codes de partage. Ne jamais la changer.
    pub cle: &'static str,
    pub nom: &'static str,
    pub min: f32,
    pub max: f32,
    pub defaut: f32,
    pub unite: Unite,
    pub aide: &'static str,
}

impl Reglage {
    fn logarithmique(&self) -> bool {
        self.unite == Unite::Hertz && self.min > 0.0 && self.max / self.min > 8.0
    }

    /// Vrai si une valeur à virgule n'a pas de sens.
    fn entier(&self) -> bool {
        matches!(self.unite, Unite::Choix(_) | Unite::Nombre)
    }

    /// Place d'une valeur sur le cadran, de 0 à 1.
    #[must_use]
    pub fn position(&self, valeur: f32) -> f32 {
        let position = if self.logarithmique() {
            (valeur / self.min).ln() / (self.max / self.min).ln()
        } else {
            (valeur - self.min) / (self.max - self.min)
        };
        position.clamp(0.0, 1.0)
    }

    /// Valeur pour une place sur le cadran.
    #[must_use]
    pub fn valeur(&self, position: f32) -> f32 {
        let position = position.clamp(0.0, 1.0);
        let valeur = if self.logarithmique() {
            self.min * (self.max / self.min).powf(position)
        } else {
            self.min + position * (self.max - self.min)
        };
        if self.entier() {
            valeur.round()
        } else {
            valeur
        }
    }

    /// Nom du choix à cette place de la liste, ou `None` si le réglage n'est pas un choix.
    fn nom_du_choix(&self, valeur: f32) -> Option<&'static str> {
        match self.unite {
            Unite::Choix(noms) => noms
                .get((valeur.max(0.0) as usize).min(noms.len() - 1))
                .copied(),
            _ => None,
        }
    }

    /// Texte affiché, avec son unité.
    #[must_use]
    pub fn ecrire(&self, valeur: f32) -> String {
        let texte = match self.unite {
            Unite::Choix(_) => return self.nom_du_choix(valeur).unwrap_or_default().into(),
            Unite::Part => format!("{:.0} %", valeur * 100.0),
            Unite::DemiTons if valeur.abs() < 0.05 => "0".into(),
            Unite::DemiTons => format!("{valeur:+.1} demi-tons"),
            Unite::Hertz if valeur < 20.0 => format!("{valeur:.1} Hz"),
            Unite::Hertz if valeur >= 1000.0 => format!("{:.1} kHz", valeur / 1000.0),
            Unite::Hertz => format!("{valeur:.0} Hz"),
            Unite::Millisecondes => format!("{valeur:.0} ms"),
            Unite::Decibels => format!("{valeur:+.1} dB"),
            Unite::Secondes => format!("{valeur:.1} s"),
            Unite::Nombre => format!("{valeur:.0}"),
        };
        texte.replace('.', ",")
    }

    /// Texte des fichiers et des codes : un choix par son nom, pour que les voix restent
    /// lisibles et durables, un nombre sans rien perdre de sa précision.
    #[must_use]
    pub fn coder(&self, valeur: f32) -> String {
        self.nom_du_choix(valeur)
            .map_or_else(|| valeur.to_string(), str::to_owned)
    }

    /// Lit une valeur écrite, par son nom pour un choix, et la ramène dans ses bornes.
    #[must_use]
    pub fn lire(&self, texte: &str) -> Option<f32> {
        self.lire_brut(texte)
            .map(|valeur| valeur.clamp(self.min, self.max))
    }

    /// Comme [`Self::lire`], mais une valeur hors des bornes reste telle quelle.
    #[must_use]
    pub fn lire_brut(&self, texte: &str) -> Option<f32> {
        if let Unite::Choix(noms) = self.unite
            && let Some(place) = noms
                .iter()
                .position(|nom| nom.to_lowercase() == texte.to_lowercase())
        {
            return Some(place as f32);
        }
        let valeur = texte.parse::<f32>().ok().filter(|v| v.is_finite())?;
        Some(if self.entier() {
            valeur.round()
        } else {
            valeur
        })
    }

    /// Vrai si la valeur est dans les bornes.
    #[must_use]
    pub fn accepte(&self, valeur: f32) -> bool {
        (self.min..=self.max).contains(&valeur)
    }
}

#[cfg(test)]
mod tests {
    use crate::genres::Genre;

    #[test]
    fn le_cadran_fait_l_aller_retour() {
        for genre in Genre::TOUS {
            for r in genre.reglages() {
                for valeur in [r.min, r.defaut, r.max] {
                    assert!(
                        (r.valeur(r.position(valeur)) - valeur).abs() < (r.max - r.min) * 1e-3,
                        "{genre:?} {} {valeur}",
                        r.nom
                    );
                }
            }
        }
    }

    #[test]
    fn chaque_valeur_codee_se_relit_a_l_identique() {
        for genre in Genre::TOUS {
            for r in genre.reglages() {
                for place in 0..=20 {
                    let valeur = r.valeur(place as f32 / 20.0);
                    assert_eq!(
                        r.lire(&r.coder(valeur)),
                        Some(valeur),
                        "{genre:?} {}",
                        r.nom
                    );
                }
            }
        }
    }

    #[test]
    fn une_valeur_ecrite_est_toujours_bornee() {
        let repetitions = &Genre::Echo.reglages()[2];
        assert_eq!(repetitions.lire("99"), Some(repetitions.max));
        assert_eq!(repetitions.lire("-1e30"), Some(repetitions.min));
        for piege in ["NaN", "inf", "-inf", "1e999", "", "0,5", "0x10", "abc"] {
            assert_eq!(repetitions.lire(piege), None, "{piege}");
        }
    }

    #[test]
    fn un_choix_se_lit_par_son_nom_ou_sa_place() {
        let bete = &Genre::Bete.reglages()[1];
        assert_eq!(bete.lire("bête"), Some(4.0));
        assert_eq!(bete.lire("4"), Some(4.0));
        assert_eq!(bete.lire("2.4"), Some(2.0), "un choix est toujours entier");
        assert_eq!(bete.lire("licorne"), None);
        assert_eq!(bete.ecrire(4.0), "Bête");
        assert_eq!(bete.coder(99.0), "Monstre");
    }
}
