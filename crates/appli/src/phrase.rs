//! La phrase témoin : on l'enregistre une fois, puis chaque voix essayée se fait entendre
//! dessus, sans avoir à reparler dans le micro.
use crate::{effets::Chaine, noeuds::Recette, psola::FE};
use std::{path::Path, sync::Arc};

/// Au-delà, l'enregistrement s'arrête tout seul.
pub const DUREE_MAX: usize = FE as usize * 30;
/// On laisse finir les échos et la réverbération après le dernier mot.
const TRAINE: usize = FE as usize * 2;
/// Silence entre deux passages quand la phrase tourne en boucle.
const PAUSE: usize = FE as usize / 2;
/// Fondu quand on coupe une lecture ou qu'une autre prend sa place.
const COUPE: f32 = 1.0 / (0.02 * FE);
/// En dessous, on considère que personne ne parle.
const SILENCE: f32 = 0.004;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u32)]
pub enum Etape {
    #[default]
    Repos,
    Enregistre,
    Joue,
}
impl Etape {
    pub fn depuis(n: u32) -> Self {
        match n {
            1 => Self::Enregistre,
            2 => Self::Joue,
            _ => Self::Repos,
        }
    }
}

/// Un passage de la phrase dans une voix.
pub struct Lecture {
    son: Arc<Vec<f32>>,
    chaine: Box<Chaine>,
    boucle: bool,
    pub en_jeu: bool,
    position: usize,
    gain: f32,
    coupee: bool,
}

impl Lecture {
    /// À fabriquer hors du fil audio, comme la chaîne qu'elle contient.
    pub fn new(son: Arc<Vec<f32>>, chaine: Box<Chaine>, boucle: bool, en_jeu: bool) -> Self {
        Self {
            son,
            chaine,
            boucle,
            en_jeu,
            position: 0,
            gain: 1.0,
            coupee: false,
        }
    }

    pub fn regler(&mut self, r: &Recette) {
        self.chaine.regler(r)
    }

    pub fn couper(&mut self) {
        self.coupee = true
    }

    /// Échantillons déjà lus de la phrase, sans compter la traîne.
    pub fn position(&self) -> usize {
        self.position.min(self.son.len())
    }

    fn finie(&self) -> bool {
        (self.coupee && self.gain <= 0.0)
            || (!self.boucle && self.position >= self.son.len() + TRAINE)
    }

    /// Ajoute la phrase transformée à `sortie`. Faux quand il n'y a plus rien à entendre.
    pub fn jouer(&mut self, sortie: &mut [f32], brouillon: &mut Vec<f32>) -> bool {
        brouillon.clear();
        for _ in 0..sortie.len() {
            brouillon.push(self.son.get(self.position).copied().unwrap_or(0.0));
            self.position += 1;
            if self.boucle && self.position >= self.son.len() + PAUSE {
                self.position = 0
            }
        }
        self.chaine.traiter(brouillon);
        for (s, x) in sortie.iter_mut().zip(brouillon.iter()) {
            if self.coupee {
                self.gain = (self.gain - COUPE).max(0.0)
            }
            *s += x * self.gain
        }
        !self.finie()
    }
}

/// Enlève le silence avant et après la parole. Rien si on n'a rien dit.
pub fn rogner(son: &[f32]) -> Option<Vec<f32>> {
    let marge = FE as usize / 10;
    let debut = son.iter().position(|x| x.abs() > SILENCE)?;
    let fin = son.iter().rposition(|x| x.abs() > SILENCE)?;
    let coupe = &son[debut.saturating_sub(marge)..(fin + marge).min(son.len())];
    (coupe.len() > FE as usize / 3).then(|| coupe.to_vec())
}

pub fn ecrire(fichier: &Path, son: &[f32]) -> Result<(), hound::Error> {
    let format = hound::WavSpec {
        channels: 1,
        sample_rate: FE as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(fichier, format)?;
    for x in son {
        w.write_sample((x.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16)?
    }
    w.finalize()
}

pub fn lire(fichier: &Path) -> Option<Vec<f32>> {
    let mut r = hound::WavReader::open(fichier).ok()?;
    let f = r.spec();
    if f.channels != 1 || f.sample_rate != FE as u32 || f.bits_per_sample != 16 {
        return None;
    }
    let son: Vec<f32> = r
        .samples::<i16>()
        .take(DUREE_MAX)
        .map_while(Result::ok)
        .map(|x| f32::from(x) / f32::from(i16::MAX))
        .collect();
    (!son.is_empty()).then_some(son)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parole(secondes: f32) -> Vec<f32> {
        (0..(secondes * FE) as usize)
            .map(|i| (i as f32 * 0.02).sin() * 0.3)
            .collect()
    }
    fn lecture(boucle: bool) -> Lecture {
        let chaine = Box::new(Chaine::new(&Recette::default()));
        Lecture::new(Arc::new(parole(0.5)), chaine, boucle, false)
    }

    #[test]
    fn le_silence_autour_de_la_phrase_est_enleve() {
        let mut s = vec![0.0; FE as usize];
        s.extend(parole(1.0));
        s.extend(vec![0.0; FE as usize * 2]);
        let r = rogner(&s).unwrap();
        let duree = r.len() as f32 / FE;
        assert!((1.0..1.3).contains(&duree), "{duree} s");
    }

    #[test]
    fn un_enregistrement_muet_n_est_pas_garde() {
        assert!(rogner(&vec![0.0; FE as usize * 3]).is_none());
        assert!(rogner(&[]).is_none());
    }

    #[test]
    fn sans_boucle_la_lecture_s_arrete_apres_la_traine() {
        let mut l = lecture(false);
        let (mut b, mut n) = (vec![], 0);
        while l.jouer(&mut [0.0; 480], &mut b) {
            n += 480;
            assert!(n < FE as usize * 10, "ne s'arrête jamais");
        }
        assert!(n >= FE as usize / 2 + TRAINE - 480);
        assert_eq!(l.position(), FE as usize / 2);
    }

    #[test]
    fn en_boucle_la_lecture_ne_finit_que_si_on_la_coupe() {
        let mut l = lecture(true);
        let mut b = vec![];
        for _ in 0..1000 {
            assert!(l.jouer(&mut [0.0; 480], &mut b));
        }
        l.couper();
        assert!((0..4).any(|_| !l.jouer(&mut [0.0; 480], &mut b)));
    }

    #[test]
    fn le_fichier_rend_la_meme_phrase() {
        let f = std::env::temp_dir().join(format!("runavox-phrase-{}.wav", std::process::id()));
        let s = parole(0.4);
        ecrire(&f, &s).unwrap();
        let r = lire(&f).unwrap();
        std::fs::remove_file(&f).unwrap();
        assert_eq!(r.len(), s.len());
        assert!(r.iter().zip(&s).all(|(a, b)| (a - b).abs() < 1e-3));
    }
}
