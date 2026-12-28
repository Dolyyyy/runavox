//! Ce qui tourne dans le fil audio : micro -> nettoyage -> voix -> bruitages -> sorties.
use crate::{
    effets::{Chaine, Limiteur, Porte},
    noeuds::Recette,
    phrase::{self, Etape, Lecture as Temoin},
    sons::Echantillon,
};
use nnnoiseless::DenoiseState;
use std::{
    collections::VecDeque,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        mpsc::Receiver,
    },
};

pub enum Ordre {
    Voix(Box<Chaine>), // nouvelle chaîne, prête à jouer : on fond l'ancienne dedans
    Regler(Recette),   // même chaîne, réglages changés en direct
    Jouer {
        id: String,
        son: Echantillon,
        volume: f32,
        boucle: bool,
    },
    Volume {
        id: String,
        volume: f32,
    },
    Arreter(Option<String>),
    /// Commence à enregistrer la phrase témoin dans cette réserve, prête d'avance.
    Enregistrer(Vec<f32>),
    /// Arrête l'enregistrement et rend la phrase dans `Partage::phrase_dite`.
    FinEnregistrer,
    JouerPhrase(Box<Temoin>),
    CouperPhrase,
}

/// Interrupteurs et compteurs partagés avec l'interface, sans jamais bloquer le son.
pub struct Partage {
    pub actif: AtomicBool,
    pub ecoute: AtomicBool,
    pub muet: AtomicBool,
    pub anti_bruit: AtomicBool,
    pub sons_micro: AtomicBool,
    vol_micro: AtomicU32,
    vol_ecoute: AtomicU32,
    vol_sons: AtomicU32,
    porte_db: AtomicU32,
    niv_e: AtomicU32,
    niv_s: AtomicU32,
    /// Où en est la phrase témoin (`phrase::Etape`), et à combien d'échantillons.
    pub phrase_etape: AtomicU32,
    pub phrase_position: AtomicU32,
    pub charge: AtomicU32,
    pub recus: AtomicU32,
    pub jouent: std::sync::Mutex<Vec<(String, f32)>>,
    /// Phrase qui vient d'être enregistrée, à ranger par l'état de l'appli.
    pub phrase_dite: std::sync::Mutex<Option<Vec<f32>>>,
}
macro_rules! reel { ($($n:ident $s:ident)*) => { $( pub fn $n(&self) -> f32 { f32::from_bits(self.$n.load(Relaxed)) } pub fn $s(&self, v: f32) { self.$n.store(v.to_bits(), Relaxed) } )* } }
impl Partage {
    pub fn new() -> Arc<Self> {
        let f = |v: f32| AtomicU32::new(v.to_bits());
        Arc::new(Self {
            actif: true.into(),
            ecoute: false.into(),
            muet: false.into(),
            anti_bruit: true.into(),
            sons_micro: true.into(),
            vol_micro: f(1.0),
            vol_ecoute: f(0.8),
            vol_sons: f(0.7),
            porte_db: f(-50.0),
            niv_e: f(0.0),
            niv_s: f(0.0),
            phrase_etape: 0.into(),
            phrase_position: 0.into(),
            charge: 0.into(),
            recus: 0.into(),
            jouent: Default::default(),
            phrase_dite: Default::default(),
        })
    }
    reel! { vol_micro set_vol_micro vol_ecoute set_vol_ecoute vol_sons set_vol_sons porte_db set_porte_db niv_e set_niv_e niv_s set_niv_s }
}

struct Lecture {
    id: String,
    son: Echantillon,
    i: usize,
    vol: f32,
    vise: f32,
    boucle: bool,
    fin: bool,
}

pub struct Coeur {
    ordres: Receiver<Ordre>,
    pub partage: Arc<Partage>,
    voix: Box<Chaine>,
    ancienne: Option<(Box<Chaine>, usize)>,
    melange: f32,
    bruit: Box<DenoiseState<'static>>,
    be: Vec<f32>,
    bs: VecDeque<f32>,
    porte: Porte,
    lim: Limiteur,
    lim2: Limiteur,
    joue: Vec<Lecture>,
    enregistre: bool,
    dite: Vec<f32>,
    temoin: Option<Box<Temoin>>,
    /// Lecture remplacée, le temps de son fondu.
    temoin_sortant: Option<Box<Temoin>>,
    pour_casque: Vec<f32>,
    pour_jeu: Vec<f32>,
    brouillon: Vec<f32>,
    g_muet: f32,
    g_ec: f32,
    tic: u32,
    a: Vec<f32>,
    b: Vec<f32>,
}
const FONDU: usize = 4800;

