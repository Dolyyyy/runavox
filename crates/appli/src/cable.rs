//! Installe VB-CABLE, le micro virtuel de VB-Audio, à partir de son paquet officiel non
//! modifié. VB-Audio l'autorise si l'utilisateur voit d'où il vient et peut faire un don :
//! voir https://vb-audio.com/Services/licensing.htm, « VB-CABLE Distribution ».
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Pose {
    #[default]
    Rien,
    EnCours,
    Redemarrer,
    Refuse,
    Rate(String),
}

#[cfg(windows)]
mod w {
    use super::Pose;
    use std::{
        ffi::c_void,
        io::Read,
        path::PathBuf,
        ptr::{null, null_mut},
    };
    use windows_sys::{
        Win32::{
            Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError},
            System::{
                Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx},
                Threading::{GetExitCodeProcess, WaitForSingleObject},
            },
            UI::{
                Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
                WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL},
            },
        },
        core::GUID,
    };

    const PAQUET: &[u8] = include_bytes!("../../../assets/VBCABLE_Driver_Pack46.zip");
    fn large(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    pub fn deballer() -> Result<PathBuf, String> {
        let err = |e: &dyn std::fmt::Display| format!("Impossible de préparer VB-CABLE : {e}");
        let d = std::env::temp_dir().join(format!(
            "runavox-vbcable-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis())
        ));
        std::fs::create_dir(&d).map_err(|e| err(&e))?;
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(PAQUET)).map_err(|e| err(&e))?;
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(|e| err(&e))?;
            let Some(n) = f.enclosed_name() else { continue };
            let c = d.join(n);
            if f.is_dir() {
                std::fs::create_dir_all(&c).map_err(|e| err(&e))?;
                continue;
            }
            if let Some(p) = c.parent() {
                std::fs::create_dir_all(p).map_err(|e| err(&e))?
            }
            let mut b = Vec::new();
            f.read_to_end(&mut b).map_err(|e| err(&e))?;
            std::fs::write(&c, b).map_err(|e| err(&e))?;
        }
        Ok(d)
    }

    /// Lance l'installeur officiel. `visible` : avec sa propre fenêtre, si le mode discret échoue.
    pub fn installer(visible: bool) -> Pose {
        let d = match deballer() {
            Ok(d) => d,
            Err(e) => return Pose::Rate(e),
        };
        let exe = d.join("VBCABLE_Setup_x64.exe");
        let (verbe, f, p, rep) = (
            large("runas"),
            large(&exe.to_string_lossy()),
            large(if visible { "" } else { "-i -h" }),
            large(&d.to_string_lossy()),
        );
        let r = unsafe {
            let mut i: SHELLEXECUTEINFOW = std::mem::zeroed();
            i.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
            i.fMask = SEE_MASK_NOCLOSEPROCESS;
            i.lpVerb = verbe.as_ptr();
            i.lpFile = f.as_ptr();
            i.lpParameters = p.as_ptr();
            i.lpDirectory = rep.as_ptr();
            i.nShow = if visible { SW_SHOWNORMAL } else { SW_HIDE } as i32;
            if ShellExecuteExW(&mut i) == 0 {
                let e = GetLastError();
                if e == ERROR_CANCELLED as u32 {
                    Pose::Refuse
                } else {
                    Pose::Rate(format!(
                        "Windows n'a pas voulu lancer l'installation (erreur {e})."
                    ))
                }
            } else if i.hProcess.is_null() {
                Pose::Redemarrer
            } else {
                let fini =
                    WaitForSingleObject(i.hProcess, if visible { 600_000 } else { 180_000 }) == 0;
                let mut c = 0;
                GetExitCodeProcess(i.hProcess, &mut c);
                CloseHandle(i.hProcess);
                if fini {
                    Pose::Redemarrer
                } else {
                    return Pose::Rate("L'installation ne répond plus. Une fenêtre de Windows attend peut-être ta réponse.".into());
                }
            }
        };
        let _ = std::fs::remove_dir_all(&d);
        r
    }

    /// Remet un appareil par défaut dans Windows (même appel que le panneau de son).
    pub fn mettre_par_defaut(id: &str) -> bool {
        const CLASSE: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
        const POLITIQUE: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
        type Definir = unsafe extern "system" fn(*mut c_void, *const u16, u32) -> i32;
        type Lacher = unsafe extern "system" fn(*mut c_void) -> u32;
        let n = large(id.strip_prefix("wasapi:").unwrap_or(id));
        unsafe {
            CoInitializeEx(null(), COINIT_MULTITHREADED as u32);
            let mut p: *mut c_void = null_mut();
            if CoCreateInstance(&CLASSE, null_mut(), CLSCTX_ALL, &POLITIQUE, &mut p) < 0
                || p.is_null()
            {
                return false;
            }
            let t = *(p as *const *const *const c_void);
            let definir: Definir = std::mem::transmute(*t.add(13));
            let lacher: Lacher = std::mem::transmute(*t.add(2));
            let ok = (0..3).all(|role| definir(p, n.as_ptr(), role) >= 0);
            lacher(p);
            ok
        }
    }
}
#[cfg(windows)]
pub use w::{deballer, installer, mettre_par_defaut};
#[cfg(not(windows))]
pub fn installer(_: bool) -> Pose {
    std::thread::sleep(std::time::Duration::from_secs(1));
    Pose::Redemarrer
}
#[cfg(not(windows))]
pub fn mettre_par_defaut(_: &str) -> bool {
    true
}
