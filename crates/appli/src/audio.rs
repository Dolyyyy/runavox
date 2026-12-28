//! Branchement aux cartes son. Le traitement tourne dans le fil du micro ; chaque sortie
//! a sa petite réserve et rattrape toute seule l'écart d'horloge entre les appareils.
use crate::{
    coeur::{Coeur, Ordre, Partage},
    noeuds::Recette,
    psola::FE,
};
use ringbuf::{HeapCons, HeapProd, HeapRb, traits::*};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering::Relaxed},
    mpsc::Receiver,
};

#[derive(Clone, PartialEq, Debug)]
pub struct Appareil {
    pub id: String,
    pub nom: String,
}
#[derive(Default, Clone)]
pub struct Liste {
    pub micros: Vec<Appareil>,
    pub sorties: Vec<Appareil>,
    pub micro_defaut: String,
    pub sortie_defaut: String,
}
impl Liste {
    /// Le câble virtuel : ce qu'on y joue ressort comme un micro dans le jeu.
    pub fn cable(&self) -> Option<&Appareil> {
        self.sorties.iter().find(|a| est_cable(&a.nom))
    }
    pub fn micro_normal(&self) -> String {
        normal(&self.micros, &self.micro_defaut)
    }
    pub fn casque_normal(&self) -> String {
        normal(&self.sorties, &self.sortie_defaut)
    }
}
/// L'appareil par défaut de Windows, sauf si c'est un câble virtuel.
fn normal(l: &[Appareil], d: &str) -> String {
    let ok = |a: &&Appareil| !virtuel(&a.nom);
    l.iter()
        .filter(ok)
        .find(|a| a.id == d)
        .or_else(|| l.iter().find(ok))
        .map(|a| a.id.clone())
        .unwrap_or_default()
}
pub fn virtuel(n: &str) -> bool {
    let m = n.to_lowercase();
    est_cable(n)
        || m.contains("cable output")
        || m.contains("voicemeeter")
        || m.contains("voicemod")
}
pub fn est_cable(n: &str) -> bool {
    let n = n.to_lowercase();
    n.contains("cable input")
        || n.contains("cable in ")
        || n.contains("vb-audio")
        || n.contains("voicemeeter input")
}

/// Lecture à vitesse variable d'une suite d'échantillons (cubique).
struct Relecteur {
    h: [f32; 4],
    t: f64,
}
impl Relecteur {
    fn new() -> Self {
        Self {
            h: [0.0; 4],
            t: 0.0,
        }
    }
    fn tic(&mut self, pas: f64, mut suivant: impl FnMut() -> f32) -> f32 {
        self.t += pas;
        while self.t >= 1.0 {
            self.t -= 1.0;
            self.h.rotate_left(1);
            self.h[3] = suivant()
        }
        let [a, b, c, d] = self.h;
        let t = self.t as f32;
        ((0.5 * (d - a) + 1.5 * (b - c)) * t + a - 2.5 * b + 2.0 * c - 0.5 * d) * t * t
            + 0.5 * (c - a) * t
            + b
    }
}

pub struct Sortie {
    r: HeapCons<f32>,
    lec: Relecteur,
    base: f64,
    moyen: f64,
    pret: bool,
    vise: f64,
}
impl Sortie {
    fn new(r: HeapCons<f32>, fe: u32, vise: usize) -> Self {
        Self {
            r,
            lec: Relecteur::new(),
            base: FE as f64 / fe as f64,
            moyen: vise as f64,
            pret: false,
            vise: vise as f64,
        }
    }
    /// Remplit `n` trames ; renvoie vrai si la réserve était vide.
    pub fn remplir(&mut self, n: usize, mut pose: impl FnMut(usize, f32)) {
        let plein = self.r.occupied_len() as f64;
        if !self.pret {
            if plein < self.vise {
                for i in 0..n {
                    pose(i, 0.0)
                }
                return;
            }
            self.pret = true;
            self.moyen = plein
        }
        // Trop de retard accumulé (PC figé un instant) : on saute au présent.
        if plein > self.vise * 4.0 + n as f64 * 2.0 {
            self.r.skip((plein - self.vise) as usize);
            self.moyen = self.vise
        }
        self.moyen += 0.02 * (plein - self.moyen);
        let pas =
            self.base * (1.0 + ((self.moyen - self.vise) / self.vise * 0.004).clamp(-0.004, 0.004));
        let mut vide = false;
        for i in 0..n {
            let r = &mut self.r;
            let v = self.lec.tic(pas, || {
                r.try_pop().unwrap_or_else(|| {
                    vide = true;
                    0.0
                })
            });
            pose(i, v)
        }
        if vide {
            self.pret = false
        }
    }
}