impl Coeur {
    pub fn new(ordres: Receiver<Ordre>, partage: Arc<Partage>, p: &Recette) -> Self {
        Self {
            ordres,
            partage,
            voix: Box::new(Chaine::new(p)),
            ancienne: None,
            melange: 1.0,
            bruit: DenoiseState::new(),
            be: Vec::with_capacity(480),
            bs: VecDeque::from(vec![0.0; 480]),
            porte: Porte::new(),
            lim: Limiteur::new(),
            lim2: Limiteur::new(),
            joue: vec![],
            enregistre: false,
            dite: vec![],
            temoin: None,
            temoin_sortant: None,
            pour_casque: Vec::with_capacity(4096),
            pour_jeu: Vec::with_capacity(4096),
            brouillon: Vec::with_capacity(4096),
            g_muet: 1.0,
            g_ec: 0.0,
            tic: 0,
            a: vec![],
            b: vec![],
        }
    }

    fn lire_ordres(&mut self) {
        while let Ok(o) = self.ordres.try_recv() {
            match o {
                Ordre::Voix(c) => self.ancienne = Some((std::mem::replace(&mut self.voix, c), 0)),
                Ordre::Regler(r) => {
                    self.voix.regler(&r);
                    if let Some(t) = &mut self.temoin {
                        t.regler(&r)
                    }
                }
                Ordre::Jouer {
                    id,
                    son,
                    volume,
                    boucle,
                } => {
                    for l in &mut self.joue {
                        if l.id == id {
                            l.fin = true
                        }
                    }
                    if self.joue.len() < 24 {
                        self.joue.push(Lecture {
                            id,
                            son,
                            i: 0,
                            vol: volume,
                            vise: volume,
                            boucle,
                            fin: false,
                        })
                    }
                }
                Ordre::Volume { id, volume } => {
                    for l in &mut self.joue {
                        if l.id == id {
                            l.vise = volume
                        }
                    }
                }
                Ordre::Arreter(q) => {
                    for l in &mut self.joue {
                        if q.as_ref().is_none_or(|q| *q == l.id) {
                            l.fin = true
                        }
                    }
                }
                Ordre::Enregistrer(reserve) => {
                    self.couper_phrase();
                    self.dite = reserve;
                    self.enregistre = true
                }
                Ordre::FinEnregistrer => self.rendre_phrase(),
                Ordre::JouerPhrase(t) => {
                    self.couper_phrase();
                    self.temoin = Some(t)
                }
                Ordre::CouperPhrase => self.couper_phrase(),
            }
        }
    }

    fn couper_phrase(&mut self) {
        if let Some(mut t) = self.temoin.take() {
            t.couper();
            self.temoin_sortant = Some(t)
        }
    }

    fn rendre_phrase(&mut self) {
        if std::mem::take(&mut self.enregistre)
            && let Ok(mut p) = self.partage.phrase_dite.try_lock()
        {
            *p = Some(std::mem::take(&mut self.dite))
        }
    }

    /// Enregistre `micro` (la voix nue) si besoin, et prépare ce que la phrase témoin fait entendre.
    fn suivre_phrase(&mut self, micro: &[f32]) {
        if self.enregistre {
            let reste = phrase::DUREE_MAX - self.dite.len();
            self.dite.extend_from_slice(&micro[..micro.len().min(reste)]);
            if self.dite.len() >= phrase::DUREE_MAX {
                self.rendre_phrase()
            }
        }
        for b in [&mut self.pour_casque, &mut self.pour_jeu] {
            b.clear();
            b.resize(micro.len(), 0.0)
        }
        for place in [&mut self.temoin, &mut self.temoin_sortant] {
            let Some(t) = place else { continue };
            let vers = if t.en_jeu {
                &mut self.pour_jeu
            } else {
                &mut self.pour_casque
            };
            if !t.jouer(vers, &mut self.brouillon) {
                *place = None
            }
        }
        let (etape, position) = match &self.temoin {
            _ if self.enregistre => (Etape::Enregistre, self.dite.len()),
            Some(t) => (Etape::Joue, t.position()),
            None => (Etape::Repos, 0),
        };
        self.partage.phrase_etape.store(etape as u32, Relaxed);
        self.partage.phrase_position.store(position as u32, Relaxed)
    }

