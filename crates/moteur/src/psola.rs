//! Changement de voix par recollage de périodes (PSOLA). On découpe la voix période par
//! période puis on les repose plus serrées (aigu) ou plus espacées (grave). Le timbre,
//! c'est-à-dire la taille apparente du personnage, se règle à part en étirant chaque période.
use std::{
    collections::VecDeque,
    sync::atomic::{AtomicU32, Ordering::Relaxed},
};

pub const MAX_COUCHES: usize = 6;
/// Une voix de plus, réglée par rapport à la voix transformée.
#[derive(Clone, Copy, Default)]
pub struct Couche {
    pub hauteur: f32,
    pub timbre: f32,
    pub volume: f32,
    pub retard_ms: f32,
    pub flou: f32,
}
/// Tous les effets de gorge réunis.
#[derive(Clone, Copy)]
pub struct Gorge {
    pub hauteur: f32,
    pub timbre: f32,
    pub expression: f32,
    pub adapte: f32,
    pub monotone: f32,
    pub note: f32,
    pub chant: f32,
    pub gamme: usize,
    pub ton: usize,
    pub vibrato: f32,
    pub vibrato_hz: f32,
    pub souffle: f32,
    pub rauque: f32,
    pub sec: f32,
    pub couches: [Couche; MAX_COUCHES],
    pub nc: usize,
}
impl Default for Gorge {
    fn default() -> Self {
        Self {
            hauteur: 0.0,
            timbre: 0.0,
            expression: 1.0,
            adapte: 0.0,
            monotone: 0.0,
            note: 110.0,
            chant: 0.0,
            gamme: 0,
            ton: 0,
            vibrato: 0.0,
            vibrato_hz: 5.0,
            souffle: 0.0,
            rauque: 0.0,
            sec: 0.0,
            couches: [Couche::default(); MAX_COUCHES],
            nc: 0,
        }
    }
}

/// Hauteur habituelle de la personne qui parle (Hz), apprise en parlant et gardée d'une voix à
/// l'autre : l'expression et l'adaptation se règlent autour d'elle.
static HABITUDE: AtomicU32 = AtomicU32::new(0);
static APPRIS: AtomicU32 = AtomicU32::new(1);
pub fn habitude() -> f32 {
    let h = f32::from_bits(HABITUDE.load(Relaxed));
    if (60.0..=500.0).contains(&h) {
        h
    } else {
        REFERENCE
    }
}
pub fn fixer_habitude(h: f32) {
    HABITUDE.store(h.to_bits(), Relaxed);
    APPRIS.store(1250, Relaxed)
}
/// Vite au début, puis très lentement.
fn apprendre(f0: f32) {
    let k = (1.0 / APPRIS.fetch_add(1, Relaxed) as f32).clamp(0.0008, 0.05);
    let h = habitude();
    HABITUDE.store((h * (f0 / h).powf(k)).to_bits(), Relaxed)
}
/// Les personnages sont réglés pour cette hauteur-là.
const REFERENCE: f32 = 118.0;
const GAMMES: [&[i32]; 4] = [
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    &[0, 2, 4, 5, 7, 9, 11],
    &[0, 2, 3, 5, 7, 8, 10],
    &[0, 3, 5, 7, 10],
];
fn accroche(f: f32, gamme: usize, ton: usize) -> f32 {
    let n = 69.0 + 12.0 * (f / 440.0).log2();
    let g = GAMMES[gamme.min(3)];
    let mut mieux = n;
    let mut d = f32::MAX;
    let base = (n / 12.0).floor() as i32 - 1;
    for o in base..=base + 2 {
        for k in g {
            let x = (o * 12 + k + ton as i32) as f32;
            if (x - n).abs() < d {
                d = (x - n).abs();
                mieux = x
            }
        }
    }
    440.0 * 2f32.powf((mieux - 69.0) / 12.0)
}

pub const FE: f32 = 48000.0;
/// Retard ajouté par le changement de voix, en échantillons (40 ms).
pub const RETARD: usize = 1920;
const N: usize = 16384;
const MASQUE: usize = N - 1;
const PMIN: f32 = FE / 480.0;
const PMAX: f32 = FE / 72.0;
const P_SOURDE: f32 = 240.0;
const PAS_DETECTION: u64 = 256;
const DEC: usize = 4;
const FEN: usize = 360; // 30 ms à 12 kHz