/// Reçoit le micro (n'importe quelle fréquence, n'importe quel nombre de canaux).
pub struct Entree {
    coeur: Coeur,
    lec: Relecteur,
    pas: f64,
    bloc: Vec<f32>,
    prets: Vec<f32>,
    j: Vec<f32>,
    k: Vec<f32>,
    vers_jeu: HeapProd<f32>,
    vers_casque: HeapProd<f32>,
}
impl Entree {
    pub fn recevoir(&mut self, mono: impl Iterator<Item = f32>) {
        if self.pas == 1.0 {
            self.bloc.extend(mono)
        } else {
            // On avance dans la source au fil des échantillons reçus.
            for x in mono {
                self.prets.push(x)
            }
            let mut i = 0;
            let total = self.prets.len();
            while ((total - i) as f64) > self.pas + 1.0 {
                let p = &self.prets;
                let v = self.lec.tic(self.pas, || {
                    let v = p[i];
                    i += 1;
                    v
                });
                self.bloc.push(v)
            }
            self.prets.drain(..i);
        }
        let d = std::time::Instant::now();
        let n = self.bloc.len();
        if n == 0 {
            return;
        }
        self.j.clear();
        self.k.clear();
        self.coeur.traiter(&self.bloc, &mut self.j, &mut self.k);
        self.bloc.clear();
        self.vers_jeu.push_slice(&self.j);
        self.vers_casque.push_slice(&self.k);
        self.coeur.partage.charge.store(
            (d.elapsed().as_secs_f32() / (n as f32 / FE) * 1000.0) as u32,
            Relaxed,
        );
    }
}

fn monter(
    ordres: Receiver<Ordre>,
    partage: Arc<Partage>,
    p: &Recette,
    fe_micro: u32,
    fe_jeu: u32,
    fe_casque: u32,
) -> (Entree, Sortie, Sortie) {
    let (pj, cj) = HeapRb::new(48000).split();
    let (pk, ck) = HeapRb::new(48000).split();
    let e = Entree {
        coeur: Coeur::new(ordres, partage, p),
        lec: Relecteur::new(),
        pas: fe_micro as f64 / FE as f64,
        bloc: Vec::with_capacity(9600),
        prets: Vec::with_capacity(9600),
        j: Vec::with_capacity(9600),
        k: Vec::with_capacity(9600),
        vers_jeu: pj,
        vers_casque: pk,
    };
    (
        e,
        Sortie::new(cj, fe_jeu, 960),
        Sortie::new(ck, fe_casque, 960),
    )
}

#[cfg(windows)]
mod carte {
    use super::*;
    use cpal::{
        Device, FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig,
        traits::{DeviceTrait, HostTrait, StreamTrait},
    };

    pub struct Flux {
        _s: Vec<Stream>,
        pub panne: Arc<AtomicBool>,
        pub avis: Option<String>,
    }

    pub fn lister() -> Liste {
        let h = cpal::default_host();
        let nom = |d: &Device| {
            d.description()
                .map(|x| {
                    let n = x.name().to_string();
                    match x.driver() {
                        Some(p) if !n.contains(p) && !n.contains('(') => format!("{n} ({p})"),
                        _ => n,
                    }
                })
                .unwrap_or_else(|_| "Appareil inconnu".into())
        };
        let f = |l: Vec<Device>| {
            l.iter()
                .filter_map(|d| {
                    Some(Appareil {
                        id: d.id().ok()?.to_string(),
                        nom: nom(d),
                    })
                })
                .collect()
        };
        let q = |d: Option<Device>| {
            d.and_then(|d| d.id().ok())
                .map(|i| i.to_string())
                .unwrap_or_default()
        };
        Liste {
            micros: h
                .input_devices()
                .map(|d| f(d.collect()))
                .unwrap_or_default(),
            sorties: h
                .output_devices()
                .map(|d| f(d.collect()))
                .unwrap_or_default(),
            micro_defaut: q(h.default_input_device()),
            sortie_defaut: q(h.default_output_device()),
        }
    }
    fn trouver(id: &str) -> Option<Device> {
        if id.is_empty() {
            return None;
        }
        cpal::default_host().device_by_id(&id.parse().ok()?)
    }

