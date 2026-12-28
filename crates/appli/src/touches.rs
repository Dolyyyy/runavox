//! Raccourcis clavier et souris qui marchent pendant le jeu. On lit l'état des touches sans
//! les intercepter : le jeu les reçoit toujours.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Touche {
    pub vk: u16,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub maj: bool,
}

impl Touche {
    pub fn nom(&self) -> String {
        let mut s = String::new();
        if self.ctrl {
            s += "Ctrl + "
        }
        if self.alt {
            s += "Alt + "
        }
        if self.maj {
            s += "Maj + "
        }
        s + &match self.vk {
            0x04 => "Clic molette".into(),
            0x05 => "Souris 4".into(),
            0x06 => "Souris 5".into(),
            0x08 => "Retour".into(),
            0x09 => "Tab".into(),
            0x0D => "Entrée".into(),
            0x13 => "Pause".into(),
            0x14 => "Verr. maj".into(),
            0x20 => "Espace".into(),
            0x21 => "Page haut".into(),
            0x22 => "Page bas".into(),
            0x23 => "Fin".into(),
            0x24 => "Début".into(),
            0x25 => "Gauche".into(),
            0x26 => "Haut".into(),
            0x27 => "Droite".into(),
            0x28 => "Bas".into(),
            0x2D => "Inser".into(),
            0x2E => "Suppr".into(),
            v @ (0x30..=0x39 | 0x41..=0x5A) => (v as u8 as char).to_string(),
            v @ 0x60..=0x69 => format!("Pavé {}", v - 0x60),
            0x6A => "Pavé *".into(),
            0x6B => "Pavé +".into(),
            0x6D => "Pavé -".into(),
            0x6E => "Pavé .".into(),
            0x6F => "Pavé /".into(),
            v @ 0x70..=0x87 => format!("F{}", v - 0x6F),
            0xDE => "²".into(),
            v => nom_clavier(v),
        }
    }
}
#[cfg(windows)]
fn nom_clavier(v: u16) -> String {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VK_TO_CHAR, MapVirtualKeyW};
    let c = unsafe { MapVirtualKeyW(v as u32, MAPVK_VK_TO_CHAR) } & 0x7FFF;
    match char::from_u32(c) {
        Some(c) if c > ' ' => c.to_uppercase().to_string(),
        _ => format!("Touche {v}"),
    }
}
#[cfg(not(windows))]
fn nom_clavier(v: u16) -> String {
    format!("Touche {v}")
}

#[cfg(windows)]
const MODIFS: [u16; 11] = [
    0x10, 0x11, 0x12, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0x5B, 0x5C,
];

/// Surveille le clavier. `f(touche, enfoncée)` est appelé à chaque appui et relâchement.
#[cfg(windows)]
pub fn surveiller(f: impl Fn(Touche, bool) + Send + 'static) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    std::thread::spawn(move || {
        let mut avant = [false; 256];
        let bas = |v: usize| unsafe { GetAsyncKeyState(v as i32) as u16 & 0x8000 != 0 };
        for (v, a) in avant.iter_mut().enumerate().skip(1) {
            *a = bas(v)
        }
        loop {
            std::thread::sleep(std::time::Duration::from_millis(12));
            for v in 4..255usize {
                if MODIFS.contains(&(v as u16)) || v == 7 {
                    continue;
                }
                let b = bas(v);
                if b == avant[v] {
                    continue;
                }
                avant[v] = b;
                f(
                    Touche {
                        vk: v as u16,
                        ctrl: bas(0x11),
                        alt: bas(0x12),
                        maj: bas(0x10),
                    },
                    b,
                );
            }
        }
    });
}
#[cfg(not(windows))]
pub fn surveiller(_: impl Fn(Touche, bool) + Send + 'static) {}
