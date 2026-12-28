//! Lance l'installeur de VB-Audio et remet les appareils par défaut de Windows.
use super::Pose;
use std::{
    ffi::c_void,
    fmt::Display,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError, WAIT_OBJECT_0},
        System::{
            Com::{
                CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
            },
            Threading::WaitForSingleObject,
        },
        UI::{
            Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL},
        },
    },
    core::GUID,
};

const PAQUET: &[u8] = include_bytes!("../../../../assets/VBCABLE_Driver_Pack46.zip");
const INSTALLEUR: &str = "VBCABLE_Setup_x64.exe";
const ATTENTE_VISIBLE_MS: u32 = 600_000;
const ATTENTE_DISCRETE_MS: u32 = 180_000;

/// Texte au format de Windows, terminé par un zéro.
fn large(texte: &str) -> Vec<u16> {
    texte.encode_utf16().chain([0]).collect()
}

/// Déballe le paquet embarqué dans un dossier temporaire neuf.
pub fn deballer() -> Result<PathBuf, String> {
    fn expliquer(erreur: impl Display) -> String {
        format!("Impossible de préparer VB-CABLE : {erreur}")
    }
    let instant = std::time::UNIX_EPOCH
        .elapsed()
        .map_or(0, |duree| duree.as_millis());
    let dossier =
        std::env::temp_dir().join(format!("runavox-vbcable-{}-{instant}", std::process::id()));
    std::fs::create_dir(&dossier).map_err(expliquer)?;
    let mut paquet = zip::ZipArchive::new(Cursor::new(PAQUET)).map_err(expliquer)?;
    for rang in 0..paquet.len() {
        let mut fichier = paquet.by_index(rang).map_err(expliquer)?;
        let Some(nom) = fichier.enclosed_name() else {
            continue;
        };
        let chemin = dossier.join(nom);
        if fichier.is_dir() {
            std::fs::create_dir_all(&chemin).map_err(expliquer)?;
            continue;
        }
        if let Some(parent) = chemin.parent() {
            std::fs::create_dir_all(parent).map_err(expliquer)?;
        }
        let mut contenu = Vec::new();
        fichier.read_to_end(&mut contenu).map_err(expliquer)?;
        std::fs::write(&chemin, contenu).map_err(expliquer)?;
    }
    Ok(dossier)
}

/// Lance l'installeur officiel. `visible` : avec sa propre fenêtre, si le mode discret échoue.
pub fn installer(visible: bool) -> Pose {
    let dossier = match deballer() {
        Ok(dossier) => dossier,
        Err(erreur) => return Pose::Rate(erreur),
    };
    match lancer_installeur(&dossier, visible) {
        Lancement::Fini => {
            let _ = std::fs::remove_dir_all(&dossier);
            Pose::Redemarrer
        }
        Lancement::Refuse => {
            let _ = std::fs::remove_dir_all(&dossier);
            Pose::Refuse
        }
        Lancement::Impossible(code) => {
            let _ = std::fs::remove_dir_all(&dossier);
            Pose::Rate(format!(
                "Windows n'a pas voulu lancer l'installation (erreur {code})."
            ))
        }
        // L'installeur se sert encore du dossier : on le laisse.
        Lancement::Bloque => Pose::Rate(
            "L'installation ne répond plus. Une fenêtre de Windows attend peut-être ta réponse."
                .into(),
        ),
    }
}

enum Lancement {
    Fini,
    Refuse,
    Impossible(u32),
    Bloque,
}