#[derive(Clone, Copy)]
struct Marque {
    pos: f64,
    periode: f32,
    voisee: bool,
}

#[derive(Clone, Copy)]
struct Tete {
    prochain: f64,
    pair: bool,
}

pub struct Psola {
    entree: Vec<f32>,
    sortie: Vec<f32>,
    dec: VecDeque<f32>,
    acc: f32,
    nacc: usize,
    lisse: f32,
    n: u64,
    marques: VecDeque<Marque>,
    periode: f32,
    voisee: bool,
    tetes: [Tete; MAX_COUCHES + 1],
    phase_vib: f32,
    alea: u32,
    t: f32,
    chante: [f32; MAX_COUCHES + 1],
    pub f0: f32,
}

fn hasard(g: &mut u32) -> f32 {
    *g ^= *g << 13;
    *g ^= *g >> 17;
    *g ^= *g << 5;
    *g as f32 / u32::MAX as f32
}
pub fn ratio(demi_tons: f32) -> f32 {
    2f32.powf(demi_tons / 12.0)
}

impl Psola {
    pub fn new() -> Self {
        Self {
            entree: vec![0.0; N],
            sortie: vec![0.0; N],
            dec: VecDeque::from(vec![0.0; FEN * 2]),
            acc: 0.0,
            nacc: 0,
            lisse: 0.0,
            n: 0,
            marques: VecDeque::from(vec![Marque {
                pos: 0.0,
                periode: P_SOURDE,
                voisee: false,
            }]),
            periode: P_SOURDE,
            voisee: false,
            tetes: [Tete {
                prochain: 0.0,
                pair: false,
            }; MAX_COUCHES + 1],
            phase_vib: 0.0,
            alea: 0x1234_5678,
            t: 0.0,
            chante: [0.0; MAX_COUCHES + 1],
            f0: 0.0,
        }
    }

    fn lire(&self, p: f64) -> f32 {
        if p < 1.0 {
            return 0.0;
        }
        let i = p.floor() as usize;
        let t = (p - i as f64) as f32;
        let (a, b, c, d) = (
            self.entree[(i - 1) & MASQUE],
            self.entree[i & MASQUE],
            self.entree[(i + 1) & MASQUE],
            self.entree[(i + 2) & MASQUE],
        );
        let c1 = 0.5 * (c - a);
        let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
        let c3 = 0.5 * (d - a) + 1.5 * (b - c);
        ((c3 * t + c2) * t + c1) * t + b
    }

    /// Hauteur de la voix : corrélation normalisée (méthode McLeod) sur 30 ms.
    fn detecter(&mut self) {
        self.dec.make_contiguous();
        let d = self.dec.as_slices().0;
        let total = d.len();
        let lmin = (PMIN / DEC as f32) as usize;
        let lmax = (PMAX / DEC as f32) as usize + 1;
        let b = &d[total - FEN..];
        let eb: f32 = b.iter().map(|x| x * x).sum();
        if eb / (FEN as f32) < 1e-7 {
            self.voisee = false;
            self.f0 = 0.0;
            return;
        }
        let mut c = [0f32; 200];
        let mut ea: f32 = d[total - FEN - (lmin - 1)..total - (lmin - 1)]
            .iter()
            .map(|x| x * x)
            .sum();
        for l in lmin - 1..=lmax + 1 {
            let deb = total - FEN - l;
            let a = &d[deb..deb + FEN];
            let xy: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
            c[l] = 2.0 * xy / (ea + eb + 1e-9);
            if deb > 0 {
                ea += d[deb - 1] * d[deb - 1] - d[deb + FEN - 1] * d[deb + FEN - 1]
            }
        }
        let pic = |l: usize| c[l] > c[l - 1] && c[l] >= c[l + 1];
        let max = (lmin..=lmax)
            .filter(|&l| pic(l))
            .map(|l| c[l])
            .fold(0.0, f32::max);
        let seuil = if self.voisee { 0.45 } else { 0.6 };
        if max < seuil {
            self.voisee = false;
            self.f0 = 0.0;
            return;
        }
        let l = (lmin..=lmax)
            .find(|&l| pic(l) && c[l] > 0.87 * max)
            .unwrap_or(lmin);
        let (a, m, z) = (c[l - 1], c[l], c[l + 1]);
        let frac = 0.5 * (a - z) / (a - 2.0 * m + z - 1e-9);
        self.periode = ((l as f32 + frac.clamp(-0.5, 0.5)) * DEC as f32).clamp(PMIN, PMAX);
        self.voisee = true;
        self.f0 = FE / self.periode;
        apprendre(self.f0);
    }

