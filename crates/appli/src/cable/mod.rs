//! Installe VB-CABLE, le micro virtuel de VB-Audio, à partir de son paquet officiel non
//! modifié. VB-Audio l'autorise si l'utilisateur voit d'où il vient et peut faire un don :
//! voir https://vb-audio.com/Services/licensing.htm, « VB-CABLE Distribution ».
#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::{deballer, installer, mettre_par_defaut};

/// Où en est l'installation.
#[derive(Clone, PartialEq, Debug, Default)]
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "seul Windows peut refuser ou échouer")
)]
pub enum Pose {
    #[default]
    Rien,
    EnCours,
    /// Installé, mais Windows doit redémarrer pour le voir.
    Redemarrer,
    /// La personne a dit non à la question de Windows.
    Refuse,
    Rate(String),
}

/// Hors Windows, fait semblant, pour essayer l'interface.
#[cfg(not(windows))]
pub fn installer(_visible: bool) -> Pose {
    std::thread::sleep(std::time::Duration::from_secs(1));
    Pose::Redemarrer
}
#[cfg(not(windows))]
pub fn mettre_par_defaut(_id: &str) -> bool {
    true
}