/// Demande les droits d'administrateur, lance l'installeur et attend sa fin.
fn lancer_installeur(dossier: &Path, visible: bool) -> Lancement {
    let verbe = large("runas");
    let programme = large(&dossier.join(INSTALLEUR).to_string_lossy());
    let options = large(if visible { "" } else { "-i -h" });
    let repertoire = large(&dossier.to_string_lossy());
    let mut demande = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: verbe.as_ptr(),
        lpFile: programme.as_ptr(),
        lpParameters: options.as_ptr(),
        lpDirectory: repertoire.as_ptr(),
        nShow: if visible { SW_SHOWNORMAL } else { SW_HIDE },
        ..Default::default()
    };
    // SAFETY: `demande` a la bonne taille annoncée, et ses quatre textes, terminés par un zéro,
    // vivent jusqu'à la fin de cette fonction.
    if unsafe { ShellExecuteExW(&mut demande) } == 0 {
        // SAFETY: lit seulement le code d'erreur de ce fil, juste après l'appel qui a échoué.
        return match unsafe { GetLastError() } {
            ERROR_CANCELLED => Lancement::Refuse,
            code => Lancement::Impossible(code),
        };
    }
    if demande.hProcess.is_null() {
        return Lancement::Fini;
    }
    let attente = if visible {
        ATTENTE_VISIBLE_MS
    } else {
        ATTENTE_DISCRETE_MS
    };
    // SAFETY: `hProcess` vient de ShellExecuteExW, qui nous en a donné la garde ; il est fermé
    // une seule fois, après l'attente.
    let fini = unsafe {
        let fini = WaitForSingleObject(demande.hProcess, attente) == WAIT_OBJECT_0;
        CloseHandle(demande.hProcess);
        fini
    };
    if fini {
        Lancement::Fini
    } else {
        Lancement::Bloque
    }
}

/// COM ouvert sur ce fil, refermé à la fin seulement si c'est nous qui l'avons ouvert.
struct Com {
    a_nous: bool,
}

impl Com {
    fn ouvrir() -> Self {
        // SAFETY: le premier paramètre est réservé et doit être nul.
        let resultat = unsafe { CoInitializeEx(null(), COINIT_MULTITHREADED as u32) };
        Self {
            a_nous: resultat >= 0,
        }
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.a_nous {
            // SAFETY: équilibre le CoInitializeEx réussi de `ouvrir`, sur le même fil.
            unsafe { CoUninitialize() }
        }
    }
}

/// Remet un appareil par défaut dans Windows (même appel que le panneau de son).
pub fn mettre_par_defaut(id: &str) -> bool {
    const CLASSE: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const POLITIQUE: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
    /// Places de `Release` et `SetDefaultEndpoint` dans la table de l'interface IPolicyConfig.
    const LACHER: usize = 2;
    const DEFINIR: usize = 13;
    /// Usage général, multimédia, communications.
    const ROLES: std::ops::Range<u32> = 0..3;
    type Definir = unsafe extern "system" fn(*mut c_void, *const u16, u32) -> i32;
    type Lacher = unsafe extern "system" fn(*mut c_void) -> u32;

    let nom = large(id.strip_prefix("wasapi:").unwrap_or(id));
    let _com = Com::ouvrir();
    let mut politique: *mut c_void = null_mut();
    // SAFETY: les deux identifiants et la place du résultat vivent pendant tout l'appel.
    let resultat =
        unsafe { CoCreateInstance(&CLASSE, null_mut(), CLSCTX_ALL, &POLITIQUE, &mut politique) };
    if resultat < 0 || politique.is_null() {
        return false;
    }
    // SAFETY: `politique` est une interface IPolicyConfig valide : son premier mot pointe sur sa
    // table, où les méthodes 2 et 13 ont ces signatures depuis Windows 7. `nom` finit par un
    // zéro, et l'interface est lâchée une seule fois, après son dernier usage.
    unsafe {
        let table = *politique.cast::<*const *const c_void>();
        let definir: Definir = std::mem::transmute(*table.add(DEFINIR));
        let lacher: Lacher = std::mem::transmute(*table.add(LACHER));
        let remis = ROLES
            .into_iter()
            .all(|role| definir(politique, nom.as_ptr(), role) >= 0);
        lacher(politique);
        remis
    }
}