    /// Pose les repères de période sur l'entrée, calés les uns sur les autres.
    fn marquer(&mut self) {
        loop {
            let m = *self.marques.back().unwrap();
            let p = if self.voisee { self.periode } else { P_SOURDE };
            let vise = m.pos + p as f64;
            if vise + 1.25 * p as f64 + 4.0 > self.n as f64 {
                break;
            }
            let mut pos = vise;
            if self.voisee {
                let jeu = (p * if m.voisee { 0.18 } else { 0.5 }) as i64;
                let demi = (p * 0.5) as i64;
                let pas = 3;
                let mut mieux = f32::MIN;
                let base = vise.round() as i64;
                let prec = m.pos.round() as i64;
                let e = |i: i64| {
                    if i < 0 {
                        0.0
                    } else {
                        self.entree[i as usize & MASQUE]
                    }
                };
                let mut d = -jeu;
                while d <= jeu {
                    let c = base + d;
                    let score = if m.voisee {
                        let (mut xy, mut xx, mut yy) = (0.0, 1e-9, 1e-9);
                        let mut k = -demi;
                        while k <= demi {
                            let (x, y) = (e(prec + k), e(c + k));
                            xy += x * y;
                            xx += x * x;
                            yy += y * y;
                            k += pas
                        }
                        xy / (xx * yy as f32).sqrt() - 0.1 * (d as f32 / jeu.max(1) as f32).abs()
                    } else {
                        (-8..=8).map(|k| e(c + k).abs()).sum::<f32>()
                    };
                    if score > mieux {
                        mieux = score;
                        pos = c as f64
                    }
                    d += 2;
                }
            }
            self.marques.push_back(Marque {
                pos,
                periode: if self.voisee && m.voisee {
                    (pos - m.pos) as f32
                } else {
                    p
                }
                .clamp(PMIN * 0.8, PMAX * 1.2),
                voisee: self.voisee,
            });
            if self.marques.len() > 160 {
                self.marques.pop_front();
            }
        }
    }

