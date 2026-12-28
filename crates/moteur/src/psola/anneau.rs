//! Mémoire circulaire du son, lue et écrite par numéro d'échantillon depuis le début.

/// Un peu plus de 340 ms : la voix, son retard et le plus long doublage. Puissance de deux.
const TAILLE: usize = 16_384;
const MASQUE: usize = TAILLE - 1;

pub(super) struct Anneau(Box<[f32]>);

impl Anneau {
    pub fn new() -> Self {
        Self(vec![0.0; TAILLE].into_boxed_slice())
    }

    pub fn ecrire(&mut self, position: usize, valeur: f32) {
        self.0[position & MASQUE] = valeur;
    }

    pub fn ajouter(&mut self, position: usize, valeur: f32) {
        self.0[position & MASQUE] += valeur;
    }

    /// Lit et remet à zéro, pour le prochain tour.
    pub fn vider(&mut self, position: usize) -> f32 {
        std::mem::take(&mut self.0[position & MASQUE])
    }

    pub fn a(&self, position: usize) -> f32 {
        self.0[position & MASQUE]
    }

    /// Zéro avant le début du son.
    pub fn a_ou_zero(&self, position: i64) -> f32 {
        usize::try_from(position).map_or(0.0, |p| self.a(p))
    }

    /// Lecture entre deux échantillons, par une courbe d'Hermite sur quatre points.
    pub fn entre(&self, position: f64) -> f32 {
        if position < 1.0 {
            return 0.0;
        }
        let i = position.floor() as usize;
        let t = (position - i as f64) as f32;
        let (a, b, c, d) = (self.a(i - 1), self.a(i), self.a(i + 1), self.a(i + 2));
        let c1 = 0.5 * (c - a);
        let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
        let c3 = 0.5 * (d - a) + 1.5 * (b - c);
        ((c3 * t + c2) * t + c1) * t + b
    }
}
