//! Ambiance derrière la voix : une boucle enregistrée, ou un bruit calculé à la volée.
use super::{Effet, boucle::Boucle, bruitage::Bruitage};
use crate::{
    genres::{FondSonore, reglages},
    sons,
};

/// Volume des boucles, pour qu'elles soient aussi présentes que les bruits calculés.
const VOLUME_BOUCLE: f32 = 0.7;

enum Source {
    Calculee(Bruitage),
    Enregistree(Boucle),
}

impl Source {
    fn new(fond: FondSonore) -> Self {
        let boucle = |nom| Self::Enregistree(Boucle::new(sons::matiere(nom)));
        match fond {
            FondSonore::Vent => Self::Calculee(Bruitage::vent()),
            FondSonore::Feu => Self::Calculee(Bruitage::feu()),
            FondSonore::Averse => Self::Calculee(Bruitage::averse()),
            FondSonore::Grotte => Self::Calculee(Bruitage::grotte()),
            FondSonore::Magie => Self::Calculee(Bruitage::magie()),
            FondSonore::Gresillement => Self::Calculee(Bruitage::gresillement()),
            FondSonore::OutreTombe => Self::Calculee(Bruitage::outre_tombe()),
            FondSonore::Pluie => boucle("l-pluie"),
            FondSonore::Chaudron => boucle("l-chaudron"),
            FondSonore::Riviere => boucle("l-riviere"),
            FondSonore::Souterrain => boucle("l-souterrain"),
            FondSonore::Inquietant => boucle("l-inquiet"),
            FondSonore::Spectres => boucle("l-spectres"),
        }
    }

    fn tic(&mut self) -> f32 {
        match self {
            Self::Calculee(bruitage) => bruitage.tic(),
            Self::Enregistree(boucle) if boucle.est_vide() => 0.0,
            Self::Enregistree(boucle) => boucle.tic(1.0) * VOLUME_BOUCLE,
        }
    }
}

pub(super) struct Fond {
    reglages: reglages::Fond,
    source: Source,
}

impl Effet for Fond {
    type Reglages = reglages::Fond;

    fn new(reglages: &reglages::Fond) -> Self {
        Self {
            reglages: *reglages,
            source: Source::new(reglages.fond),
        }
    }

    fn regler(&mut self, reglages: &reglages::Fond) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        for x in bloc {
            *x += self.source.tic() * self.reglages.volume.0;
        }
    }
}