    fn poser(&mut self, i: usize, p: &Gorge, fin: f64) {
        let hab = habitude();
        let ecart = 12.0 * (REFERENCE / hab).log2() * p.adapte;
        // Une voix de femme vient aussi d'un corps plus petit : on corrige un peu la taille avec.
        let (h, t) = (p.hauteur + ecart, p.timbre + ecart * 0.27);
        let (dh, dt, vol, ret, flou) = if i == 0 {
            (0.0, 0.0, 1.0, 0.0, 0.0)
        } else {
            let c = p.couches[i - 1];
            (
                c.hauteur,
                c.timbre,
                c.volume,
                c.retard_ms * 0.001 * FE,
                c.flou,
            )
        };
        let f = ratio(t + dt);
        if self.tetes[i].prochain + 4000.0 < fin {
            self.tetes[i].prochain = fin
        }
        while self.tetes[i].prochain <= fin {
            let c = self.tetes[i].prochain;
            let mut k = self.marques.len() - 1;
            while k > 0 && (self.marques[k - 1].pos - c).abs() <= (self.marques[k].pos - c).abs() {
                k -= 1
            }
            let m = self.marques[k];
            let vib = if p.vibrato > 0.0 {
                ratio(p.vibrato * (self.phase_vib * std::f32::consts::TAU).sin())
            } else {
                1.0
            };
            let (mut pas, mut demi, mut g) = if m.voisee {
                let brut = FE / m.periode;
                let mut f0 =
                    brut * (brut / hab).powf(p.expression - 1.0).clamp(0.4, 2.5) * ratio(h);
                if p.monotone > 0.0 {
                    f0 *= (p.note / f0).powf(p.monotone)
                }
                if p.chant > 0.0 {
                    let but = accroche(f0, p.gamme, p.ton);
                    let c = &mut self.chante[i];
                    *c = if (*c - but).abs() > but * 0.4 {
                        but
                    } else {
                        *c + 0.35 * (but - *c)
                    };
                    f0 *= (*c / f0).powf(p.chant)
                }
                f0 *= ratio(dh);
                if flou > 0.0 {
                    f0 *= ratio(
                        flou * ((self.t * (0.31 + 0.13 * i as f32) + i as f32 * 0.37)
                            * std::f32::consts::TAU)
                            .sin(),
                    )
                }
                let ps = (FE / (f0 * vib)).clamp(40.0, 2400.0);
                let demi = (m.periode / f).min(RETARD as f32 * 0.52);
                (ps, demi, (ps / demi).sqrt().clamp(0.45, 1.5))
            } else {
                (m.periode, m.periode, 1.0)
            };
            // Voix soufflée : mêmes grains, mais posés au hasard et de signe aléatoire.
            let chuchote = p.souffle > 0.0 && hasard(&mut self.alea) < p.souffle;
            if chuchote && m.voisee {
                demi = demi.min(150.0);
                let moyen = 60.0;
                pas = moyen * (0.4 + 1.2 * hasard(&mut self.alea));
                g = 0.55
                    * if hasard(&mut self.alea) < 0.5 {
                        -1.0
                    } else {
                        1.0
                    };
            }
            // Voix rauque : une période sur deux plus faible, et des repères qui tremblent.
            let mut centre = c;
            if p.rauque > 0.0 && m.voisee && !chuchote {
                self.tetes[i].pair = !self.tetes[i].pair;
                if self.tetes[i].pair {
                    g *= 1.0 - 0.75 * p.rauque
                }
                centre += ((hasard(&mut self.alea) - 0.5) * 0.14 * p.rauque * pas) as f64;
                g *= 1.0 + 0.25 * p.rauque;
            }
            g *= vol;
            let (a, z) = (
                (centre - demi as f64).ceil() as i64,
                (centre + demi as f64).floor() as i64,
            );
            for s in a..=z {
                let d = (s as f64 - centre) as f32;
                let w = 0.5 + 0.5 * (std::f32::consts::PI * d / demi).cos();
                let v = self.lire(m.pos + (d * f) as f64);
                let o = s + ret as i64;
                if o >= 0 {
                    self.sortie[o as usize & MASQUE] += v * w * g
                }
            }
            self.tetes[i].prochain = c + pas as f64;
        }
    }

    pub fn traiter(&mut self, bloc: &mut [f32], p: &Gorge) {
        for x in bloc.iter_mut() {
            self.entree[self.n as usize & MASQUE] = *x;
            self.lisse += 0.11 * (*x - self.lisse); // ~900 Hz : assez pour suivre la hauteur
            self.acc += self.lisse;
            self.nacc += 1;
            if self.nacc == DEC {
                self.dec.pop_front();
                self.dec.push_back(self.acc / DEC as f32);
                self.acc = 0.0;
                self.nacc = 0
            }
            self.n += 1;
            self.phase_vib = (self.phase_vib + p.vibrato_hz / FE).fract();
            self.t = (self.t + 1.0 / FE) % 3600.0;
            if self.n % PAS_DETECTION == 0 {
                self.detecter();
            }
            if self.n % 64 == 0 {
                self.marquer();
                // Il faut avoir posé tous les grains qui touchent les 64 prochains échantillons.
                let fin = self.n as f64 - RETARD as f64 + 64.0 + RETARD as f64 * 0.53;
                for i in 0..=p.nc.min(MAX_COUCHES) {
                    self.poser(i, p, fin)
                }
            }
            *x = if self.n > RETARD as u64 {
                let o = (self.n as usize - RETARD) & MASQUE;
                let v = self.sortie[o];
                self.sortie[o] = 0.0;
                v * (1.0 - p.sec) + self.entree[o] * p.sec
            } else {
                0.0
            };
        }
    }
}
