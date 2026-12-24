//! Kartların listesi ve saklanması.
//!
//! Her kartın verisi `<kök>/kartlar/<id>/` klasöründe, listesi `<kök>/dizin.json` dosyasındadır.
//! İki kök var: disk (~/.local/state/stash) ve "yalnız bellekte" kipinde kullanılan geçici kök ($XDG_RUNTIME_DIR/stash).

use crate::ayar::{Ayar, gizli_yaz};
use crate::resim;
use crate::tur::{self, Tur};
use crate::uygulama::Uygulama;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::{DirBuilder, File};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const EN_BUYUK_METIN: usize = 8 << 20;
pub const EN_BUYUK_RESIM: usize = 64 << 20;
const TOPLAM: u64 = 600 << 20;
const ARANAN: usize = 20_000;
/// Karta sığandan biraz fazlası.
const OZET: usize = 480;

/// Panodan okunan ham içerik.
#[derive(Default, Clone)]
pub struct Yeni {
    pub metin: Option<String>,
    pub html: Option<(String, Vec<u8>)>,
    pub rtf: Option<(String, Vec<u8>)>,
    pub resim: Option<(String, Vec<u8>)>,
    pub liste: Option<String>,
    pub uyg: Option<Uygulama>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Parca {
    pub tip: String,
    pub mime: String,
    pub dosya: String,
    pub boyut: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DosyaOzeti {
    pub ad: String,
    pub simge: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Kart {
    pub id: u64,
    pub tur: Tur,
    pub zaman: u64,
    pub ozut: u64,
    #[serde(default)]
    pub ad: String,
    /// İğneliyse sırası.
    #[serde(default)]
    pub igne: Option<u32>,
    #[serde(default)]
    pub ozet: String,
    #[serde(default)]
    pub harf: u64,
    #[serde(default)]
    pub satir: u64,
    #[serde(default)]
    pub dil: Option<String>,
    #[serde(default)]
    pub renk: Option<[u8; 4]>,
    #[serde(default)]
    pub alan: String,
    #[serde(default)]
    pub yol: String,
    #[serde(default)]
    pub dosyalar: Vec<DosyaOzeti>,
    #[serde(default)]
    pub dosya_sayisi: usize,
    #[serde(default)]
    pub boy: Option<(u32, u32)>,
    #[serde(default)]
    pub bozuk: bool,
    #[serde(default)]
    pub uyg: Option<Uygulama>,
    pub parcalar: Vec<Parca>,
    #[serde(skip)]
    pub aranan: String,
    /// İçeriğin `aranan` içinde başladığı harf.
    #[serde(skip)]
    govde_basi: usize,
    /// Verisi hangi kökte: true disk, false geçici.
    #[serde(skip)]
    pub diskte: bool,
}

impl Kart {
    fn parca(&self, tip: &str) -> Option<&Parca> {
        self.parcalar.iter().find(|p| p.tip == tip)
    }
    fn boyut(&self) -> u64 {
        self.parcalar.iter().map(|p| p.boyut).sum()
    }
}

/// Kaydedilmeye hazır kart ve dosyaları. Ağır iş (resim çözme) kilit dışında burada yapılır.
pub struct Hazir {
    pub kart: Kart,
    dosyalar: Vec<(String, Vec<u8>)>,
}

pub fn hazirla(y: Yeni, simdi: u64) -> Option<Hazir> {
    let mut k = Kart {
        id: 0,
        tur: Tur::Yazi,
        zaman: simdi,
        ozut: 0,
        ad: String::new(),
        igne: None,
        ozet: String::new(),
        harf: 0,
        satir: 0,
        dil: None,
        renk: None,
        alan: String::new(),
        yol: String::new(),
        dosyalar: vec![],
        dosya_sayisi: 0,
        boy: None,
        bozuk: false,
        uyg: y.uyg,
        parcalar: vec![],
        aranan: String::new(),
        govde_basi: 0,
        diskte: true,
    };
    let mut dosyalar: Vec<(String, Vec<u8>)> = vec![];
    let mut koy = |k: &mut Kart, tip: &str, mime: &str, dosya: String, b: Vec<u8>| {
        k.parcalar.push(Parca { tip: tip.into(), mime: mime.into(), dosya: dosya.clone(), boyut: b.len() as u64 });
        dosyalar.push((dosya, b));
    };

    let yollar = y.liste.as_deref().map(tur::dosya_yollari).unwrap_or_default();
    if !yollar.is_empty() {
        k.tur = Tur::Dosya;
        k.dosya_sayisi = yollar.len();
        k.dosyalar = yollar
            .iter()
            .take(40)
            .map(|p| {
                let yol = Path::new(p);
                let ad = yol.file_name().map(|a| a.to_string_lossy().into_owned()).unwrap_or_else(|| "/".into());
                let simge = if yol.is_dir() { "folder" } else { tur::dosya_simgesi(&ad) };
                DosyaOzeti { simge: simge.into(), ad }
            })
            .collect();
        let liste: String = yollar.iter().map(|p| format!("file://{}\r\n", tur::yuzde_yaz(p))).collect();
        k.ozut = resim::parmak("dosya", liste.as_bytes());
        k.ozet = k.dosyalar.iter().take(12).map(|d| d.ad.as_str()).collect::<Vec<_>>().join("\n");
        // Tek bir resim dosyasıysa kartta kendisi görünsün.
        if let [tek] = &yollar[..]
            && tur::dosya_simgesi(tek) == "image-x-generic"
            && std::fs::metadata(tek).is_ok_and(|m| m.is_file() && m.len() < 40 << 20)
            && let Some(r) = std::fs::read(tek).ok().and_then(|b| resim::kucult(&b).ok())
        {
            k.boy = Some((r.g, r.y));
            koy(&mut k, "kucuk", "", "kucuk".into(), r.veri);
        }
        koy(&mut k, "dosyalar", "text/uri-list", "dosyalar".into(), liste.into_bytes());
    } else if let Some((mime, b)) = y.resim {
        k.tur = Tur::Resim;
        let uzanti = match mime.as_str() {
            "image/jpeg" => "jpg",
            "image/svg+xml" => "svg",
            m => m.strip_prefix("image/").unwrap_or("png").trim_start_matches("x-"),
        }
        .to_string();
        match resim::kucult(&b) {
            Ok(r) => {
                k.ozut = r.ozut;
                k.boy = Some((r.g, r.y));
                koy(&mut k, "kucuk", "", "kucuk".into(), r.veri);
            }
            Err(_) => {
                k.ozut = resim::parmak("resim", &b);
                k.bozuk = true;
            }
        }
        let ad = format!("Resim {}.{uzanti}", tarih(simdi));
        koy(&mut k, "resim", &mime, ad, b);
    } else {
        let metin = match y.metin.filter(|m| !m.trim().is_empty()) {
            Some(m) => m,
            None => y.html.as_ref().map(|(_, h)| tur::htmlden_metin(&tur::metne(h))).or(y.liste).filter(|m| !m.trim().is_empty())?,
        };
        let (t, dil) = tur::tani(&metin);
        k.tur = t;
        k.dil = dil.map(Into::into);
        k.ozut = resim::parmak("yazi", metin.as_bytes());
        k.ozet = tur::ozet(&metin, OZET);
        k.harf = metin.trim().chars().count() as u64;
        k.satir = metin.trim().lines().count() as u64;
        k.renk = tur::renk_oku(&metin);
        if t == Tur::Baglanti && let Some((a, y)) = tur::baglanti(&metin) {
            (k.alan, k.yol) = (a, y);
        }
        k.aranan = metin.chars().take(ARANAN).collect();
        koy(&mut k, "metin", "text/plain;charset=utf-8", "metin".into(), metin.into_bytes());
        if let Some((m, b)) = y.html {
            koy(&mut k, "html", &m, "html".into(), b);
        }
        if let Some((m, b)) = y.rtf {
            koy(&mut k, "rtf", &m, "rtf".into(), b);
        }
    }
    aranani_kur(&mut k, None);
    Some(Hazir { kart: k, dosyalar })
}

/// Arama metni: kartın adı, türü, geldiği uygulama ve içeriğin başı.
fn aranani_kur(k: &mut Kart, metin: Option<&str>) {
    let govde: String = match metin {
        Some(m) => m.chars().take(ARANAN).collect(),
        None if !k.aranan.is_empty() => std::mem::take(&mut k.aranan),
        None => k.ozet.clone(),
    };
    let uyg = k.uyg.as_ref().map_or("", |u| u.ad.as_str());
    let bas = format!("{}\n{}\n{uyg}\n", k.ad, k.tur.aranan());
    k.govde_basi = bas.chars().count();
    k.aranan = tur::sadelestir(&(bas + &govde));
}

pub fn simdi() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn tarih(ms: u64) -> String {
    let s = (ms / 1000) as libc::time_t;
    let t = unsafe {
        let mut t: libc::tm = std::mem::zeroed();
        libc::localtime_r(&s, &mut t);
        t
    };
    format!("{:04}-{:02}-{:02} {:02}.{:02}.{:02}", t.tm_year + 1900, t.tm_mon + 1, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec)
}

/// Panoya sunulacak veri. Dosya önceden açılır; kart silinse de yapıştırma yarıda kalmaz.
#[derive(Clone)]
pub enum Veri {
    Bellek(Arc<Vec<u8>>),
    Dosya(Arc<File>),
}

#[derive(Default, Serialize, Deserialize)]
struct Dizin {
    surum: u32,
    kartlar: Vec<Kart>,
}

pub struct Depo {
    disk: PathBuf,
    gecici: PathBuf,
    /// En yeni başta.
    pub kartlar: Vec<Kart>,
    sonraki: u64,
    /// Geri alınabilecek son silinenler (yalnız bellekte).
    cop: Vec<(Kart, Vec<(String, Vec<u8>)>)>,
}

fn klasor_ac(k: &Path) -> std::io::Result<()> {
    DirBuilder::new().recursive(true).mode(0o700).create(k)
}

impl Depo {
    pub fn ac(disk: PathBuf, gecici: PathBuf) -> std::io::Result<Depo> {
        let mut d = Depo { disk, gecici, kartlar: vec![], sonraki: 1, cop: vec![] };
        klasor_ac(&d.disk)?;
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&d.disk, std::fs::Permissions::from_mode(0o700))?;
        }
        d.kartlar = d.yukle(true);
        let gecici = d.yukle(false);
        d.kartlar.extend(gecici);
        d.kartlar.sort_by_key(|k| std::cmp::Reverse(k.zaman));
        d.sonraki = d.kartlar.iter().map(|k| k.id).max().unwrap_or(0) + 1;
        d.artiklari_sil();
        Ok(d)
    }
    fn kok(&self, diskte: bool) -> &Path {
        if diskte { &self.disk } else { &self.gecici }
    }
    pub fn klasor(&self, k: &Kart) -> PathBuf {
        self.kok(k.diskte).join("kartlar").join(k.id.to_string())
    }
    fn yukle(&self, diskte: bool) -> Vec<Kart> {
        let kok = self.kok(diskte);
        let oku = |ad: &str| std::fs::read(kok.join(ad)).ok().and_then(|b| serde_json::from_slice::<Dizin>(&b).ok());
        let mut l = oku("dizin.json").or_else(|| oku("dizin.yedek.json")).unwrap_or_default().kartlar;
        l.retain_mut(|k| {
            k.diskte = diskte;
            let kl = self.klasor(k);
            let metin = k.parca("metin").and_then(|p| std::fs::read_to_string(kl.join(&p.dosya)).ok());
            aranani_kur(k, metin.as_deref());
            k.parcalar.iter().all(|p| kl.join(&p.dosya).is_file())
        });
        l
    }
    /// Dizinde olmayan kart klasörleri (yarıda kalmış yazma) kalmasın.
    fn artiklari_sil(&self) {
        for diskte in [true, false] {
            for g in std::fs::read_dir(self.kok(diskte).join("kartlar")).into_iter().flatten().flatten() {
                let ad = g.file_name().to_string_lossy().into_owned();
                if !self.kartlar.iter().any(|k| k.diskte == diskte && k.id.to_string() == ad) {
                    let _ = std::fs::remove_dir_all(g.path());
                }
            }
        }
    }
    pub fn kaydet(&self) {
        for diskte in [true, false] {
            let kok = self.kok(diskte);
            let kartlar: Vec<Kart> = self.kartlar.iter().filter(|k| k.diskte == diskte).cloned().collect();
            let y = kok.join("dizin.json");
            if kartlar.is_empty() && !y.exists() {
                continue;
            }
            let _ = klasor_ac(kok);
            // Yedek, yalnız son yazma yarıda kalırsa işe yarar; silinen kart orada kalmasın diye hemen yenilenir.
            let b = serde_json::to_vec(&Dizin { surum: 1, kartlar }).unwrap();
            if let Err(e) = gizli_yaz(&y, &b).and_then(|_| gizli_yaz(&kok.join("dizin.yedek.json"), &b)) {
                eprintln!("stash: geçmiş yazılamadı: {e}");
            }
        }
    }
    fn dosyalari_yaz(&self, k: &Kart, dosyalar: &[(String, Vec<u8>)]) -> std::io::Result<()> {
        let kl = self.klasor(k);
        let _ = std::fs::remove_dir_all(&kl);
        klasor_ac(&kl)?;
        dosyalar.iter().try_for_each(|(ad, b)| gizli_yaz(&kl.join(ad), b))
    }

    /// Yeni içeriği ekler. Aynısı varsa çoğaltmaz, öne alır. Kartın kimliği döner.
    pub fn ekle(&mut self, h: Hazir, a: &Ayar) -> Option<u64> {
        let Hazir { kart: mut y, dosyalar } = h;
        if let Some(i) = self.kartlar.iter().position(|k| k.ozut == y.ozut && (k.tur == Tur::Resim) == (y.tur == Tur::Resim)) {
            let mut e = self.kartlar.remove(i);
            e.zaman = y.zaman;
            e.uyg = y.uyg.or(e.uyg);
            let id = e.id;
            // Biçimli hali sonradan gelmiş olabilir; eldekini zenginleştir ama eksiltme.
            if y.parcalar.iter().any(|p| e.parca(&p.tip).is_none()) {
                (y.id, y.ad, y.igne, y.diskte, y.uyg) = (e.id, e.ad.clone(), e.igne, e.diskte, e.uyg.clone());
                if self.dosyalari_yaz(&y, &dosyalar).is_ok() {
                    e = y;
                }
            }
            let kl = self.klasor(&e);
            aranani_kur_diskten(&mut e, &kl);
            self.kartlar.insert(0, e);
            self.kaydet();
            return Some(id);
        }
        y.id = self.sonraki;
        y.diskte = !a.bellekte;
        if let Err(e) = self.dosyalari_yaz(&y, &dosyalar) {
            eprintln!("stash: kart yazılamadı: {e}");
            let _ = std::fs::remove_dir_all(self.klasor(&y));
            return None;
        }
        self.sonraki += 1;
        let id = y.id;
        self.kartlar.insert(0, y);
        self.buda(a, simdi());
        self.kaydet();
        Some(id)
    }

    /// Adet, süre ve toplam boyut sınırını uygular. Bir şey silindiyse `true`.
    pub fn buda(&mut self, a: &Ayar, simdi: u64) -> bool {
        let (mut adet, mut toplam) = (0usize, 0u64);
        let mut giden = vec![];
        for k in &self.kartlar {
            if k.igne.is_some() {
                continue;
            }
            adet += 1;
            toplam += k.boyut();
            let eski = a.gun > 0 && simdi.saturating_sub(k.zaman) > a.gun * 86_400_000;
            // En yeni kart tek başına sınırı aşsa da kalır.
            if adet > a.adet || eski || (toplam > TOPLAM && adet > 1) {
                giden.push(k.id);
            }
        }
        for id in &giden {
            self.at(*id);
        }
        !giden.is_empty()
    }
    /// Süresi ilk dolacak karta kaç ms kaldı?
    pub fn siradaki_sure(&self, a: &Ayar, simdi: u64) -> Option<u64> {
        if a.gun == 0 {
            return None;
        }
        self.kartlar.iter().filter(|k| k.igne.is_none()).map(|k| (k.zaman + a.gun * 86_400_000).saturating_sub(simdi)).min()
    }
    fn at(&mut self, id: u64) -> Option<Kart> {
        let i = self.kartlar.iter().position(|k| k.id == id)?;
        let k = self.kartlar.remove(i);
        let _ = std::fs::remove_dir_all(self.klasor(&k));
        Some(k)
    }
    pub fn bul(&self, id: u64) -> Option<&Kart> {
        self.kartlar.iter().find(|k| k.id == id)
    }
    pub fn one_al(&mut self, id: u64, simdi: u64) {
        if let Some(i) = self.kartlar.iter().position(|k| k.id == id) {
            let mut k = self.kartlar.remove(i);
            k.zaman = simdi;
            self.kartlar.insert(0, k);
            self.kaydet();
        }
    }
    pub fn sil(&mut self, id: u64) -> bool {
        let Some(k) = self.bul(id) else { return false };
        let kl = self.klasor(k);
        // Çok büyük kartları geri almak için bellekte tutma.
        let veriler: Option<Vec<_>> = (k.boyut() < 32 << 20).then(|| k.parcalar.iter().map(|p| std::fs::read(kl.join(&p.dosya)).ok().map(|b| (p.dosya.clone(), b))).collect()).flatten();
        let k = self.at(id).unwrap();
        if let Some(v) = veriler {
            self.cop.push((k, v));
            if self.cop.len() > 10 {
                self.cop.remove(0);
            }
        }
        self.igneleri_sirala();
        self.kaydet();
        true
    }
    pub fn geri_al(&mut self) -> Option<u64> {
        let (k, v) = self.cop.pop()?;
        self.dosyalari_yaz(&k, &v).ok()?;
        let id = k.id;
        let yer = self.kartlar.iter().position(|x| x.zaman <= k.zaman).unwrap_or(self.kartlar.len());
        self.kartlar.insert(yer, k);
        self.igneleri_sirala();
        self.kaydet();
        Some(id)
    }
    /// Deste kapanınca silinenler gerçekten gitsin.
    pub fn copu_bosalt(&mut self) {
        self.cop = vec![];
    }
    pub fn temizle(&mut self, igneliler_de: bool) {
        self.copu_bosalt();
        for id in self.kartlar.iter().filter(|k| igneliler_de || k.igne.is_none()).map(|k| k.id).collect::<Vec<_>>() {
            self.at(id);
        }
        self.kaydet();
    }

    fn igneliler(&self) -> Vec<u64> {
        let mut l: Vec<_> = self.kartlar.iter().filter_map(|k| k.igne.map(|s| (s, std::cmp::Reverse(k.zaman), k.id))).collect();
        l.sort();
        l.into_iter().map(|x| x.2).collect()
    }
    fn igneleri_sirala(&mut self) {
        for (i, id) in self.igneliler().into_iter().enumerate() {
            self.kartlar.iter_mut().find(|k| k.id == id).unwrap().igne = Some(i as u32);
        }
    }
    pub fn ignele(&mut self, id: u64, deger: bool, a: &Ayar) {
        let son = self.igneliler().len() as u32;
        let Some(k) = self.kartlar.iter_mut().find(|k| k.id == id) else { return };
        if k.igne.is_some() != deger {
            k.igne = deger.then_some(son);
            self.igneleri_sirala();
            self.yerlestir(a);
            self.kaydet();
        }
    }
    pub fn ad_ver(&mut self, id: u64, ad: &str) {
        let ad: String = ad.trim().chars().filter(|c| !c.is_control()).take(60).collect();
        let Some(i) = self.kartlar.iter().position(|k| k.id == id) else { return };
        self.kartlar[i].ad = ad;
        let kl = self.klasor(&self.kartlar[i]);
        aranani_kur_diskten(&mut self.kartlar[i], &kl);
        self.kaydet();
    }
    /// İğneli kartı, iğneliler arasında verilen sıraya koyar.
    pub fn tasi(&mut self, id: u64, sira: usize) {
        let mut l = self.igneliler();
        let Some(i) = l.iter().position(|x| *x == id) else { return };
        l.remove(i);
        l.insert(sira.min(l.len()), id);
        for (s, id) in l.into_iter().enumerate() {
            self.kartlar.iter_mut().find(|k| k.id == id).unwrap().igne = Some(s as u32);
        }
        self.kaydet();
    }
    /// "Yalnız bellekte" ayarına göre kartları doğru köke taşır. İğneliler hep disktedir.
    pub fn yerlestir(&mut self, a: &Ayar) {
        for i in 0..self.kartlar.len() {
            let diskte = !a.bellekte || self.kartlar[i].igne.is_some();
            if self.kartlar[i].diskte == diskte {
                continue;
            }
            let eski = self.klasor(&self.kartlar[i]);
            self.kartlar[i].diskte = diskte;
            let yeni = self.klasor(&self.kartlar[i]);
            let tasindi = klasor_ac(&yeni).and_then(|_| {
                self.kartlar[i].parcalar.iter().try_for_each(|p| std::fs::read(eski.join(&p.dosya)).and_then(|b| gizli_yaz(&yeni.join(&p.dosya), &b)))
            });
            if tasindi.is_ok() {
                let _ = std::fs::remove_dir_all(&eski);
            } else {
                let _ = std::fs::remove_dir_all(&yeni);
                self.kartlar[i].diskte = !diskte;
            }
        }
        self.kaydet();
    }

    pub fn ara(&self, sorgu: &str, tur: &str) -> Vec<u64> {
        let s = tur::sadelestir(sorgu);
        let sozler: Vec<&str> = s.split_whitespace().collect();
        let uyar = |k: &&Kart| {
            (match tur {
                "" => true,
                "igneli" => k.igne.is_some(),
                t => k.tur.ad() == t,
            }) && sozler.iter().all(|s| k.aranan.contains(s))
        };
        let mut l: Vec<&Kart> = self.kartlar.iter().filter(uyar).collect();
        if tur == "igneli" {
            l.sort_by_key(|k| k.igne);
        }
        l.into_iter().map(|k| k.id).collect()
    }

    /// Aranan söz kartta görünmeyecek kadar aşağıdaysa, geçtiği yerden bir parça.
    pub fn eslesen_parca(&self, id: u64, sorgu: &str) -> Option<String> {
        let k = self.bul(id)?;
        let s = tur::sadelestir(sorgu);
        let yer = s.split_whitespace().filter_map(|s| k.aranan.find(s)).map(|b| k.aranan[..b].chars().count()).max()?.checked_sub(k.govde_basi)?;
        if yer < 130 {
            return None;
        }
        let p = k.parca("metin")?;
        let m = std::fs::read_to_string(self.klasor(k).join(&p.dosya)).ok()?;
        // Sözcüğün ortasından başlama
        let on: String = m.chars().skip(yer - 30).take(30).collect();
        let geri = on.find(char::is_whitespace).map_or(0, |i| on[i..].chars().count());
        let parca: String = m.chars().skip(yer - geri).take(OZET).collect();
        Some(format!("… {}", tur::ozet(parca.trim_start(), OZET)))
    }

    /// Panoya konacak biçimler: her biri için sunulan adlar ve verisi.
    pub fn sunum(&self, id: u64, duz: bool) -> Option<Vec<(Vec<String>, Veri)>> {
        let k = self.bul(id)?;
        let kl = self.klasor(k);
        let ac = |p: &Parca| -> Option<Veri> {
            let y = kl.join(&p.dosya);
            Some(if p.boyut > 1 << 20 { Veri::Dosya(Arc::new(File::open(y).ok()?)) } else { Veri::Bellek(Arc::new(std::fs::read(y).ok()?)) })
        };
        let duz_adlar = || ["text/plain;charset=utf-8", "text/plain", "UTF8_STRING", "STRING", "TEXT"].map(String::from).to_vec();
        let bellek = |s: String| Veri::Bellek(Arc::new(s.into_bytes()));
        let mut l = vec![];
        for p in &k.parcalar {
            match p.tip.as_str() {
                "metin" => l.push((duz_adlar(), ac(p)?)),
                "html" | "rtf" if !duz => l.push((vec![p.mime.clone()], ac(p)?)),
                "resim" => l.push((vec![p.mime.clone()], ac(p)?)),
                "dosyalar" => {
                    let s = std::fs::read_to_string(kl.join(&p.dosya)).ok()?;
                    let yollar = tur::dosya_yollari(&s);
                    if !duz {
                        let adresler: Vec<&str> = s.lines().collect();
                        l.push((vec!["x-special/gnome-copied-files".into()], bellek(format!("copy\n{}", adresler.join("\n")))));
                        l.push((vec!["text/uri-list".into()], bellek(s.clone())));
                    }
                    l.push((duz_adlar(), bellek(yollar.join("\n"))));
                }
                _ => {}
            }
        }
        (!l.is_empty()).then_some(l)
    }

    pub fn liste(&self) -> Value {
        self.kartlar.iter().map(|k| self.kart_json(k)).collect()
    }
    fn kart_json(&self, k: &Kart) -> Value {
        let kl = self.klasor(k);
        let adres = |tip: &str| k.parca(tip).map(|p| format!("file://{}", tur::yuzde_yaz(&kl.join(&p.dosya).to_string_lossy())));
        json!({
            "id": k.id, "tur": k.tur, "ad": k.ad, "igne": k.igne.is_some(), "zaman": k.zaman, "ozet": k.ozet,
            "harf": k.harf, "satir": k.satir, "dil": k.dil, "renk": k.renk, "alan": k.alan, "yol": k.yol,
            "dosyalar": k.dosyalar.iter().take(6).collect::<Vec<_>>(), "dosyaSayisi": k.dosya_sayisi,
            "g": k.boy.map(|b| b.0), "y": k.boy.map(|b| b.1), "bozuk": k.bozuk, "uyg": k.uyg,
            "kucuk": adres("kucuk"), "resim": adres("resim"), "boyut": k.boyut(), "bicimli": k.parca("html").is_some() || k.parca("rtf").is_some(),
        })
    }
    /// Büyük önizleme ve dışarı sürükleme için içeriğin tamamı.
    pub fn icerik(&self, id: u64) -> Value {
        const EN_COK: usize = 200_000;
        let Some(k) = self.bul(id) else { return Value::Null };
        let kl = self.klasor(k);
        let oku = |tip: &str| k.parca(tip).and_then(|p| std::fs::read(kl.join(&p.dosya)).ok()).map(|b| tur::metne(&b));
        let metin = oku("metin").unwrap_or_default();
        let kesik = metin.chars().nth(EN_COK).is_some();
        let liste = oku("dosyalar").unwrap_or_default();
        let dosyalar: Vec<Value> = tur::dosya_yollari(&liste)
            .iter()
            .map(|y| {
                let m = std::fs::metadata(y);
                let p = Path::new(y);
                let ad = p.file_name().map(|a| a.to_string_lossy().into_owned()).unwrap_or_else(|| y.clone());
                json!({ "ad": ad, "klasor": p.parent().map(|k| k.to_string_lossy()), "var": m.is_ok(), "boyut": m.as_ref().map_or(0, |m| m.len()),
                    "simge": if m.is_ok_and(|m| m.is_dir()) { "folder" } else { tur::dosya_simgesi(&ad) } })
            })
            .collect();
        json!({ "id": id, "metin": if kesik { metin.chars().take(EN_COK).collect() } else { metin }, "kesik": kesik, "liste": liste, "dosyalar": dosyalar })
    }
}

fn aranani_kur_diskten(k: &mut Kart, kl: &Path) {
    let m = k.parca("metin").and_then(|p| std::fs::read_to_string(kl.join(&p.dosya)).ok());
    aranani_kur(k, Some(m.as_deref().unwrap_or(&k.ozet.clone())));
}

#[cfg(test)]
mod testler {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct Kok(PathBuf);
    impl Drop for Kok {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn kok() -> Kok {
        static N: AtomicU32 = AtomicU32::new(0);
        Kok(std::env::temp_dir().join(format!("stash-depo-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed))))
    }
    fn ac(k: &Kok) -> Depo {
        Depo::ac(k.0.join("disk"), k.0.join("gecici")).unwrap()
    }
    fn yazi(s: &str) -> Hazir {
        hazirla(Yeni { metin: Some(s.into()), ..Default::default() }, simdi()).unwrap()
    }
    fn png(renk: u8) -> Vec<u8> {
        let mut v = Vec::new();
        image::RgbaImage::from_pixel(40, 20, image::Rgba([renk, 0, 0, 255])).write_to(&mut std::io::Cursor::new(&mut v), image::ImageFormat::Png).unwrap();
        v
    }
    fn ozetler(d: &Depo) -> Vec<&str> {
        d.kartlar.iter().map(|k| k.ozet.as_str()).collect()
    }
    fn metin_of(d: &Depo, id: u64, duz: bool, mime: &str) -> Option<String> {
        d.sunum(id, duz)?.into_iter().find(|(m, _)| m.iter().any(|x| x == mime)).map(|(_, v)| match v {
            Veri::Bellek(b) => String::from_utf8(b.to_vec()).unwrap(),
            Veri::Dosya(_) => panic!(),
        })
    }

    #[test]
    fn ayni_icerik_cogalmaz_one_gecer() {
        let (k, a) = (kok(), Ayar::default());
        let mut d = ac(&k);
        let bir = d.ekle(yazi("bir"), &a).unwrap();
        d.ekle(yazi("iki"), &a);
        assert_eq!(d.ekle(yazi("bir"), &a), Some(bir));
        assert_eq!(ozetler(&d), ["bir", "iki"]);
        let r = |b| hazirla(Yeni { resim: Some(("image/png".into(), b)), ..Default::default() }, simdi()).unwrap();
        let id = d.ekle(r(png(9)), &a).unwrap();
        d.ekle(r(png(200)), &a);
        assert_eq!(d.ekle(r(png(9)), &a), Some(id));
        assert_eq!(d.kartlar.len(), 4);
    }

    #[test]
    fn bicimli_hali_sonradan_gelince_eklenir_duz_hali_silmez() {
        let (k, a) = (kok(), Ayar::default());
        let mut d = ac(&k);
        let id = d.ekle(yazi("kalın yazı"), &a).unwrap();
        d.ad_ver(id, "Ad");
        let z = Yeni { metin: Some("kalın yazı".into()), html: Some(("text/html".into(), b"<b>kal\xc4\xb1n yaz\xc4\xb1</b>".to_vec())), ..Default::default() };
        d.ekle(hazirla(z, simdi()).unwrap(), &a);
        d.ekle(yazi("kalın yazı"), &a);
        assert_eq!(d.kartlar.len(), 1);
        assert_eq!(d.kartlar[0].ad, "Ad");
        assert_eq!(metin_of(&d, id, false, "text/html").unwrap(), "<b>kalın yazı</b>");
        assert_eq!(metin_of(&d, id, true, "text/html"), None);
        assert_eq!(metin_of(&d, id, true, "text/plain").unwrap(), "kalın yazı");
        assert_eq!(d.ara("kalin", "").len(), 1);
    }

    #[test]
    fn adet_ve_sure_siniri_igneliye_dokunmaz() {
        let k = kok();
        let mut a = Ayar { adet: 3, gun: 2, ..Default::default() };
        let mut d = ac(&k);
        let ilk = d.ekle(yazi("iğneli"), &a).unwrap();
        d.ignele(ilk, true, &a);
        for i in 0..6 {
            d.ekle(yazi(&format!("n{i}")), &a);
        }
        assert_eq!(ozetler(&d), ["n5", "n4", "n3", "iğneli"]);
        assert_eq!(std::fs::read_dir(k.0.join("disk/kartlar")).unwrap().count(), 4);
        let s = simdi();
        assert!(d.siradaki_sure(&a, s).unwrap() <= 2 * 86_400_000);
        assert!(d.buda(&a, s + 3 * 86_400_000));
        assert_eq!(ozetler(&d), ["iğneli"]);
        a.gun = 0;
        assert_eq!(d.siradaki_sure(&a, s), None);
    }

    #[test]
    fn kapanip_acilinca_durur_izinler_600() {
        let (k, a) = (kok(), Ayar::default());
        let mut d = ac(&k);
        let id = d.ekle(yazi("kalıcı metin"), &a).unwrap();
        std::fs::create_dir_all(k.0.join("disk/kartlar/999")).unwrap();
        let d = ac(&k);
        assert_eq!(ozetler(&d), ["kalıcı metin"]);
        assert_eq!(d.ara("KALICI", "yazi"), [id]);
        assert!(!k.0.join("disk/kartlar/999").exists());
        let izin = |y: &str| std::fs::metadata(k.0.join(y)).unwrap().permissions().mode() & 0o777;
        assert_eq!((izin("disk"), izin("disk/kartlar/1"), izin("disk/dizin.json"), izin("disk/kartlar/1/metin")), (0o700, 0o700, 0o600, 0o600));
        // Dizin yarım yazılmışsa yedekten
        std::fs::write(k.0.join("disk/dizin.json"), "{").unwrap();
        assert_eq!(ac(&k).kartlar.len(), 1);
    }

    #[test]
    fn yalniz_bellekte_diske_yazmaz() {
        let k = kok();
        let mut a = Ayar::default();
        let mut d = ac(&k);
        d.ekle(yazi("önce diskteydi"), &a);
        a.bellekte = true;
        d.yerlestir(&a);
        let id = d.ekle(yazi("gizli kalsın"), &a).unwrap();
        let diskte = || {
            let mut s = String::new();
            let mut y = vec![k.0.join("disk")];
            while let Some(p) = y.pop() {
                for g in std::fs::read_dir(p).unwrap().flatten() {
                    if g.path().is_dir() { y.push(g.path()) } else { s += &String::from_utf8_lossy(&std::fs::read(g.path()).unwrap()) }
                }
            }
            s
        };
        assert!(!diskte().contains("gizli") && !diskte().contains("diskteydi"));
        d.ignele(id, true, &a);
        assert!(diskte().contains("gizli kalsın"));
        d.ignele(id, false, &a);
        assert!(!diskte().contains("gizli"));
        assert_eq!(ac(&k).kartlar.len(), 2);
        a.bellekte = false;
        d.yerlestir(&a);
        assert!(diskte().contains("gizli kalsın"));
    }

    #[test]
    fn aranan_yer_kartta_gorunur() {
        let (k, a) = (kok(), Ayar::default());
        let mut d = ac(&k);
        let uzun = format!("Başlangıç {} burada İĞNE saklı duruyor", "dolgu ".repeat(200));
        let id = d.ekle(yazi(&uzun), &a).unwrap();
        assert_eq!(d.ara("igne sakli", ""), [id]);
        let p = d.eslesen_parca(id, "igne").unwrap();
        assert!(p.starts_with("… ") && p.contains("burada İĞNE saklı") && p.chars().count() < 80, "{p}");
        assert_eq!(d.eslesen_parca(id, "baslangic"), None);
        assert_eq!(d.eslesen_parca(id, "yazi"), None);
        assert_eq!(ac(&k).eslesen_parca(id, "igne").unwrap(), p);
    }

    #[test]
    fn silme_geri_alma_temizleme() {
        let (k, a) = (kok(), Ayar::default());
        let mut d = ac(&k);
        let ids: Vec<u64> = ["a1", "a2", "a3"].iter().map(|s| d.ekle(yazi(s), &a).unwrap()).collect();
        d.kartlar.iter_mut().for_each(|k| k.zaman = k.id * 1000);
        assert!(d.sil(ids[1]) && !d.sil(99));
        assert!(!std::fs::read_to_string(k.0.join("disk/dizin.yedek.json")).unwrap().contains("a2"));
        assert_eq!(d.geri_al(), Some(ids[1]));
        assert_eq!(ozetler(&d), ["a3", "a2", "a1"]);
        assert_eq!(d.geri_al(), None);
        d.ignele(ids[0], true, &a);
        d.temizle(false);
        assert_eq!(ozetler(&d), ["a1"]);
        d.temizle(true);
        assert!(d.kartlar.is_empty());
        assert_eq!(std::fs::read_dir(k.0.join("disk/kartlar")).unwrap().count(), 0);
    }

    #[test]
    fn igneli_sira_ve_ad() {
        let (k, a) = (kok(), Ayar::default());
        let mut d = ac(&k);
        let ids: Vec<u64> = ["x", "y", "z"].iter().map(|s| d.ekle(yazi(s), &a).unwrap()).collect();
        ids.iter().for_each(|i| d.ignele(*i, true, &a));
        assert_eq!(d.ara("", "igneli"), ids);
        d.tasi(ids[2], 0);
        assert_eq!(d.ara("", "igneli"), [ids[2], ids[0], ids[1]]);
        d.tasi(ids[2], 99);
        assert_eq!(d.ara("", "igneli"), [ids[0], ids[1], ids[2]]);
        d.ad_ver(ids[1], "  İmza metni\n ");
        assert_eq!(d.bul(ids[1]).unwrap().ad, "İmza metni");
        assert_eq!(d.ara("imza", ""), [ids[1]]);
        d.ignele(ids[0], false, &a);
        assert_eq!(ac(&k).ara("", "igneli"), [ids[1], ids[2]]);
    }

    #[test]
    fn turler_ve_sunum() {
        let (k, a) = (kok(), Ayar::default());
        let mut d = ac(&k);
        let bos = |y: Yeni| hazirla(y, 0).is_none();
        assert!(bos(Yeni::default()) && bos(Yeni { metin: Some(" \n ".into()), ..Default::default() }));
        let dosya = Yeni { liste: Some("file:///yok/Rapor%20son.pdf\r\nfile:///yok/b.png\r\n".into()), metin: Some("/yok/Rapor son.pdf".into()), ..Default::default() };
        let id = d.ekle(hazirla(dosya, simdi()).unwrap(), &a).unwrap();
        let kart = d.bul(id).unwrap();
        assert_eq!((kart.tur, kart.dosya_sayisi, kart.dosyalar[0].simge.as_str()), (Tur::Dosya, 2, "application-pdf"));
        assert_eq!(metin_of(&d, id, false, "text/uri-list").unwrap(), "file:///yok/Rapor%20son.pdf\r\nfile:///yok/b.png\r\n");
        assert!(metin_of(&d, id, false, "x-special/gnome-copied-files").unwrap().starts_with("copy\nfile:///yok/Rapor"));
        assert_eq!(metin_of(&d, id, true, "text/plain").unwrap(), "/yok/Rapor son.pdf\n/yok/b.png");
        // Tarayıcıdan sürüklenen bağlantı da uri-list ile gelir
        let b = hazirla(Yeni { liste: Some("https://ornek.com/a".into()), ..Default::default() }, 0).unwrap();
        assert_eq!((b.kart.tur, b.kart.alan.as_str()), (Tur::Baglanti, "ornek.com"));
        let h = hazirla(Yeni { html: Some(("text/html".into(), b"<p>Selam</p>".to_vec())), ..Default::default() }, 0).unwrap();
        assert_eq!(h.kart.ozet, "Selam");
        let r = hazirla(Yeni { resim: Some(("image/png".into(), b"bozuk".to_vec())), ..Default::default() }, simdi()).unwrap();
        assert!(r.kart.bozuk);
        let id = d.ekle(r, &a).unwrap();
        assert_eq!(d.sunum(id, true).unwrap()[0].0, ["image/png"]);
        assert_eq!(d.icerik(id)["metin"], "");
        assert_eq!(d.icerik(12345), Value::Null);
    }
}
