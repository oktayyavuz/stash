//! Ayarlar: ~/.config/stash.json (yalnız kullanıcı okuyabilir).

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ayar {
    /// En çok kaç kart tutulsun (iğneliler sayılmaz).
    pub adet: usize,
    /// Kaç gün sonra silinsin; 0 süresiz.
    pub gun: u64,
    /// İğnesiz kartlar diske yazılmaz, oturum kapanınca gider.
    pub bellekte: bool,
    pub duraklat: bool,
    /// Karta tıklayınca Ctrl+V de gönderilsin.
    pub yapistir: bool,
    pub resimler: bool,
    pub az_hareket: bool,
    /// Bilinen parola yöneticilerinden kopyalanan hiç tutulmasın.
    pub parola_yoneticileri: bool,
    /// Kopyalananı tutulmayacak öteki uygulamalar (uygulama kimliği).
    pub yoksay: Vec<String>,
    /// Ctrl+Shift+V isteyen, listede olmayan uçbirimler.
    pub ucbirimler: Vec<String>,
}

impl Default for Ayar {
    fn default() -> Self {
        Ayar {
            adet: 300,
            gun: 30,
            bellekte: false,
            duraklat: false,
            yapistir: true,
            resimler: true,
            az_hareket: false,
            parola_yoneticileri: true,
            yoksay: vec![],
            ucbirimler: vec![],
        }
    }
}

const PAROLA: &[&str] = &["keepass", "bitwarden", "1password", "onepassword", "kwalletmanager", "protonpass", "proton-pass", "proton pass", "enpass", "gnome.world.secrets", "gopass", "seahorse"];
const UCBIRIM: &[&str] = &[
    "konsole", "yakuake", "alacritty", "kitty", "wezterm", "foot", "footclient", "ghostty", "gnome-terminal", "gnome.terminal", "ptyxis", "console", "kgx", "xfce4-terminal", "terminator", "tilix",
    "blackbox", "rio", "contour", "qterminal", "lxterminal", "mate-terminal", "deepin-terminal", "cosmic-term", "terminal", "guake", "tabby", "hyper", "warp",
];

impl Ayar {
    pub fn yol() -> PathBuf {
        klasor("XDG_CONFIG_HOME", ".config").join("stash.json")
    }
    pub fn oku(yol: &Path) -> Ayar {
        let mut a: Ayar = std::fs::read_to_string(yol).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        a.adet = a.adet.clamp(10, 1000);
        a
    }
    pub fn yaz(&self, yol: &Path) -> std::io::Result<()> {
        gizli_yaz(yol, serde_json::to_string_pretty(self).unwrap().as_bytes())
    }
    /// Arayüzden gelen tek ayarı değiştirir.
    pub fn degistir(&mut self, ad: &str, deger: serde_json::Value) -> Result<(), String> {
        let mut h = serde_json::to_value(&*self).unwrap();
        let yer = h.get_mut(ad).ok_or_else(|| format!("böyle bir ayar yok: {ad}"))?;
        *yer = deger;
        *self = serde_json::from_value(h).map_err(|e| e.to_string())?;
        self.adet = self.adet.clamp(10, 1000);
        Ok(())
    }
    pub fn yoksayilir(&self, kimlik: &str) -> bool {
        let k = kimlik.to_lowercase();
        !k.is_empty() && (self.yoksay.iter().any(|y| y.to_lowercase() == k) || (self.parola_yoneticileri && parola_yoneticisi(&k)))
    }
    pub fn ucbirim(&self, kimlik: &str) -> bool {
        let k = kimlik.to_lowercase();
        let son = k.rsplit('.').next().unwrap_or(&k);
        UCBIRIM.iter().any(|u| *u == son || k.ends_with(&format!(".{u}"))) || self.ucbirimler.iter().any(|u| u.to_lowercase() == k)
    }
}

pub fn parola_yoneticisi(kimlik: &str) -> bool {
    let k = kimlik.to_lowercase();
    PAROLA.iter().any(|p| k.contains(p))
}

pub fn klasor(degisken: &str, ev: &str) -> PathBuf {
    std::env::var_os(degisken)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(ev))
}

/// Yarım kalmasın diye önce yanına yazar, sonra yerine koyar. İzin 600.
pub fn gizli_yaz(yol: &Path, b: &[u8]) -> std::io::Result<()> {
    if let Some(k) = yol.parent() {
        std::fs::create_dir_all(k)?;
    }
    let gecici = yol.with_extension("yeni");
    let _ = std::fs::remove_file(&gecici);
    let mut d = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&gecici)?;
    d.write_all(b)?;
    drop(d);
    std::fs::rename(gecici, yol)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn uygulamalar() {
        let mut a = Ayar::default();
        assert!(a.yoksayilir("org.keepassxc.KeePassXC") && a.yoksayilir("com.bitwarden.desktop"));
        assert!(!a.yoksayilir("firefox") && !a.yoksayilir(""));
        a.parola_yoneticileri = false;
        a.yoksay = vec!["Firefox".into()];
        assert!(a.yoksayilir("firefox") && !a.yoksayilir("org.keepassxc.KeePassXC"));
        for u in ["org.kde.konsole", "Alacritty", "kitty", "foot", "com.mitchellh.ghostty", "org.gnome.Terminal", "org.wezfurlong.wezterm"] {
            assert!(a.ucbirim(u), "{u}");
        }
        for u in ["org.kde.kwrite", "code", "firefox", "org.kde.kate", ""] {
            assert!(!a.ucbirim(u), "{u}");
        }
        a.ucbirimler = vec!["benim-ucbirim".into()];
        assert!(a.ucbirim("benim-ucbirim"));
    }

    #[test]
    fn degistirme() {
        let mut a = Ayar::default();
        a.degistir("adet", 5.into()).unwrap();
        assert_eq!(a.adet, 10);
        assert!(a.degistir("yok", true.into()).is_err());
        assert!(a.degistir("gun", "x".into()).is_err());
        assert_eq!(a.gun, 30);
        a.degistir("yoksay", serde_json::json!(["a"])).unwrap();
        assert_eq!(a.yoksay, ["a"]);
    }

    #[test]
    fn dosya() {
        use std::os::unix::fs::PermissionsExt;
        let k = std::env::temp_dir().join(format!("stash-ayar-{}", std::process::id()));
        let y = k.join("stash.json");
        assert_eq!(Ayar::oku(&y), Ayar::default());
        let mut a = Ayar::default();
        a.gun = 7;
        a.yaz(&y).unwrap();
        assert_eq!(Ayar::oku(&y), a);
        assert_eq!(std::fs::metadata(&y).unwrap().permissions().mode() & 0o777, 0o600);
        std::fs::write(&y, "bozuk").unwrap();
        assert_eq!(Ayar::oku(&y), Ayar::default());
        std::fs::remove_dir_all(k).unwrap();
    }
}