    fn micro<T: SizedSample + Send + 'static>(
        d: &Device,
        c: StreamConfig,
        mut e: Entree,
        panne: Arc<AtomicBool>,
    ) -> Result<Stream, cpal::Error>
    where
        f32: FromSample<T>,
    {
        let n = c.channels as usize;
        d.build_input_stream(
            c,
            move |b: &[T], _: &_| {
                e.recevoir(b.chunks(n).map(|x| {
                    x.iter().map(|v| f32::from_sample(*v)).sum::<f32>()
                        / if n > 2 { 1.0 } else { n as f32 }
                }))
            },
            move |e| grave(e, &panne),
            None,
        )
    }
    fn haut<T: SizedSample + FromSample<f32> + Send + 'static>(
        d: &Device,
        c: StreamConfig,
        mut s: Sortie,
        panne: Arc<AtomicBool>,
    ) -> Result<Stream, cpal::Error> {
        let n = c.channels as usize;
        d.build_output_stream(
            c,
            move |b: &mut [T], _: &_| {
                let t = b.len() / n;
                s.remplir(t, |i, v| {
                    for (k, x) in b[i * n..(i + 1) * n].iter_mut().enumerate() {
                        *x = T::from_sample(if k < 2 { v } else { 0.0 })
                    }
                })
            },
            move |e| grave(e, &panne),
            None,
        )
    }
    fn grave(e: cpal::Error, panne: &AtomicBool) {
        use cpal::ErrorKind::*;
        if !matches!(e.kind(), DeviceChanged | Xrun | RealtimeDenied) {
            panne.store(true, Relaxed)
        }
    }
    macro_rules! selon { ($f:expr, $g:ident, $($a:expr),*) => { match $f { SampleFormat::F32 => $g::<f32>($($a),*), SampleFormat::I16 => $g::<i16>($($a),*), SampleFormat::I32 => $g::<i32>($($a),*), SampleFormat::U8 => $g::<u8>($($a),*), SampleFormat::F64 => $g::<f64>($($a),*), _ => $g::<i16>($($a),*) } } }

    pub fn ouvrir(
        m: &str,
        jeu: &str,
        casque: &str,
        ordres: Receiver<Ordre>,
        partage: Arc<Partage>,
        p: &Recette,
    ) -> Result<Flux, String> {
        let mut avis = None;
        let dm =
            trouver(m).ok_or("Aucun micro trouvé. Branche-en un, puis clique sur Actualiser.")?;
        let cm = dm.default_input_config().map_err(|_| "Ce micro refuse de s'ouvrir. Vérifie que Windows autorise le micro (Paramètres, Confidentialité, Microphone).")?;
        let dj = trouver(jeu);
        let dc = trouver(casque);
        let cj = dj.as_ref().and_then(|d| d.default_output_config().ok());
        let cc = dc.as_ref().and_then(|d| d.default_output_config().ok());
        let (e, sj, sc) = monter(
            ordres,
            partage,
            p,
            cm.sample_rate(),
            cj.as_ref().map_or(48000, |c| c.sample_rate()),
            cc.as_ref().map_or(48000, |c| c.sample_rate()),
        );
        let panne = Arc::new(AtomicBool::new(false));
        let mut s = vec![];
        let err = |q: &str, e: cpal::Error| match e.kind() {
            cpal::ErrorKind::DeviceBusy => format!("{q} est déjà pris par une autre application."),
            cpal::ErrorKind::PermissionDenied => {
                format!("{q} : accès refusé par Windows (Paramètres, Confidentialité, Microphone).")
            }
            _ => format!("{q} ne s'ouvre pas : {e}"),
        };
        if let (Some(d), Some(c)) = (&dj, &cj) {
            let f = c.sample_format();
            match selon!(f, haut, d, c.clone().into(), sj, panne.clone()).and_then(|x| {
                x.play()?;
                Ok(x)
            }) {
                Ok(x) => s.push(x),
                Err(e) => avis = Some(err("Le micro virtuel", e)),
            }
        }
        if let (Some(d), Some(c)) = (&dc, &cc) {
            let f = c.sample_format();
            match selon!(f, haut, d, c.clone().into(), sc, panne.clone()).and_then(|x| {
                x.play()?;
                Ok(x)
            }) {
                Ok(x) => s.push(x),
                Err(e) => avis = Some(err("Le casque", e)),
            }
        }
        let f = cm.sample_format();
        let x =
            selon!(f, micro, &dm, cm.into(), e, panne.clone()).map_err(|e| err("Le micro", e))?;
        x.play().map_err(|e| err("Le micro", e))?;
        s.push(x);
        Ok(Flux { _s: s, panne, avis })
    }
}

