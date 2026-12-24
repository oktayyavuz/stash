//! Genel kısayol: KGlobalAccel'e D-Bus üzerinden kaydolur. Tuş, Sistem Ayarları'ndan değiştirilebilir.

use ordered_stream::OrderedStreamExt;
use zbus::{Connection, MatchRule, MessageStream, block_on};

const HIZMET: &str = "org.kde.kglobalaccel";
const EYLEM: &str = "ac";
const SHIFT: i32 = 0x0200_0000;
const ALT: i32 = 0x0800_0000;
const META: i32 = 0x1000_0000;
const V: i32 = 0x56;
/// Meta+V Klipper'ındır, dokunulmaz. İlki doluysa sıradaki denenir.
const ADAYLAR: [i32; 2] = [META | SHIFT | V, META | ALT | V];

fn kimlik() -> Vec<&'static str> {
    vec![crate::AD, EYLEM, "Stash", "Desteyi aç"]
}

fn cagir<T, Y>(hat: &Connection, uye: &str, govde: T) -> zbus::Result<Y>
where
    T: serde::Serialize + zbus::Type,
    Y: serde::de::DeserializeOwned + zbus::Type,
{
    let y = block_on(hat.call_method(Some(HIZMET), "/kglobalaccel", Some("org.kde.KGlobalAccel"), uye, &govde))?;
    y.body().deserialize::<Y>()
}

/// Kısayolu kaydeder ve basıldıkça `basildi` çağırır; dönmez.
pub fn dinle(hat: &Connection, basildi: impl Fn()) -> zbus::Result<()> {
    cagir::<_, ()>(hat, "doRegister", (kimlik(),))?;
    let bos = ADAYLAR.into_iter().find(|t| cagir::<_, bool>(hat, "isGlobalShortcutAvailable", (*t, crate::AD)).unwrap_or(false));
    let tus = bos.map_or(vec![], |t| vec![t]);
    // 8: varsayılan değer. 2: etkinleştir; kullanıcının önceden seçtiği tuş varsa o geçerli kalır.
    let _: Vec<i32> = cagir(hat, "setShortcut", (kimlik(), vec![ADAYLAR[0]], 8u32))?;
    let alinan: Vec<i32> = cagir(hat, "setShortcut", (kimlik(), tus, 2u32))?;
    if alinan.iter().all(|t| *t == 0) {
        eprintln!("stash: kısayol atanmamış; Sistem Ayarları > Kısayollar > Stash'ten seçebilirsin");
    }
    let yol: zbus::OwnedObjectPath = cagir(hat, "getComponent", (crate::AD,))?;
    let kural = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.kde.kglobalaccel.Component")
        .member("globalShortcutPressed")
        .path(yol)
        .build()?;
    let mut l = block_on(MessageStream::for_match_rule(kural, hat, None))?;
    while let Some(m) = block_on(l.next()) {
        if m?.body().deserialize::<(String, String, i64)>().is_ok_and(|(_, e, _)| e == EYLEM) {
            basildi();
        }
    }
    Ok(())
}

/// Kapanınca tuş boşa düşmesin; atama Sistem Ayarları'nda kalır.
pub fn birak(hat: &Connection) {
    let _: zbus::Result<()> = cagir(hat, "setInactive", (kimlik(),));
}

/// Ayar penceresinde göstermek için: "Meta+Shift+V" ya da boş.
pub async fn suanki(hat: &Connection) -> String {
    let y = hat.call_method(Some(HIZMET), "/kglobalaccel", Some("org.kde.KGlobalAccel"), "shortcut", &(kimlik(),)).await;
    let l: Vec<i32> = y.ok().and_then(|y| y.body().deserialize().ok()).unwrap_or_default();
    l.first().map_or(String::new(), |t| ad(*t))
}

fn ad(t: i32) -> String {
    let mut s = String::new();
    for (m, a) in [(META, "Meta+"), (0x0400_0000, "Ctrl+"), (ALT, "Alt+"), (SHIFT, "Shift+")] {
        if t & m != 0 {
            s += a;
        }
    }
    let k = t & 0x01ff_ffff;
    s + &match k {
        0 => return String::new(),
        0x20 => "Boşluk".to_string(),
        0x0100_0006 => "Insert".into(),
        0x0100_0009 => "Print".into(),
        0x0100_0030..=0x0100_004f => format!("F{}", k - 0x0100_002f),
        k => char::from_u32(k as u32).map_or_else(|| "?".into(), |c| c.to_string()),
    }
}

#[cfg(test)]
mod testler {
    #[test]
    fn tus_adlari() {
        assert_eq!(super::ad(super::ADAYLAR[0]), "Meta+Shift+V");
        assert_eq!(super::ad(0x0100_0033), "F4");
        assert_eq!(super::ad(0), "");
    }
}
