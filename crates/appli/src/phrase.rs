//! La phrase témoin : on l'enregistre une fois, puis chaque voix essayée se fait entendre
//! dessus, sans avoir à reparler dans le micro.
use crate::{effets::Chaine, noeuds::Recette};
use runavox_moteur::unites::FREQUENCE;
use std::{path::Path, sync::Arc};

/// Une seconde de son, en échantillons.
const SECONDE: usize = FREQUENCE as usize;
/// Au-delà, l'enregistrement s'arrête tout seul.
pub const DUREE_MAX: usize = SECONDE * 30;
/// On laisse finir les échos et la réverbération après le dernier mot.
const TRAINE: usize = SECONDE * 2;
/// Silence entre deux passages quand la phrase tourne en boucle.
const PAUSE: usize = SECONDE / 2;
/// Baisse du volume à chaque échantillon quand on coupe : silence en 20 ms.
const COUPE: f32 = 50.0 / FREQUENCE;
/// En dessous, on considère que personne ne parle.
const SILENCE: f32 = 0.004;
/// Ce qu'on garde avant le premier mot et après le dernier.
const MARGE: usize = SECONDE / 10;
/// Une phrase plus courte est un bruit de souris.
const DUREE_MIN: usize = SECONDE / 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u32)]
pub enum Etape {
    #[default]
    Repos,
    Enregistre,
    Joue,
}
impl Etape {
    /// Contraire de `as u32`, pour passer par un compteur partagé.
    pub fn depuis(numero: u32) -> Self {
        match numero {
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

    pub fn regler(&mut self, recette: &Recette) {
        self.chaine.regler(recette);
    }

    /// Termine la lecture par un court fondu.
    pub fn couper(&mut self) {
        self.coupee = true;
    }

    /// Échantillons déjà lus de la phrase, sans compter la traîne.
    pub fn position(&self) -> usize {
        self.position.min(self.son.len())
    }

    fn finie(&self) -> bool {
        (self.coupee && self.gain <= 0.0)
            || (!self.boucle && self.position >= self.son.len() + TRAINE)
    }

    /// Ajoute la phrase transformée à `sortie`. `brouillon` doit déjà avoir la place. Faux quand il n'y a plus rien à entendre.
    pub fn jouer(&mut self, sortie: &mut [f32], brouillon: &mut Vec<f32>) -> bool {
        brouillon.clear();
        for _ in 0..sortie.len() {
            brouillon.push(self.son.get(self.position).copied().unwrap_or(0.0));
            self.position += 1;
            if self.boucle && self.position >= self.son.len() + PAUSE {
                self.position = 0;
            }
        }
        self.chaine.traiter(brouillon);
        for (sortie, x) in sortie.iter_mut().zip(brouillon.iter()) {
            if self.coupee {
                self.gain = (self.gain - COUPE).max(0.0);
            }
            *sortie += x * self.gain;
        }
        !self.finie()
    }
}

/// Enlève le silence avant et après la parole. Rien si on n'a rien dit.
pub fn rogner(son: &[f32]) -> Option<Vec<f32>> {
    let audible = |x: &f32| x.abs() > SILENCE;
    let debut = son.iter().position(audible)?;
    let fin = son.iter().rposition(audible)?;
    let parole = &son[debut.saturating_sub(MARGE)..(fin + MARGE).min(son.len())];
    (parole.len() > DUREE_MIN).then(|| parole.to_vec())
}

pub fn ecrire(fichier: &Path, son: &[f32]) -> Result<(), hound::Error> {
    let format = hound::WavSpec {
        channels: 1,
        sample_rate: SECONDE as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut sortie = hound::WavWriter::create(fichier, format)?;
    for x in son {
        sortie.write_sample((x.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16)?;
    }
    sortie.finalize()
}

/// Relit une phrase gardée. Rien si le fichier manque ou n'est pas de nous.
pub fn lire(fichier: &Path) -> Option<Vec<f32>> {
    let mut lecteur = hound::WavReader::open(fichier).ok()?;
    let format = lecteur.spec();
    if format.channels != 1 || format.sample_rate != SECONDE as u32 || format.bits_per_sample != 16
    {
        return None;
    }
    let son: Vec<f32> = lecteur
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
    use crate::essais::DossierProvisoire;

    const BLOC: usize = 480;

    fn parole(secondes: f32) -> Vec<f32> {
        (0..(secondes * FREQUENCE) as usize)
            .map(|i| (i as f32 * 0.02).sin() * 0.3)
            .collect()
    }
    fn lecture(boucle: bool) -> Lecture {
        let chaine = Box::new(Chaine::new(&Recette::default()));
        Lecture::new(Arc::new(parole(0.5)), chaine, boucle, false)
    }

    #[test]
    fn le_silence_autour_de_la_phrase_est_enleve() {
        let mut son = vec![0.0; SECONDE];
        son.extend(parole(1.0));
        son.extend(vec![0.0; SECONDE * 2]);
        let duree = rogner(&son).unwrap().len() as f32 / FREQUENCE;
        assert!((1.0..1.3).contains(&duree), "{duree} s");
    }

    #[test]
    fn un_enregistrement_ou_personne_ne_parle_n_est_pas_garde() {
        assert!(rogner(&[]).is_none());
        assert!(rogner(&vec![0.0; SECONDE * 3]).is_none());
        let mut clic = vec![0.0; SECONDE * 3];
        clic[SECONDE] = 0.5;
        assert!(rogner(&clic).is_none(), "un clic de souris");
    }

    #[test]
    fn sans_boucle_la_lecture_s_arrete_apres_la_traine() {
        let mut lecture = lecture(false);
        let (mut brouillon, mut joues) = (vec![], 0);
        while lecture.jouer(&mut [0.0; BLOC], &mut brouillon) {
            joues += BLOC;
            assert!(joues < SECONDE * 10, "ne s'arrête jamais");
        }
        assert!(joues >= SECONDE / 2 + TRAINE - BLOC);
        assert_eq!(lecture.position(), SECONDE / 2);
    }

    #[test]
    fn en_boucle_la_lecture_ne_finit_que_si_on_la_coupe() {
        let mut lecture = lecture(true);
        let mut brouillon = vec![];
        for _ in 0..1000 {
            assert!(lecture.jouer(&mut [0.0; BLOC], &mut brouillon));
        }
        lecture.couper();
        assert!((0..4).any(|_| !lecture.jouer(&mut [0.0; BLOC], &mut brouillon)));
    }

    #[test]
    fn le_fichier_rend_la_meme_phrase() {
        let dossier = DossierProvisoire::new("phrase");
        let fichier = dossier.chemin().join("phrase.wav");
        let son = parole(0.4);
        ecrire(&fichier, &son).unwrap();
        let relue = lire(&fichier).unwrap();
        assert_eq!(relue.len(), son.len());
        assert!(relue.iter().zip(&son).all(|(a, b)| (a - b).abs() < 1e-3));
        std::fs::write(&fichier, "pas un son").unwrap();
        assert!(lire(&fichier).is_none());
    }
}
