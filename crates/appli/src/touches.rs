//! Raccourcis clavier et souris qui marchent pendant le jeu. On lit l'état des touches sans
//! les intercepter : le jeu les reçoit toujours.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Touche {
    /// Code virtuel de Windows.
    pub vk: u16,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub maj: bool,
}

pub const ECHAP: u16 = 0x1B;
pub const SUPPR: u16 = 0x2E;

impl Touche {
    /// Vrai si cet appui déclenche ce raccourci. Des touches en plus ne gênent pas.
    pub fn comprise_dans(self, appui: Self) -> bool {
        self.vk == appui.vk
            && (!self.ctrl || appui.ctrl)
            && (!self.alt || appui.alt)
            && (!self.maj || appui.maj)
    }

    /// Nombre de touches à tenir en plus.
    pub fn precision(self) -> usize {
        [self.ctrl, self.alt, self.maj]
            .into_iter()
            .filter(|tenue| *tenue)
            .count()
    }

    pub fn nom(&self) -> String {
        let mut nom = String::new();
        for (tenue, debut) in [
            (self.ctrl, "Ctrl + "),
            (self.alt, "Alt + "),
            (self.maj, "Maj + "),
        ] {
            if tenue {
                nom += debut;
            }
        }
        nom + &nom_seule(self.vk)
    }
}

fn nom_seule(vk: u16) -> String {
    let fixe = match vk {
        0x04 => "Clic molette",
        0x05 => "Souris 4",
        0x06 => "Souris 5",
        0x08 => "Retour",
        0x09 => "Tab",
        0x0D => "Entrée",
        0x13 => "Pause",
        0x14 => "Verr. maj",
        0x20 => "Espace",
        0x21 => "Page haut",
        0x22 => "Page bas",
        0x23 => "Fin",
        0x24 => "Début",
        0x25 => "Gauche",
        0x26 => "Haut",
        0x27 => "Droite",
        0x28 => "Bas",
        0x2D => "Inser",
        SUPPR => "Suppr",
        0x6A => "Pavé *",
        0x6B => "Pavé +",
        0x6D => "Pavé -",
        0x6E => "Pavé .",
        0x6F => "Pavé /",
        0xDE => "²",
        0x30..=0x39 | 0x41..=0x5A => return char::from(vk as u8).to_string(),
        0x60..=0x69 => return format!("Pavé {}", vk - 0x60),
        0x70..=0x87 => return format!("F{}", vk - 0x6F),
        _ => return nom_clavier(vk),
    };
    fixe.into()
}

/// Demande à Windows ce qu'écrit cette touche sur le clavier de la personne.
#[cfg(windows)]
fn nom_clavier(vk: u16) -> String {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VK_TO_CHAR, MapVirtualKeyW};
    /// Marque les accents en attente d'une lettre, comme ^.
    const ACCENT: u32 = 0x8000_0000;
    // SAFETY: simple conversion de nombres, sans pointeur.
    let code = unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_CHAR) } & !ACCENT;
    match char::from_u32(code) {
        Some(lettre) if lettre > ' ' => lettre.to_uppercase().to_string(),
        _ => format!("Touche {vk}"),
    }
}
#[cfg(not(windows))]
fn nom_clavier(vk: u16) -> String {
    format!("Touche {vk}")
}

/// Surveille le clavier et la souris. `suivre(touche, enfoncée)` est appelé à chaque appui et à
/// chaque relâchement.
#[cfg(windows)]
pub fn surveiller(suivre: impl Fn(Touche, bool) + Send + 'static) {
    std::thread::spawn(move || clavier::surveiller(&suivre));
}
#[cfg(not(windows))]
pub fn surveiller(_suivre: impl Fn(Touche, bool) + Send + 'static) {}

#[cfg(windows)]
mod clavier {
    use super::Touche;
    use std::time::Duration;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

    const CADENCE: Duration = Duration::from_millis(12);
    const MAJ: u16 = 0x10;
    const CTRL: u16 = 0x11;
    const ALT: u16 = 0x12;
    /// Codes qui ne sont pas des touches de raccourci à eux seuls : 0x07 est réservé, les autres
    /// accompagnent une touche.
    const IGNOREES: [u16; 12] = [
        0x07, MAJ, CTRL, ALT, 0x5B, 0x5C, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5,
    ];
    /// Après les clics gauche et droit, qui servent à jouer.
    const PREMIERE: u16 = 0x04;
    const DERNIERE: u16 = 0xFE;

    fn enfoncee(vk: u16) -> bool {
        // SAFETY: lit l'état d'une touche, sans pointeur. Tout code donne une réponse.
        let etat = unsafe { GetAsyncKeyState(i32::from(vk)) };
        // Le bit de poids fort, donc le signe, dit que la touche est enfoncée.
        etat < 0
    }

    pub fn surveiller(suivre: &impl Fn(Touche, bool)) -> ! {
        let mut touches: Vec<(u16, bool)> = (PREMIERE..=DERNIERE)
            .filter(|vk| !IGNOREES.contains(vk))
            .map(|vk| (vk, enfoncee(vk)))
            .collect();
        loop {
            std::thread::sleep(CADENCE);
            for (vk, avant) in &mut touches {
                let maintenant = enfoncee(*vk);
                if maintenant == *avant {
                    continue;
                }
                *avant = maintenant;
                let touche = Touche {
                    vk: *vk,
                    ctrl: enfoncee(CTRL),
                    alt: enfoncee(ALT),
                    maj: enfoncee(MAJ),
                };
                suivre(touche, maintenant);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_raccourci_se_lit_comme_sur_le_clavier() {
        let nom = |vk, ctrl, maj| {
            Touche {
                vk,
                ctrl,
                alt: false,
                maj,
            }
            .nom()
        };
        assert_eq!(nom(0x74, true, true), "Ctrl + Maj + F5");
        assert_eq!(nom(0x41, false, false), "A");
        assert_eq!(nom(0x63, false, false), "Pavé 3");
        assert_eq!(nom(0x05, false, false), "Souris 4");
    }

    #[test]
    fn un_raccourci_se_relit_meme_ecrit_sans_ses_options() {
        let touche: Touche = serde_json::from_str(r#"{"vk":116}"#).unwrap();
        assert_eq!(touche.nom(), "F5");
        let ecrite = serde_json::to_string(&touche).unwrap();
        assert_eq!(serde_json::from_str::<Touche>(&ecrite).unwrap(), touche);
    }
}