/// Hors Windows : fausses cartes son, alimentées par un fichier. Sert aux essais.
#[cfg(not(windows))]
mod carte {
    use super::*;
    pub struct Flux {
        fin: Arc<AtomicBool>,
        pub panne: Arc<AtomicBool>,
        pub avis: Option<String>,
    }
    impl Drop for Flux {
        fn drop(&mut self) {
            self.fin.store(true, Relaxed)
        }
    }
    pub fn lister() -> Liste {
        let a = |n: &str| Appareil {
            id: n.into(),
            nom: n.into(),
        };
        let mut s = vec![a("Casque (essai)"), a("Haut-parleurs (essai)")];
        if std::env::var("SANS_CABLE").is_err() {
            s.push(a("CABLE Input (VB-Audio Virtual Cable)"))
        }
        Liste {
            micros: vec![
                a("CABLE Output (VB-Audio Virtual Cable)"),
                a("Microphone (essai)"),
            ],
            sorties: s,
            micro_defaut: "CABLE Output (VB-Audio Virtual Cable)".into(),
            sortie_defaut: "Casque (essai)".into(),
        }
    }
    pub fn ouvrir(
        _: &str,
        _: &str,
        _: &str,
        ordres: Receiver<Ordre>,
        partage: Arc<Partage>,
        p: &Recette,
    ) -> Result<Flux, String> {
        let (mut e, mut a, mut b) = monter(ordres, partage, p, 48000, 48000, 48000);
        let fin = Arc::new(AtomicBool::new(false));
        let f = fin.clone();
        let src: Vec<f32> = std::env::var("MICRO")
            .ok()
            .and_then(|f| hound::WavReader::open(f).ok())
            .map(|mut r| {
                r.samples::<i16>()
                    .map(|s| s.unwrap_or(0) as f32 / 32768.0)
                    .collect()
            })
            .unwrap_or_else(|| vec![0.0; 48000]);
        std::thread::spawn(move || {
            let mut i = 0;
            while !f.load(Relaxed) {
                let b2: Vec<f32> = (0..480).map(|k| src[(i + k) % src.len()]).collect();
                i += 480;
                e.recevoir(b2.into_iter());
                a.remplir(480, |_, _| {});
                b.remplir(480, |_, _| {});
                std::thread::sleep(std::time::Duration::from_millis(10))
            }
        });
        Ok(Flux {
            fin,
            panne: Default::default(),
            avis: None,
        })
    }
}
pub use carte::{Flux, lister, ouvrir};

/// Simule des cartes son aux horloges décalées et compte les trous (`--horloges`).
pub fn essai_horloges() {
    for (fm, fs, derive) in [
        (48000u32, 48000u32, 1.0f64),
        (44100, 48000, 1.0003),
        (16000, 44100, 0.9997),
        (48000, 96000, 1.0005),
    ] {
        let (_t, r) = std::sync::mpsc::channel();
        let q = Partage::new();
        q.anti_bruit.store(false, Relaxed);
        q.set_porte_db(-80.0);
        let (mut e, mut s, _c) = monter(r, q, &Recette::default(), fm, fs, 48000);
        let (mut te, mut ts, mut ph) = (0f64, 0f64, 0f64);
        let (mut trous, mut coupe, mut max, mut som, mut nb) =
            (0u32, false, 0usize, 0usize, 0usize);
        let ne = fm as usize / 100;
        let ns = fs as usize / 100;
        let mut hist: Vec<f32> = vec![];
        while te < 120.0 {
            if te <= ts {
                let b: Vec<f32> = (0..ne)
                    .map(|_| {
                        ph += 440.0 / fm as f64;
                        (ph * std::f64::consts::TAU).sin() as f32 * 0.3
                    })
                    .collect();
                e.recevoir(b.into_iter());
                te += 0.01
            } else {
                let l = s.r.occupied_len();
                max = max.max(l);
                som += l;
                nb += 1;
                let etait = s.pret;
                s.remplir(ns, |_, v| {
                    if ts > 20.0 && ts < 21.0 {
                        hist.push(v)
                    }
                });
                if etait && !s.pret {
                    trous += 1;
                    coupe = true
                }
                ts += 0.01 * derive
            }
        }
        let _ = coupe;
        let z = hist
            .windows(2)
            .filter(|w| w[0] <= 0.0 && w[1] > 0.0)
            .count() as f32
            / (hist.len() as f32 / fs as f32);
        println!(
            "micro {fm} -> sortie {fs}, derive {derive} : {trous} trous en 2 min, reserve moyenne {:.0} ms, max {:.0} ms, note {z:.0} Hz (440 attendu)",
            som as f32 / nb as f32 / 48.0,
            max as f32 / 48.0
        );
    }
}
