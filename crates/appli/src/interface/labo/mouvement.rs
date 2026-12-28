//! Les pastilles glissent vers leur nouvelle place au lieu de sauter. Pour savoir laquelle est
//! laquelle après un changement, on compare la chaîne d'avant et celle de maintenant.
use eframe::egui::Vec2;

/// Vitesse du glissement : l'écart fond de moitié toutes les 40 ms environ.
const VITESSE: f32 = 18.0;
/// En dessous d'un tiers de pixel, on est arrivé.
const ARRIVE: f32 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Posee {
    nom: &'static str,
    pub place: Vec2,
    /// De 0, à l'instant où elle apparaît, à 1.
    pub taille: f32,
}

#[derive(Default)]
pub struct Mouvement {
    posees: Vec<Posee>,
    toile: Vec2,
}

impl Mouvement {
    /// Avance d'une image vers les places voulues. Vrai tant que quelque chose bouge.
    /// Une chaîne toute neuve, ou une fenêtre redimensionnée, se pose d'un coup.
    pub fn avancer(&mut self, voulues: &[(&'static str, Vec2)], toile: Vec2, duree: f32) -> bool {
        let neuve = self.posees.is_empty() || self.toile != toile;
        self.toile = toile;
        let origines = if neuve {
            vec![None; voulues.len()]
        } else {
            let avant: Vec<&str> = self.posees.iter().map(|posee| posee.nom).collect();
            let apres: Vec<&str> = voulues.iter().map(|(nom, _)| *nom).collect();
            apparier(&avant, &apres)
        };
        let part = 1.0 - (-VITESSE * duree).exp();
        let mut bouge = false;
        let suivantes = voulues.iter().zip(origines).map(|((nom, but), origine)| {
            let depart = origine.map_or((*but, if neuve { 1.0 } else { 0.0 }), |i: usize| {
                (self.posees[i].place, self.posees[i].taille)
            });
            let (mut place, mut taille) = depart;
            place += (*but - place) * part;
            taille += (1.0 - taille) * part;
            if (*but - place).length() < ARRIVE && taille > 0.99 {
                (place, taille) = (*but, 1.0);
            } else {
                bouge = true;
            }
            Posee { nom, place, taille }
        });
        self.posees = suivantes.collect();
        bouge
    }

    pub fn posees(&self) -> &[Posee] {
        &self.posees
    }
}

/// Pour chaque élément d'`apres`, sa position dans `avant`, ou rien s'il vient d'arriver.
fn apparier(avant: &[&str], apres: &[&str]) -> Vec<Option<usize>> {
    let debut = avant.iter().zip(apres).take_while(|(a, b)| a == b).count();
    let fin = avant[debut..]
        .iter()
        .rev()
        .zip(apres[debut..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let mut origines: Vec<Option<usize>> = vec![None; apres.len()];
    for (i, origine) in origines.iter_mut().enumerate() {
        if i < debut {
            *origine = Some(i);
        } else if i >= apres.len() - fin {
            *origine = Some(i + avant.len() - apres.len());
        }
    }
    // Au milieu, le même nom est la même pastille, déplacée.
    let mut libres: Vec<usize> = (debut..avant.len() - fin).collect();
    for i in debut..apres.len() - fin {
        if let Some(k) = libres.iter().position(|j| avant[*j] == apres[i]) {
            origines[i] = Some(libres.remove(k));
        }
    }
    // Autant de disparues que de nouvelles : elles ont été remplacées sur place.
    let nouvelles: Vec<usize> = (0..apres.len())
        .filter(|i| origines[*i].is_none())
        .collect();
    if nouvelles.len() == libres.len() {
        for (i, j) in nouvelles.into_iter().zip(libres) {
            origines[i] = Some(j);
        }
    }
    origines
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::vec2;

    fn noms(chaine: &str) -> Vec<&str> {
        chaine.split_inclusive(|_: char| true).collect()
    }

    #[test]
    fn chaque_pastille_est_reconnue_apres_un_changement() {
        let cas: [(&str, &str, &[Option<usize>]); 6] = [
            ("abcd", "abcd", &[Some(0), Some(1), Some(2), Some(3)]),
            ("abcd", "abxcd", &[Some(0), Some(1), None, Some(2), Some(3)]),
            ("abcd", "abd", &[Some(0), Some(1), Some(3)]),
            ("abcd", "bcad", &[Some(1), Some(2), Some(0), Some(3)]),
            ("abcd", "abxd", &[Some(0), Some(1), Some(2), Some(3)]),
            ("aaa", "aaaa", &[Some(0), Some(1), Some(2), None]),
        ];
        for (avant, apres, attendu) in cas {
            let trouve = apparier(&noms(avant), &noms(apres));
            assert_eq!(trouve, attendu, "{avant} vers {apres}");
        }
    }

    #[test]
    fn une_chaine_neuve_se_pose_d_un_coup_puis_glisse() {
        let toile = vec2(500.0, 500.0);
        let (gauche, droite) = (vec2(10.0, 0.0), vec2(110.0, 0.0));
        let mut mouvement = Mouvement::default();
        assert!(!mouvement.avancer(&[("a", gauche)], toile, 0.03));
        assert_eq!(mouvement.posees()[0].place, gauche);
        assert!(mouvement.avancer(&[("a", droite)], toile, 0.03));
        let x = mouvement.posees()[0].place.x;
        assert!(x > 10.0 && x < 110.0, "{x}");
        let images = (0..100).take_while(|_| mouvement.avancer(&[("a", droite)], toile, 0.03));
        assert!(images.count() < 30, "ne s'arrête pas");
        assert_eq!(mouvement.posees()[0].place, droite);
    }

    #[test]
    fn une_pastille_ajoutee_grandit_sur_place() {
        let toile = vec2(500.0, 500.0);
        let place = vec2(50.0, 0.0);
        let mut mouvement = Mouvement::default();
        mouvement.avancer(&[("a", Vec2::ZERO)], toile, 0.03);
        mouvement.avancer(&[("a", Vec2::ZERO), ("b", place)], toile, 0.03);
        let posee = mouvement.posees()[1];
        assert_eq!(posee.place, place);
        assert!(posee.taille < 0.6);
    }

    #[test]
    fn une_fenetre_redimensionnee_ne_fait_rien_glisser() {
        let mut mouvement = Mouvement::default();
        mouvement.avancer(&[("a", Vec2::ZERO)], vec2(500.0, 500.0), 0.03);
        let ailleurs = vec2(90.0, 9.0);
        assert!(!mouvement.avancer(&[("a", ailleurs)], vec2(800.0, 500.0), 0.03));
        assert_eq!(mouvement.posees()[0].place, ailleurs);
    }
}