    /// `micro` : son du micro. `jeu` : ce qui part au jeu. `casque` : ce qu'on entend soi-même.
    pub fn traiter(&mut self, micro: &[f32], jeu: &mut Vec<f32>, casque: &mut Vec<f32>) {
        self.lire_ordres();
        let q = self.partage.clone();
        let n = micro.len();
        q.recus.fetch_add(n as u32, Relaxed);
        let vm = q.vol_micro();
        let seuil = q.porte_db();
        let mut a = std::mem::take(&mut self.a);
        a.clear();
        let ab = q.anti_bruit.load(Relaxed);
        let mut pic = 0f32;
        for &x in micro {
            let x = if x.is_finite() { x * vm } else { 0.0 };
            pic = pic.max(x.abs());
            let x = if ab {
                self.be.push(x * 32768.0);
                if self.be.len() == 480 {
                    let mut o = [0f32; 480];
                    self.bruit.process_frame(&mut o, &self.be);
                    self.be.clear();
                    self.bs.extend(o.iter().map(|v| v / 32768.0))
                }
                self.bs.pop_front().unwrap_or(0.0)
            } else {
                x
            };
            a.push(if seuil > -79.0 {
                self.porte.tic(x, seuil)
            } else {
                x
            });
        }
        let actif = q.actif.load(Relaxed);
        let muet = q.muet.load(Relaxed);
        let mut b = std::mem::take(&mut self.b);
        b.clear();
        b.extend_from_slice(&a);
        self.suivre_phrase(&b);
        // La voix nue reste prête : on rebascule dessus sans trou.
        let mut v = a;
        let mut vieux = None;
        if let Some((c, _)) = &mut self.ancienne {
            let mut w = v.clone();
            c.traiter(&mut w);
            vieux = Some(w)
        }
        self.voix.traiter(&mut v);
        if let (Some(w), Some((_, k))) = (&vieux, &mut self.ancienne) {
            // La nouvelle voix a besoin de 40 ms pour se remplir, d'où l'attente avant le fondu.
            for i in 0..n {
                let t = ((*k as f32 - 2400.0) / (FONDU as f32 - 2400.0)).clamp(0.0, 1.0);
                v[i] = v[i] * t + w[i] * (1.0 - t);
                *k += 1
            }
            if *k >= FONDU {
                self.ancienne = None
            }
        }
        let (ve, vs) = (q.vol_ecoute(), q.vol_sons());
        let ecoute = q.ecoute.load(Relaxed);
        let sm = q.sons_micro.load(Relaxed);
        let mut ps = 0f32;
        for i in 0..n {
            self.melange += 0.002 * (if actif { 1.0 } else { 0.0 } - self.melange);
            self.g_muet += 0.003 * (if muet { 0.0 } else { 1.0 } - self.g_muet);
            self.g_ec += 0.003 * (if ecoute { 1.0 } else { 0.0 } - self.g_ec);
            let voix = (b[i] * (1.0 - self.melange) + v[i] * self.melange) * self.g_muet;
            let mut s = 0.0;
            for l in &mut self.joue {
                if l.i < l.son.len() {
                    s += l.son[l.i] * l.vol;
                    l.i += 1;
                    if l.i == l.son.len() && l.boucle && !l.fin {
                        l.i = 0
                    }
                }
                if l.fin {
                    l.vol *= 0.9985;
                    if l.vol < 0.001 {
                        l.i = l.son.len()
                    }
                } else {
                    l.vol += 0.002 * (l.vise - l.vol)
                }
            }
            s *= vs;
            let dite = self.pour_jeu[i];
            let phrase = self.pour_casque[i] + dite;
            let j = self.lim.tic(voix + dite + if sm { s } else { 0.0 });
            ps = ps.max(j.abs());
            jeu.push(j);
            casque.push(self.lim2.tic((voix * self.g_ec + s + phrase) * ve));
        }
        self.joue.retain(|l| l.i < l.son.len());
        q.set_niv_e(pic.max(q.niv_e() * 0.9));
        q.set_niv_s(ps.max(q.niv_s() * 0.9));
        self.tic += 1;
        if self.tic % 4 == 0
            && let Ok(mut l) = q.jouent.try_lock()
        {
            l.clear();
            l.extend(
                self.joue
                    .iter()
                    .filter(|x| !x.fin)
                    .map(|x| (x.id.clone(), x.i as f32 / x.son.len() as f32)),
            )
        }
        self.a = v;
        self.b = b;
    }
}
