//! Grandeurs physiques. Chacune a son type : on ne peut pas passer des hertz là où le moteur
//! attend des demi-tons, et les conversions ne sont écrites qu'ici.
use serde::{Deserialize, Serialize};

/// Fréquence d'échantillonnage du moteur, en hertz. Les cartes son sont converties autour.
pub const FREQUENCE: f32 = 48_000.0;

macro_rules! unites {
    ($($(#[$doc:meta])* $nom:ident)*) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Serialize, Deserialize)]
        pub struct $nom(pub f32);

        impl From<f32> for $nom {
            fn from(valeur: f32) -> Self {
                Self(valeur)
            }
        }
    )*};
}

unites! {
    /// Proportion de 0 à 1, parfois un peu plus quand le réglage le permet.
    Part
    /// Écart de hauteur : 12 demi-tons font une octave.
    DemiTons
    /// Fréquence.
    Hertz
    /// Volume relatif : 0 dB ne change rien, +6 dB double l'amplitude.
    Decibels
    /// Durée courte.
    Millisecondes
    /// Durée longue.
    Secondes
}

impl DemiTons {
    /// Facteur à appliquer à une fréquence.
    #[must_use]
    pub fn ratio(self) -> f32 {
        2f32.powf(self.0 / 12.0)
    }
}

impl Decibels {
    /// Facteur à appliquer à une amplitude.
    #[must_use]
    pub fn gain(self) -> f32 {
        10f32.powf(self.0 / 20.0)
    }

    /// Volume d'une amplitude, avec un plancher pour le silence.
    #[must_use]
    pub fn depuis_gain(gain: f32) -> Self {
        Self(20.0 * gain.max(1e-6).log10())
    }

    /// Ramène entre deux bornes. Ce qui n'est pas un nombre devient 0 dB.
    #[must_use]
    pub fn borner(self, min: Self, max: Self) -> Self {
        if self.0.is_finite() {
            Self(self.0.clamp(min.0, max.0))
        } else {
            Self(0.0)
        }
    }

    /// Arrondi au dixième : personne n'entend plus fin.
    #[must_use]
    pub fn arrondi(self) -> Self {
        Self((self.0 * 10.0).round() / 10.0)
    }
}

impl Hertz {
    /// Avance de phase par échantillon, en tours.
    #[must_use]
    pub fn pas(self) -> f32 {
        self.0 / FREQUENCE
    }

    /// Longueur d'une période, en échantillons.
    #[must_use]
    pub fn periode(self) -> f32 {
        FREQUENCE / self.0
    }
}

impl Millisecondes {
    #[must_use]
    pub fn echantillons(self) -> f32 {
        self.0 * FREQUENCE / 1000.0
    }
}

impl Secondes {
    #[must_use]
    pub fn echantillons(self) -> f32 {
        self.0 * FREQUENCE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_octave_double_la_frequence() {
        assert!((DemiTons(12.0).ratio() - 2.0).abs() < 1e-6);
        assert!((DemiTons(-12.0).ratio() - 0.5).abs() < 1e-6);
        assert_eq!(DemiTons(0.0).ratio(), 1.0);
    }

    #[test]
    fn les_decibels_font_l_aller_retour() {
        for db in [-24.0, -6.0, 0.0, 3.5, 18.0] {
            assert!((Decibels::depuis_gain(Decibels(db).gain()).0 - db).abs() < 1e-3);
        }
        assert!(Decibels::depuis_gain(0.0).0 <= -100.0);
    }

    #[test]
    fn un_volume_piege_est_ramene_dans_ses_bornes() {
        let borner = |valeur| Decibels(valeur).borner(Decibels(-24.0), Decibels(24.0)).0;
        assert_eq!(borner(1e30), 24.0);
        assert_eq!(borner(-99.0), -24.0);
        assert_eq!(borner(f32::NAN), 0.0);
        assert_eq!(borner(f32::INFINITY), 0.0);
        assert_eq!(Decibels(-2.84).arrondi(), Decibels(-2.8));
    }

    #[test]
    fn les_durees_sont_en_echantillons() {
        assert_eq!(Millisecondes(10.0).echantillons(), 480.0);
        assert_eq!(Secondes(2.0).echantillons(), 96_000.0);
        assert_eq!(Hertz(100.0).periode(), 480.0);
    }
}
