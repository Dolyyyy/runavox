//! Limiteur doux : rien ne dépasse, même en criant dans le micro.

/// Volume que le limiteur s'efforce de tenir.
const SEUIL: f32 = 0.7;
/// Au-dessus, le son est arrondi ; il ne dépasse jamais `ARRONDI + MARGE`.
const ARRONDI: f32 = 0.8;
const MARGE: f32 = 0.17;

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
