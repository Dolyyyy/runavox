//! Passer d'un effet au suivant dans sa famille, sans ouvrir la palette.
use crate::noeuds::{MODELES, Modele, Noeud};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Sens {
    Precedent,
    Suivant,
}

impl Sens {
    pub const TOUS: [Self; 2] = [Self::Precedent, Self::Suivant];

    /// Côté de la flèche : -1 à gauche, 1 à droite.
    pub fn cote(self) -> f32 {
        match self {
            Self::Precedent => -1.0,
            Self::Suivant => 1.0,
        }
    }
}

/// L'effet d'à côté dans la même famille. Après le dernier, on revient au premier.
pub fn voisin(modele: &Modele, sens: Sens) -> &'static Modele {
    let famille: Vec<&'static Modele> = MODELES
        .iter()
        .filter(|autre| autre.famille == modele.famille)
        .collect();
    let ici = famille.iter().position(|autre| autre.id == modele.id);
    let pas = match sens {
        Sens::Precedent => famille.len() - 1,
        Sens::Suivant => 1,
    };
    famille[(ici.unwrap_or(0) + pas) % famille.len()]
}

/// Remplace l'effet en gardant sa place dans la chaîne : son volume, et s'il est coupé.
pub fn remplacer(noeud: &mut Noeud, modele: &'static Modele) {
    *noeud = Noeud {
        actif: noeud.actif,
        volume: noeud.volume,
        ..Noeud::de(modele)
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noeuds::modele;

    #[test]
    fn suivant_puis_precedent_revient_au_meme_effet() {
        for depart in MODELES.iter() {
            let suivant = voisin(depart, Sens::Suivant);
            assert_eq!(suivant.famille, depart.famille);
            assert_ne!(suivant.id, depart.id);
            assert_eq!(voisin(suivant, Sens::Precedent).id, depart.id);
        }
    }

    #[test]
    fn on_fait_le_tour_de_toute_la_famille() {
        let depart = modele("salle").unwrap();
        let mut vus = vec![depart.id];
        let mut ici = voisin(depart, Sens::Suivant);
        while ici.id != depart.id {
            assert!(!vus.contains(&ici.id), "{} revient trop tôt", ici.id);
            vus.push(ici.id);
            ici = voisin(ici, Sens::Suivant);
        }
        let famille = MODELES.iter().filter(|m| m.famille == depart.famille);
        assert_eq!(vus.len(), famille.count());
    }

    #[test]
    fn l_effet_change_mais_pas_sa_place_dans_la_chaine() {
        let mut noeud = Noeud::de(modele("grotte").unwrap());
        noeud.actif = false;
        noeud.volume = -3.0;
        noeud.valeurs[0] = 0.99;
        let nouveau = modele("cathedrale").unwrap();
        remplacer(&mut noeud, nouveau);
        assert_eq!(noeud.modele.id, "cathedrale");
        assert_eq!(noeud.valeurs, nouveau.valeurs);
        assert!(!noeud.actif && noeud.volume == -3.0);
    }
}
