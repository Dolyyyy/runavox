//! Limiteur doux : rien ne dépasse, même en criant dans le micro.

/// Volume que le limiteur s'efforce de tenir.
const SEUIL: f32 = 0.7;
/// Au-dessus, le son est arrondi. Il ne dépasse jamais `ARRONDI + MARGE`, soit -1 dB : de quoi
/// survivre à une conversion ou à un codec de discussion vocale.
const ARRONDI: f32 = 0.75;
const MARGE: f32 = 0.14;

#[derive(Clone, Copy, Debug, Default)]
pub struct Limiteur {
    volume: f32,
}

impl Limiteur {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tic(&mut self, x: f32) -> f32 {
        let volume = x.abs();
        self.volume = if volume > self.volume {
            volume * 0.2 + self.volume * 0.8
        } else {
            self.volume * 0.99985
        };
        let gain = if self.volume > SEUIL {
            SEUIL / self.volume
        } else {
            1.0
        };
        arrondir(x * gain)
    }
}

fn arrondir(x: f32) -> f32 {
    if x.abs() > ARRONDI {
        x.signum() * (ARRONDI + MARGE * ((x.abs() - ARRONDI) / MARGE).tanh())
    } else {
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rien_ne_depasse_un_decibel_sous_le_maximum() {
        let mut limiteur = Limiteur::new();
        for i in 0..48_000 {
            let x = (i as f32 * 0.05).sin() * if i % 5000 < 100 { 20.0 } else { 0.9 };
            assert!(limiteur.tic(x).abs() <= 0.8913);
        }
    }

    #[test]
    fn une_voix_normale_passe_intacte() {
        let mut limiteur = Limiteur::new();
        for i in 0..4800 {
            let x = (i as f32 * 0.03).sin() * 0.5;
            assert_eq!(limiteur.tic(x), x);
        }
    }
}
