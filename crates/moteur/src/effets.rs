//! Effets posés après le changement de voix, et chaîne complète.
use crate::{
    ancien::Ambiance,
    genres::Genre,
    noeuds::{Noeud, Recette},
    psola::{Couche, FE, Gorge, MAX_COUCHES, Psola},
    sons::{self, Echantillon},
};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Default)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}
impl Biquad {
    fn regler(&mut self, b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) {
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0
    }
    pub fn passe_haut(&mut self, f: f32) {
        let w = TAU * f / FE;
        let (s, c) = w.sin_cos();
        let al = s / 1.414;
        self.regler(
            (1.0 + c) / 2.0,
            -(1.0 + c),
            (1.0 + c) / 2.0,
            1.0 + al,
            -2.0 * c,
            1.0 - al,
        )
    }
    pub fn passe_bas(&mut self, f: f32) {
        let w = TAU * f.min(21000.0) / FE;
        let (s, c) = w.sin_cos();
        let al = s / 1.414;
        self.regler(
            (1.0 - c) / 2.0,
            1.0 - c,
            (1.0 - c) / 2.0,
            1.0 + al,
            -2.0 * c,
            1.0 - al,
        )
    }
    pub fn passe_bande(&mut self, f: f32, q: f32) {
        let w = TAU * f / FE;
        let (s, c) = w.sin_cos();
        let al = s / (2.0 * q);
        self.regler(al, 0.0, -al, 1.0 + al, -2.0 * c, 1.0 - al)
    }
    fn cloche(&mut self, f: f32, q: f32, db: f32) {
        let a = 10f32.powf(db / 40.0);
        let w = TAU * f / FE;
        let (s, c) = w.sin_cos();
        let al = s / (2.0 * q);
        self.regler(
            1.0 + al * a,
            -2.0 * c,
            1.0 - al * a,
            1.0 + al / a,
            -2.0 * c,
            1.0 - al / a,
        )
    }
    fn plateau(&mut self, f: f32, db: f32, haut: bool) {
        let a = 10f32.powf(db / 40.0);
        let w = TAU * f / FE;
        let (s, c0) = w.sin_cos();
        let c = if haut { -c0 } else { c0 };
        let k = if haut { -1.0 } else { 1.0 };
        let r = 2.0 * a.sqrt() * s / 1.414;
        self.regler(
            a * ((a + 1.0) - (a - 1.0) * c + r),
            k * 2.0 * a * ((a - 1.0) - (a + 1.0) * c),
            a * ((a + 1.0) - (a - 1.0) * c - r),
            (a + 1.0) + (a - 1.0) * c + r,
            k * -2.0 * ((a - 1.0) + (a + 1.0) * c),
            (a + 1.0) + (a - 1.0) * c - r,
        );
    }
    #[inline]
    pub fn tic(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

struct Ligne {
    b: Vec<f32>,
    i: usize,
}
impl Ligne {
    fn new(n: usize) -> Self {
        Self {
            b: vec![0.0; n],
            i: 0,
        }
    }
    fn ecrire(&mut self, x: f32) {
        self.b[self.i] = x;
        self.i = (self.i + 1) % self.b.len()
    }
    fn lire(&self, r: f32) -> f32 {
        let n = self.b.len();
        let r = r.clamp(1.0, n as f32 - 2.0);
        let k = r as usize;
        let t = r - k as f32;
        let a = self.b[(self.i + n - k) % n];
        let b = self.b[(self.i + n - k - 1) % n];
        a + t * (b - a)
    }
}

const FICHIERS_BETES: [&str; 11] = [
    "b-troll",
    "b-fauve",
    "b-loup",
    "b-dragon",
    "b-bete",
    "b-spectre",
    "b-insecte",
    "b-vase",
    "b-souffle",
    "b-gnome",
    "b-monstre",
];
const FICHIERS_FONDS: [&str; 13] = [
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "l-pluie",
    "l-chaudron",
    "l-riviere",
    "l-souterrain",
    "l-inquiet",
    "l-spectres",
];
const LIGNES: [f32; 8] = [
    0.0231, 0.0293, 0.0347, 0.0419, 0.0473, 0.0541, 0.0617, 0.0713,
];
/// Résonance d'un lieu : huit échos qui se renvoient les uns aux autres, plus les premiers
/// rebonds sur les murs, qui donnent la taille de la pièce.
struct Reverb {
    l: Vec<Ligne>,
    am: [f32; 8],
    passes: Vec<(Ligne, usize)>,
    avant: Ligne,
    hp: Biquad,
    lp: Biquad,
    taille: f32,
    pre: f32,
    ph: f32,
}
impl Reverb {
    fn new() -> Self {
        Self {
            l: LIGNES
                .iter()
                .map(|x| Ligne::new((x * 1.4 * FE) as usize + 64))
                .collect(),
            am: [0.0; 8],
            passes: [142usize, 107, 379, 277]
                .iter()
                .map(|&n| (Ligne::new(n + 3), n))
                .collect(),
            avant: Ligne::new(12000),
            hp: Biquad::default(),
            lp: Biquad::default(),
            taille: -1.0,
            pre: 0.0,
            ph: 0.0,
        }
    }
    fn regler(&mut self, clarte: f32) {
        self.hp.passe_haut(140.0);
        self.lp.passe_bas(2600.0 + 9000.0 * clarte)
    }
    fn bloc(&mut self, b: &mut [f32], force: f32, taille: f32, clarte: f32, pre_ms: f32) {
        if self.taille < 0.0 {
            self.taille = taille;
            self.pre = pre_ms
        }
        let am = 0.62 - 0.52 * clarte;
        for bloc in b.chunks_mut(32) {
            self.taille += 0.01 * (taille - self.taille);
            self.pre += 0.01 * (pre_ms - self.pre);
            let t = self.taille;
            let e = 0.22 + 1.1 * t;
            let duree = 0.16 * 32f32.powf(t); // de 0,16 s (placard) à 5 s (cathédrale)
            let mut g = [0f32; 8];
            let mut d = [0f32; 8];
            for i in 0..8 {
                d[i] = LIGNES[i] * e * FE;
                g[i] = 10f32.powf(-3.0 * LIGNES[i] * e / duree)
            }
            // Une grande salle dure plus longtemps, elle ne doit pas être plus forte pour autant.
            let entree = (1.0 - g[4] * g[4]).sqrt();
            let bords =
                [0.0043, 0.0117, 0.0191, 0.0283, 0.0397].map(|x: f32| x * (0.15 + 1.5 * t) * FE);
            for x in bloc {
                self.avant.ecrire(*x);
                let s = self
                    .lp
                    .tic(self.hp.tic(self.avant.lire(self.pre * 0.001 * FE + 2.0)));
                let mut tot = 0.0;
                for (i, r) in bords.iter().enumerate() {
                    tot += self.avant.lire(r + 2.0) * [0.5, -0.42, 0.36, -0.3, 0.25][i]
                }
                let mut n = s;
                for (l, k) in &mut self.passes {
                    let r = l.lire(*k as f32);
                    let v = n - r * 0.62;
                    l.ecrire(v);
                    n = r + v * 0.62
                }
                self.ph += 0.6 / FE;
                if self.ph > 1.0 {
                    self.ph -= 1.0
                }
                let bouge = (self.ph * TAU).sin() * 7.0;
                let mut y = [0f32; 8];
                let mut somme = 0.0;
                for i in 0..8 {
                    let v =
                        self.l[i].lire(d[i] + if i % 3 == 0 { bouge } else { 0.0 } + 8.0) * g[i];
                    self.am[i] = v + (self.am[i] - v) * am;
                    y[i] = self.am[i];
                    somme += y[i]
                }
                let mut q = 0.0;
                for i in 0..8 {
                    self.l[i].ecrire(
                        n * entree * if i & 1 == 0 { 1.0 } else { -1.0 } + y[i] - somme * 0.25,
                    );
                    q += y[i] * if i & 2 == 0 { 1.0 } else { -1.0 }
                }
                *x = *x * (1.0 - 0.5 * force) + (q * 0.75 + tot * 0.45) * force * (1.5 - 0.65 * t);
            }
        }
    }
}

const BANDES: usize = 18;
/// Une bête qui parle : la voix ouvre et ferme dix-huit bandes d'un vrai cri d'animal.
struct Bete {
    son: Echantillon,
    pos: f64,
    f: Vec<(Biquad, Biquad, Biquad, Biquad, f32, f32)>,
    env: f32,
    lent: f32,
    hp: Biquad,
    bas: Biquad,
    niv: f32,
}
impl Bete {
    fn new(son: Echantillon) -> Self {
        let f = (0..BANDES)
            .map(|i| {
                let c = 110.0 * (7600.0f32 / 110.0).powf(i as f32 / (BANDES - 1) as f32);
                let mut b = Biquad::default();
                b.passe_bande(c, 3.4);
                (b, b, b, b, 0.0, 0.01)
            })
            .collect();
        let mut hp = Biquad::default();
        hp.passe_haut(5200.0);
        let mut bas = Biquad::default();
        bas.passe_bas(320.0);
        Self {
            son,
            pos: 0.0,
            f,
            env: 0.0,
            lent: 0.0,
            hp,
            bas,
            niv: 0.05,
        }
    }
    fn bloc(&mut self, b: &mut [f32], v: &[f32]) {
        if self.son.len() < 4 {
            return;
        }
        let (force, pas, art, garde) = (v[0], 2f64.powf(v[2] as f64 / 12.0), v[3], v[4]);
        let n = self.son.len() as f64;
        for x in b {
            let k = self.pos as usize;
            let t = (self.pos - k as f64) as f32;
            let a = self.son[k % self.son.len()];
            let z = self.son[(k + 1) % self.son.len()];
            let tex = a + t * (z - a);
            self.pos += pas;
            if self.pos >= n {
                self.pos -= n
            }
            let mut s = 0.0;
            for (va, vb, ta, tb, ev, et) in &mut self.f {
                let e = vb.tic(va.tic(*x)).abs();
                *ev += (e - *ev) * if e > *ev { 0.02 } else { 0.0022 };
                let y = tb.tic(ta.tic(tex));
                *et += 0.0009 * (y.abs() - *et);
                s += y * *ev / (*et + 0.004)
            }
            // Le grondement de la bête secoue la voix elle-même : les deux ne font plus qu'une gorge.
            let g = self.bas.tic(tex);
            self.niv += 0.0002 * (g.abs() - self.niv);
            let secoue =
                1.0 + (force * 1.1 * (g / (self.niv * 1.6 + 0.004)).clamp(-1.6, 1.6)).max(-0.95);
            let e = x.abs();
            self.env += (e - self.env) * if e > self.env { 0.02 } else { 0.0018 };
            self.lent += 0.0009 * (tex.abs() - self.lent);
            // Les consonnes viennent toujours de la vraie voix, sinon on ne comprend plus rien.
            let cons = self.hp.tic(*x) * art * (1.0 - garde) * 0.8;
            *x = *x * garde * secoue
                + cons
                + force * (s * art * 1.3 + tex * self.env / (self.lent + 0.02) * (1.0 - art) * 1.1);
        }
    }
}

/// Respirations et grognements placés tout seuls quand on se tait.
struct Repos {
    son: Echantillon,
    env: f32,
    parle: f32,
    silence: f32,
    pos: f64,
    reste: f32,
    duree: f32,
    attente: f32,
    g: u32,
    vol: f32,
}
impl Repos {
    fn new(son: Echantillon) -> Self {
        Self {
            son,
            env: 0.0,
            parle: 0.0,
            silence: 9.0,
            pos: 0.0,
            reste: 0.0,
            duree: 1.0,
            attente: 0.6,
            g: 0x0BAD_5EED,
            vol: 0.05,
        }
    }
    fn r(&mut self) -> f32 {
        self.g ^= self.g << 13;
        self.g ^= self.g >> 17;
        self.g ^= self.g << 5;
        self.g as f32 / u32::MAX as f32
    }
    fn bloc(&mut self, b: &mut [f32], v: &[f32]) {
        if self.son.len() < 4 {
            return;
        }
        let pas = 2f64.powf(v[2] as f64 / 12.0);
        let dt = 1.0 / FE;
        let n = self.son.len() as f64;
        for x in b {
            let e = x.abs();
            self.env += (e - self.env) * if e > self.env { 0.01 } else { 0.0004 };
            if self.env > 0.012 {
                self.parle += dt;
                self.silence = 0.0;
                self.vol += 0.00002 * (self.env - self.vol)
            } else {
                self.silence += dt;
                if self.silence > 4.0 {
                    self.parle = 0.0
                }
            }
            if self.reste <= 0.0 && self.silence > 0.22 {
                self.attente -= dt;
                if self.attente <= 0.0 {
                    if self.parle > 0.5 || v[3] > 0.5 {
                        self.duree = v[4] * (0.7 + 0.6 * self.r());
                        self.reste = self.duree;
                        self.pos = self.r() as f64 * (n - 4.0)
                    }
                    self.parle = 0.0;
                    self.attente = if v[3] > 0.5 {
                        0.5 + 2.5 * self.r()
                    } else {
                        0.05
                    }
                }
            }
            if self.reste > 0.0 {
                // Dès qu'on reprend la parole, la bête se tait.
                self.reste -= if self.silence < 0.05 { 6.0 * dt } else { dt };
                let u = 1.0 - (self.reste / self.duree).clamp(0.0, 1.0);
                let enveloppe = (u * 7.0).min(1.0) * (1.0 - u).powf(0.7).min(1.0);
                let k = self.pos as usize;
                let t = (self.pos - k as f64) as f32;
                let a = self.son[k % self.son.len()];
                let z = self.son[(k + 1) % self.son.len()];
                self.pos += pas;
                if self.pos >= n {
                    self.pos -= n
                }
                *x += (a + t * (z - a)) * enveloppe * v[0] * (self.vol * 6.0).clamp(0.12, 0.8);
            }
        }
    }
}

/// Fonds sonores calculés à la volée : pas de fichier, donc pas de droits à demander.
struct Fond {
    g: u32,
    a: Biquad,
    b: Biquad,
    t: f32,
    lfo: f32,
    cible: f32,
    craq: f32,
    goutte: f32,
    goutte_f: f32,
    brun: f32,
    kind: Ambiance,
}
impl Fond {
    fn new() -> Self {
        Self {
            g: 0x9E37_79B9,
            a: Biquad::default(),
            b: Biquad::default(),
            t: 0.0,
            lfo: 0.4,
            cible: 0.4,
            craq: 0.0,
            goutte: 0.0,
            goutte_f: 1200.0,
            brun: 0.0,
            kind: Ambiance::Aucune,
        }
    }
    fn r(&mut self) -> f32 {
        self.g ^= self.g << 13;
        self.g ^= self.g >> 17;
        self.g ^= self.g << 5;
        self.g as f32 / u32::MAX as f32
    }
    fn regler(&mut self, k: Ambiance) {
        if k == self.kind {
            return;
        }
        self.kind = k;
        self.t = 0.0;
        match k {
            Ambiance::Vent => {
                self.a.passe_bande(420.0, 1.1);
                self.b.passe_bande(950.0, 3.0)
            }
            Ambiance::Feu => {
                self.a.passe_bas(260.0);
                self.b.passe_haut(1400.0)
            }
            Ambiance::Pluie => {
                self.a.passe_haut(900.0);
                self.b.passe_bas(7500.0)
            }
            Ambiance::Grotte | Ambiance::Outretombe => {
                self.a.passe_bas(170.0);
                self.b.passe_bande(620.0, 7.0)
            }
            Ambiance::Radio => {
                self.a.passe_bande(1700.0, 0.6);
                self.b.passe_haut(500.0)
            }
            _ => {}
        }
    }
    fn tic(&mut self) -> f32 {
        if self.kind == Ambiance::Aucune {
            return 0.0;
        }
        self.t += 1.0 / FE;
        if self.t > 3600.0 {
            self.t = 0.0
        }
        let w = self.r() * 2.0 - 1.0;
        self.brun = self.brun * 0.997 + w * 0.05;
        if self.r() < 1.5 / FE {
            self.cible = 0.15 + 0.85 * self.r()
        }
        self.lfo += 0.00003 * (self.cible - self.lfo);
        let l = self.lfo;
        let t = self.t;
        match self.kind {
            Ambiance::Vent => (self.a.tic(w) * 0.9 + self.b.tic(w) * 0.6 * l) * l * 0.7,
            Ambiance::Feu => {
                if self.r() < 9.0 * l / FE {
                    self.craq = 0.4 + 0.6 * self.r()
                }
                self.craq *= 0.9965;
                self.a.tic(w) * 0.55 * (0.5 + 0.5 * l) + self.b.tic(w * self.craq * self.craq) * 0.6
            }
            Ambiance::Pluie => {
                let v = self.a.tic(w);
                self.b.tic(v) * 0.17 * (0.7 + 0.3 * l)
            }
            Ambiance::Grotte => {
                if self.r() < 0.7 / FE {
                    self.goutte = 1.0;
                    self.goutte_f = 900.0 + 900.0 * self.r()
                }
                self.goutte *= 0.9993;
                self.goutte_f *= 1.00002;
                self.a.tic(self.brun) * 0.5
                    + (t * self.goutte_f * TAU).sin() * self.goutte * self.goutte * 0.12
            }
            Ambiance::Magie => {
                let mut s = 0.0;
                for (i, f) in [523.25, 659.25, 783.99, 987.77, 1174.66].iter().enumerate() {
                    let e = (0.5
                        + 0.5 * (t * (0.21 + 0.09 * i as f32) * TAU + i as f32 * 1.7).sin())
                    .powi(3);
                    s += ((t * f).fract() * TAU + 0.6 * (t * 5.0 * TAU).sin() * 0.3).sin() * e
                }
                s * 0.05
            }
            Ambiance::Radio => {
                if self.r() < 14.0 / FE {
                    self.craq = self.r()
                }
                self.craq *= 0.99;
                let n = self.a.tic(w);
                n * 0.13 * (0.6 + 0.4 * l) + w * self.craq * 0.25
            }
            Ambiance::Outretombe => {
                self.a.tic(self.brun) * 0.55
                    + self.b.tic(w) * 0.5 * l * l
                    + (t * 55.0 * TAU).sin() * 0.05 * (0.6 + 0.4 * (t * 0.3 * TAU).sin())
            }
            Ambiance::Aucune => 0.0,
        }
    }
}

/// État d'un effet de la chaîne.
enum Etage {
    Gorge(Box<Psola>),
    Absorbe,
    Bete(Bete),
    Repos(Repos),
    Presse { env: f32, bas: Biquad },
    Sature(Biquad, Biquad),
    Metal(f32),
    Abime { nt: f32, tenu: f32 },
    Choeur(Ligne, f32),
    Tournant(Ligne, f32, f32),
    Battement(f32),
    Egal([Biquad; 5]),
    Filtre([Biquad; 4]),
    Nez(Biquad),
    Salle(Reverb),
    Echo { l: Ligne, f: f32, d: f32 },
    Tuyau(Ligne, f32),
    Fond(Fond),
    Boucle(Echantillon, usize),
    Volume,
}
struct Rang {
    n: Noeud,
    e: Etage,
    vol: f32,
    mix: f32,
}

pub struct Chaine {
    rangs: Vec<Rang>,
    gorge: Gorge,
    gain: f32,
    g: f32,
    sec: Vec<f32>,
}
impl Chaine {
    /// À fabriquer hors du fil audio : décode les sons et réserve la mémoire.
    pub fn new(r: &Recette) -> Self {
        let mut deja = false;
        let rangs = r
            .noeuds
            .iter()
            .filter(|n| n.actif)
            .map(|n| {
                let v = n.valeurs;
                let e = match n.modele.genre {
                    g if g.de_gorge() => {
                        if deja {
                            Etage::Absorbe
                        } else {
                            deja = true;
                            Etage::Gorge(Box::new(Psola::new()))
                        }
                    }
                    Genre::Bete => Etage::Bete(Bete::new(sons::matiere(
                        FICHIERS_BETES[v[1] as usize % FICHIERS_BETES.len()],
                    ))),
                    Genre::Repos => Etage::Repos(Repos::new(sons::matiere(
                        FICHIERS_BETES[v[1] as usize % FICHIERS_BETES.len()],
                    ))),
                    Genre::Compresseur => {
                        let mut bas = Biquad::default();
                        bas.plateau(180.0, 3.0, false);
                        Etage::Presse { env: 0.0, bas }
                    }
                    Genre::Saturation => Etage::Sature(Biquad::default(), Biquad::default()),
                    Genre::Metal => Etage::Metal(0.0),
                    Genre::Abime => Etage::Abime { nt: 0.0, tenu: 0.0 },
                    Genre::Choeur => Etage::Choeur(Ligne::new(2400), 0.0),
                    Genre::Tourbillon => Etage::Tournant(Ligne::new(1200), 0.0, 0.0),
                    Genre::Battement => Etage::Battement(0.0),
                    Genre::Egaliseur => Etage::Egal(Default::default()),
                    Genre::Filtre => Etage::Filtre(Default::default()),
                    Genre::Resonance => Etage::Nez(Biquad::default()),
                    Genre::Salle => Etage::Salle(Reverb::new()),
                    Genre::Echo => Etage::Echo {
                        l: Ligne::new(50000),
                        f: 0.0,
                        d: v[1],
                    },
                    Genre::Tuyau => Etage::Tuyau(Ligne::new(1300), 0.0),
                    Genre::Fond => {
                        let k = v[1] as usize;
                        if k < 7 {
                            let mut f = Fond::new();
                            f.regler(
                                [
                                    Ambiance::Vent,
                                    Ambiance::Feu,
                                    Ambiance::Pluie,
                                    Ambiance::Grotte,
                                    Ambiance::Magie,
                                    Ambiance::Radio,
                                    Ambiance::Outretombe,
                                ][k],
                            );
                            Etage::Fond(f)
                        } else {
                            Etage::Boucle(
                                sons::matiere(FICHIERS_FONDS[k % FICHIERS_FONDS.len()]),
                                0,
                            )
                        }
                    }
                    _ => Etage::Volume,
                };
                Rang {
                    n: *n,
                    e,
                    vol: 10f32.powf(n.volume / 20.0),
                    mix: n.dosage,
                }
            })
            .collect();
        let mut c = Self {
            rangs,
            gorge: Gorge::default(),
            gain: 1.0,
            g: 1.0,
            sec: Vec::with_capacity(4096),
        };
        c.regler(r);
        c.g = c.gain;
        c
    }
    /// Change les réglages en direct ; la forme de la chaîne doit être la même.
    pub fn regler(&mut self, r: &Recette) {
        self.gain = 10f32.powf(r.gain / 20.0);
        for (a, n) in self
            .rangs
            .iter_mut()
            .zip(r.noeuds.iter().filter(|n| n.actif))
        {
            if a.n.modele.genre == n.modele.genre {
                a.n = *n;
                a.preparer()
            }
        }
        self.gorge = gorge(self.rangs.iter().map(|r| &r.n));
    }
    pub fn traiter(&mut self, b: &mut [f32]) {
        for r in &mut self.rangs {
            let v = r.n.valeurs;
            let dose = r.n.modele.genre.se_dose()
                && !matches!(r.e, Etage::Gorge(_) | Etage::Absorbe)
                && (r.n.dosage < 1.0 || r.mix < 0.999);
            if dose {
                self.sec.clear();
                self.sec.extend_from_slice(b)
            }
            match &mut r.e {
                Etage::Absorbe => {}
                Etage::Gorge(p) => p.traiter(b, &self.gorge),
                Etage::Bete(x) => x.bloc(b, &v),
                Etage::Repos(x) => x.bloc(b, &v),
                Etage::Presse { env, bas } => {
                    let seuil = -20.0 - 16.0 * v[0];
                    let ratio = 1.0 - 1.0 / (1.5 + 5.0 * v[0]);
                    let rattrape = -seuil * ratio * 0.62;
                    for x in b.iter_mut() {
                        let c = bas.tic(*x);
                        let s = *x + (c - *x) * v[1];
                        let e = s.abs();
                        *env += (e - *env) * if e > *env { 0.006 } else { 0.00025 };
                        let db = 20.0 * (*env + 1e-5).log10();
                        let g = -((db - seuil).max(0.0)) * ratio + rattrape
                            - ((seuil - 22.0 - db).max(0.0) * 0.8).min(rattrape);
                        let y = s * 10f32.powf(g / 20.0);
                        *x = y + ((y * 1.6).tanh() / 1.35 - y) * v[1]
                    }
                }
                Etage::Sature(h, l) => {
                    let pousse = 1.0 + v[0] * v[0] * 30.0;
                    let comp = 1.0 / (1.0 + v[0] * 3.2);
                    for x in b.iter_mut() {
                        let y = (*x * pousse + 0.12 * v[0]).tanh() * comp;
                        *x = l.tic(h.tic(y))
                    }
                }
                Etage::Metal(ph) => {
                    for x in b.iter_mut() {
                        *ph = (*ph + v[1] / FE).fract();
                        *x = *x * (1.0 - v[0]) + *x * (*ph * TAU).sin() * 1.4 * v[0]
                    }
                }
                Etage::Abime { nt, tenu } => {
                    let pas = 1.0 + v[0] * 22.0;
                    let niv = 2f32.powf(15.0 - v[0] * 11.0);
                    for x in b.iter_mut() {
                        *nt += 1.0;
                        if *nt >= pas {
                            *nt -= pas;
                            *tenu = (*x * niv).round() / niv
                        }
                        *x = *tenu
                    }
                }
                Etage::Choeur(l, ph) => {
                    for x in b.iter_mut() {
                        l.ecrire(*x);
                        *ph = (*ph + v[1] / (3.0 * FE)).fract();
                        let a = *ph * TAU;
                        let d = l.lire(720.0 + 190.0 * (a * 3.0).sin())
                            + l.lire(1010.0 + 240.0 * (a * 2.0 + 2.0).sin())
                            + l.lire(1330.0 + 270.0 * (a * 4.0 + 4.0).sin());
                        *x = *x * (1.0 - 0.35 * v[0]) + d * 0.42 * v[0]
                    }
                }
                Etage::Tournant(l, ph, ret) => {
                    for x in b.iter_mut() {
                        *ph = (*ph + v[1] / FE).fract();
                        l.ecrire(*x + *ret * v[2]);
                        let d = l.lire(30.0 + 230.0 * (0.5 - 0.5 * (*ph * TAU).cos()).powi(2));
                        *ret = d;
                        *x = (*x + d * v[0]) * (1.0 - 0.3 * v[0])
                    }
                }
                Etage::Battement(ph) => {
                    for x in b.iter_mut() {
                        *ph = (*ph + v[1] / FE).fract();
                        *x *= 1.0 - v[0] * (0.5 - 0.5 * (*ph * TAU).cos())
                    }
                }
                Etage::Egal(f) => {
                    for x in b.iter_mut() {
                        for q in f.iter_mut() {
                            *x = q.tic(*x)
                        }
                    }
                }
                Etage::Filtre(f) => {
                    for x in b.iter_mut() {
                        for q in f.iter_mut() {
                            *x = q.tic(*x)
                        }
                    }
                }
                Etage::Nez(f) => {
                    for x in b.iter_mut() {
                        *x = f.tic(*x)
                    }
                }
                Etage::Salle(x) => x.bloc(b, v[0], v[1], v[2], v[3]),
                Etage::Echo { l, f, d } => {
                    for x in b.iter_mut() {
                        *d += 0.0005 * (v[1] - *d);
                        let e = l.lire(*d * 0.001 * FE);
                        *f += 0.35 * (e - *f);
                        l.ecrire(*x + *f * v[2]);
                        *x += e * v[0]
                    }
                }
                Etage::Tuyau(l, f) => {
                    let d = FE / v[1];
                    let ret = 0.35 + 0.6 * v[0];
                    let e = (1.0 - ret * ret).sqrt();
                    for x in b.iter_mut() {
                        let y = l.lire(d);
                        *f += 0.5 * (y - *f);
                        l.ecrire(*x * e - *f * ret);
                        *x = *x * (1.0 - 0.55 * v[0]) + y * 1.5 * v[0]
                    }
                }
                Etage::Fond(f) => {
                    for x in b.iter_mut() {
                        *x += f.tic() * v[0]
                    }
                }
                Etage::Boucle(s, i) => {
                    if s.len() > 1 {
                        for x in b.iter_mut() {
                            *x += s[*i] * v[0] * 0.7;
                            *i = (*i + 1) % s.len()
                        }
                    }
                }
                Etage::Volume => {
                    let g = 10f32.powf(v[0] / 20.0);
                    for x in b.iter_mut() {
                        *x *= g
                    }
                }
            }
            let vise = 10f32.powf(r.n.volume / 20.0);
            if dose {
                for (x, s) in b.iter_mut().zip(&self.sec) {
                    r.mix += 0.003 * (r.n.dosage - r.mix);
                    *x = *s + (*x - *s) * r.mix
                }
            } else {
                r.mix = r.n.dosage
            }
            if vise != 1.0 || (r.vol - 1.0).abs() > 1e-4 {
                for x in b.iter_mut() {
                    r.vol += 0.003 * (vise - r.vol);
                    *x *= r.vol
                }
            }
        }
        for x in b.iter_mut() {
            self.g += 0.002 * (self.gain - self.g);
            let v = *x * self.g;
            *x = if v.is_finite() { v } else { 0.0 }
        }
    }
}
impl Rang {
    fn preparer(&mut self) {
        let v = self.n.valeurs;
        match &mut self.e {
            Etage::Sature(h, l) => {
                h.passe_haut(30.0);
                l.passe_bas(v[1])
            }
            Etage::Nez(f) => f.cloche(v[1], 2.2, v[0]),
            Etage::Salle(r) => r.regler(v[2]),
            Etage::Egal(f) => {
                f[0].plateau(150.0, v[0], false);
                f[1].cloche(380.0, 0.9, v[1]);
                f[2].cloche(1200.0, 0.9, v[2]);
                f[3].cloche(3400.0, 0.9, v[3]);
                f[4].plateau(7000.0, v[4], true)
            }
            Etage::Filtre(f) => {
                f[0].passe_bas(v[0]);
                f[1].passe_bas(v[0]);
                f[2].passe_haut(v[1]);
                f[3].passe_haut(v[1])
            }
            _ => {}
        }
    }
}
/// Réunit tous les effets de gorge de la chaîne.
fn gorge<'a>(l: impl Iterator<Item = &'a Noeud>) -> Gorge {
    let mut g = Gorge::default();
    let mut plein = 1.0;
    let ajoute = |g: &mut Gorge, c: Couche| {
        if g.nc < MAX_COUCHES {
            g.couches[g.nc] = c;
            g.nc += 1
        }
    };
    for n in l {
        let v = n.valeurs;
        match n.modele.genre {
            Genre::Hauteur => {
                g.hauteur = (g.hauteur + v[0]).clamp(-30.0, 30.0);
                g.timbre = (g.timbre + v[1]).clamp(-14.0, 14.0);
                g.expression *= v[2];
                g.adapte = v[3].max(g.adapte);
                plein *= n.dosage
            }
            Genre::Tremblement => {
                g.vibrato = v[0];
                g.vibrato_hz = v[1]
            }
            Genre::Rauque => g.rauque = (g.rauque + v[0]).min(1.0),
            Genre::Souffle => g.souffle = (g.souffle + v[0]).min(1.0),
            Genre::Note => {
                g.monotone = v[0];
                g.note = v[1]
            }
            Genre::Chant => {
                g.chant = v[0];
                g.gamme = v[1] as usize;
                g.ton = v[2] as usize
            }
            Genre::Double => ajoute(
                &mut g,
                Couche {
                    volume: v[0],
                    hauteur: v[1],
                    timbre: v[2],
                    retard_ms: v[3],
                    flou: 0.0,
                },
            ),
            Genre::Foule => {
                let k = v[1].round().max(1.0);
                for i in 0..k as usize {
                    let s = [-1.0, 0.8, -0.45, 0.35, 0.1][i % 5];
                    let q = [0.55, 1.0, 0.3, 0.8, 0.15][i % 5];
                    ajoute(
                        &mut g,
                        Couche {
                            volume: v[0] * 0.75,
                            hauteur: s * v[2],
                            timbre: s * v[2] * 0.6 + 0.3,
                            retard_ms: 8.0 + q * v[3],
                            flou: 0.35,
                        },
                    )
                }
            }
            _ => {}
        }
    }
    g.expression = g.expression.clamp(0.0, 3.0);
    g.sec = 1.0 - plein;
    g
}

/// Limiteur doux : rien ne dépasse, même en criant dans le micro.
pub struct Limiteur {
    env: f32,
}
impl Limiteur {
    pub fn new() -> Self {
        Self { env: 0.0 }
    }
    pub fn tic(&mut self, x: f32) -> f32 {
        let a = x.abs();
        self.env = if a > self.env {
            a * 0.2 + self.env * 0.8
        } else {
            self.env * 0.99985
        };
        let g = if self.env > 0.7 { 0.7 / self.env } else { 1.0 };
        let y = x * g;
        if y.abs() > 0.8 {
            y.signum() * (0.8 + 0.17 * ((y.abs() - 0.8) / 0.17).tanh())
        } else {
            y
        }
    }
}

/// Coupe le souffle du micro quand on ne parle pas.
pub struct Porte {
    env: f32,
    g: f32,
    tenue: u32,
}
impl Porte {
    pub fn new() -> Self {
        Self {
            env: 0.0,
            g: 0.0,
            tenue: 0,
        }
    }
    pub fn tic(&mut self, x: f32, seuil_db: f32) -> f32 {
        self.env = (x.abs()).max(self.env * 0.9995);
        if self.env > 10f32.powf(seuil_db / 20.0) {
            self.tenue = 9600
        } else {
            self.tenue = self.tenue.saturating_sub(1)
        }
        let c = if self.tenue > 0 { 1.0 } else { 0.0 };
        self.g += (c - self.g) * if c > self.g { 0.01 } else { 0.0006 };
        x * self.g
    }
}
