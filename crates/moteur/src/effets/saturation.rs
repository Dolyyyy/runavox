//! Voix qui crache.
use super::{Effet, filtre::Biquad};
use crate::{genres::reglages, unites::Hertz};

/// Décalage qui rend la saturation dissymétrique, comme celle d'un vieux poste.
const BIAIS: f32 = 0.12;
/// Ce décalage traîne après les mots forts : on recentre le son.
const RECENTRAGE: Hertz = Hertz(30.0);

/// Écrase un son sans créer de fausses notes. Écraser échantillon par échantillon replie les aigus
/// les plus hauts dans la voix, ce qui sonne métallique ; on prend donc la moyenne de la courbe
/// entre deux échantillons, calculée exactement par sa primitive.
struct Ecrasement {
    precedent: f64,
}

impl Ecrasement {
    /// `repos` : ce qui entre quand on se tait.
    fn new(repos: f32) -> Self {
        Self {
            precedent: f64::from(repos),
        }
    }

    fn tic(&mut self, x: f32) -> f32 {
        let x = f64::from(x);
        let avant = std::mem::replace(&mut self.precedent, x);
        let ecart = x - avant;
        let moyenne = if ecart.abs() > 1e-4 {
            (primitive(x) - primitive(avant)) / ecart
        } else {
            (0.5 * (x + avant)).tanh()
        };
        moyenne as f32
    }
}

/// Primitive de la tangente hyperbolique, `ln(cosh(x))`, sans dépassement pour les grands `x`.
fn primitive(x: f64) -> f64 {
    let x = x.abs();
    x + (-2.0 * x).exp().ln_1p() - std::f64::consts::LN_2
}

pub(super) struct Saturation {
    reglages: reglages::Saturation,
    ecrasement: Ecrasement,
    recentrage: Biquad,
    brillance: Biquad,
}

impl Effet for Saturation {
    type Reglages = reglages::Saturation;

    fn new(reglages: &reglages::Saturation) -> Self {
        let mut effet = Self {
            reglages: *reglages,
            ecrasement: Ecrasement::new(BIAIS * reglages.force.0),
            recentrage: Biquad::default(),
            brillance: Biquad::default(),
        };
        effet.recentrage.passe_haut(RECENTRAGE);
        effet.regler(reglages);
        effet
    }

    fn regler(&mut self, reglages: &reglages::Saturation) {
        self.reglages = *reglages;
        self.brillance.passe_bas(reglages.brillance);
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        let poussee = 1.0 + force * force * 30.0;
        let compensation = 1.0 / (1.0 + force * 3.2);
        let biais = BIAIS * force;
        for x in bloc {
            let sature = self.ecrasement.tic(*x * poussee + biais) - biais.tanh();
            *x = self
                .brillance
                .tic(self.recentrage.tic(sature * compensation));
        }
    }
}
