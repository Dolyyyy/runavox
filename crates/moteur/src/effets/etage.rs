//! Un effet de la chaîne, quel qu'il soit. Ajouter un genre d'effet oblige à passer ici.
use super::{
    Effet,
    abime::Abime,
    battement::Battement,
    bete::Bete,
    choeur::Choeur,
    compresseur::Compresseur,
    echo::Echo,
    fond::Fond,
    inverse::Inverse,
    metal::Metal,
    miroitement::Miroitement,
    repos::Repos,
    salle::Salle,
    saturation::Saturation,
    tonalite::{Egaliseur, Filtre, Resonance},
    tourbillon::Tourbillon,
    tuyau::Tuyau,
    volume::Volume,
};
use crate::genres::Reglages;

/// Déclare la liste des effets : chaque genre est joué par la structure du même nom.
macro_rules! etages {
    (gorge: $($gorge:ident)*; effets: $($genre:ident)*;) => {
        /// Boîtes : les états vont de quelques octets à plusieurs kilo-octets.
        pub(super) enum Etage { $($genre(Box<$genre>)),* }

        impl Etage {
            /// Prépare un effet. Rien pour un effet de gorge : ils se fondent dans un seul calcul,
            /// voir [`Gorge`](crate::psola::Gorge).
            pub fn new(reglages: &Reglages) -> Option<Self> {
                match reglages {
                    $(Reglages::$gorge(_) => None,)*
                    $(Reglages::$genre(r) => Some(Self::$genre(Box::new($genre::new(r)))),)*
                }
            }

            /// Change les réglages en direct ; sans effet s'ils ne sont pas du bon genre.
            pub fn regler(&mut self, reglages: &Reglages) {
                match (self, reglages) {
                    $((Self::$genre(effet), Reglages::$genre(r)) => effet.regler(r),)*
                    _ => {}
                }
            }

            pub fn traiter(&mut self, bloc: &mut [f32]) {
                match self {
                    $(Self::$genre(effet) => effet.traiter(bloc),)*
                }
            }
        }
    };
}

etages! {
    gorge: Hauteur Tremblement Rauque Souffle Note Chant Double Foule;
    effets: Bete Repos Compresseur Saturation Metal Abime Choeur Tourbillon Battement Egaliseur
        Filtre Resonance Salle Echo Inverse Miroitement Tuyau Fond Volume;
}
