//! Stash'in arka plan süreci.
//!
//! 1. Panoyu Wayland üzerinden dinler, kopyalananı kart olarak saklar (`pano`, `depo`).
//! 2. Kısayola basılınca arayüzü (`qml6 main.qml`) gösterir; onunla D-Bus üzerinden konuşur.
//! 3. Seçilen kartı panoya koyar, odak dönünce Ctrl+V gönderir.
//!
//! Ağ bağlantısı kurmaz.

mod ayar;
mod depo;
mod kisayol;
mod pano;
mod resim;
mod tur;
mod uygulama;

use ayar::Ayar;
use depo::Depo;
use pano::{Emir, Kol, Olay};
use serde_json::{Value, json};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitCode, Stdio};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, block_on, connection};

pub const AD: &str = "io.github.oktayyavuz.stash";
const YOL: &str = "/io/github/oktayyavuz/stash";

const YARDIM: &str = "Stash: kopyaladıkların kart destesinde

  stash              arka planda başlat
  stash ac           desteyi aç (gerekirse başlatır)
  stash ayarlar      ayarları aç
  stash duraklat     kaydı duraklat
  stash surdur       kaydı sürdür
  stash temizle      geçmişi sil (iğneli kartlar kalır)
  stash kapat        kapat
  stash --surum";

struct Merkez {
    depo: Mutex<Depo>,
    ayar: Mutex<Ayar>,
    ayar_yolu: PathBuf,
    kol: OnceLock<Kol>,
    hat: OnceLock<Connection>,
    /// Arayüze gidecek haberler; ayrı iş parçacığı gönderir.
    haber: Sender<Value>,
    etkin: Mutex<Option<String>>,
    arayuz: Mutex<Option<Child>>,
    ayar_penceresi: Mutex<Option<Child>>,
    /// Arayüz daha açılırken kısayola basıldıysa hazır olunca açılsın.
    acilacak: Mutex<bool>,
}

type M = Arc<Merkez>;

impl Merkez {
    fn kol(&self, e: Emir) {
        if let Some(k) = self.kol.get() {
            k.gonder(e);
        }
    }
    fn haber(&self, v: Value) {
        let _ = self.haber.send(v);
    }
    fn degisti(&self) {
        self.haber(json!({ "o": "degisti" }));
    }
    fn arayuz_calisiyor(&self) -> bool {
        let mut c = self.arayuz.lock().unwrap();
        c.as_mut().is_some_and(|c| c.try_wait().is_ok_and(|d| d.is_none()))
    }
    fn ac(&self) {
        if !self.arayuz_calisiyor() {
            *self.acilacak.lock().unwrap() = true;
            self.arayuz_baslat();
        } else if !*self.acilacak.lock().unwrap() {
            self.haber(json!({ "o": "ac", "hedef": self.hedef() }));
        }
    }
    /// Yapıştırmanın gideceği pencere.
    fn hedef(&self) -> Value {
        let e = self.etkin.lock().unwrap().clone();
        e.filter(|k| !k.is_empty()).map_or(Value::Null, |k| json!(uygulama::bul(&k)))
    }
    fn arayuz_baslat(&self) {
        *self.arayuz.lock().unwrap() = qml("main.qml");
    }
    fn ayarlari_ac(&self) {
        let mut c = self.ayar_penceresi.lock().unwrap();
        if c.as_mut().is_some_and(|c| c.try_wait().is_ok_and(|d| d.is_none())) {
            self.haber(json!({ "o": "ayar-one" }));
        } else {
            *c = qml("Ayarlar.qml");
        }
    }
    fn ayar_degistir(&self, ad: &str, deger: Value) -> Result<(), String> {
        let mut a = self.ayar.lock().unwrap();
        a.degistir(ad, deger)?;
        a.yaz(&self.ayar_yolu).map_err(|e| format!("ayar yazılamadı: {e}"))?;
        let a = a.clone();
        let mut d = self.depo.lock().unwrap();
        if ad == "bellekte" {
            d.yerlestir(&a);
        }
        if d.buda(&a, depo::simdi()) {
            d.kaydet();
        }
        drop(d);
        self.haber(json!({ "o": "ayar" }));
        self.degisti();
        Ok(())
    }
    /// Arayüzden ve komut satırından gelen istekler.
    fn istek(&self, i: &Value) -> Result<Value, String> {
        let id = i["id"].as_u64().unwrap_or(0);
        let mantik = |a: &str| i[a].as_bool().unwrap_or(false);
        let metin = |a: &str| i[a].as_str().unwrap_or("");
        let depo = || self.depo.lock().unwrap();
        match metin("k") {
            "hazir" => return Ok(json!({ "ac": std::mem::take(&mut *self.acilacak.lock().unwrap()), "hedef": self.hedef() })),
            "ac" => self.ac(),
            "ayarlar" => self.ayarlari_ac(),
            "kapandi" => depo().copu_bosalt(),
            "liste" => {
                let a = self.ayar.lock().unwrap().clone();
                let mut d = depo();
                if d.buda(&a, depo::simdi()) {
                    d.kaydet();
                }
                return Ok(json!({ "kartlar": d.liste(), "ayar": a }));
            }
            "ara" => {
                let d = depo();
                let l = d.ara(metin("s"), metin("tur"));
                // Parça yalnız ilk ekranlarda gerekir; gerisi için dosya okuma.
                let parcalar: Vec<Option<String>> = l.iter().take(60).map(|id| d.eslesen_parca(*id, metin("s"))).collect();
                return Ok(json!({ "kartlar": l, "parcalar": parcalar }));
            }
            "icerik" => return Ok(depo().icerik(id)),
            "yapistir" | "pano" => {
                let yapistir = metin("k") == "yapistir" && self.ayar.lock().unwrap().yapistir;
                let mut d = depo();
                let parcalar = d.sunum(id, mantik("duz")).ok_or("kartın verisi okunamadı")?;
                d.one_al(id, depo::simdi());
                drop(d);
                self.kol(Emir::Koy { kart: id, parcalar, yapistir });
                if !yapistir {
                    self.haber(json!({ "o": "bilgi", "tur": metin("k") }));
                }
                self.degisti();
            }
            "sil" => {
                if depo().sil(id) {
                    self.kol(Emir::Bosalt(id));
                    self.degisti();
                }
            }
            "geri" => {
                let k = depo().geri_al();
                self.degisti();
                return Ok(json!(k));
            }
            "igne" => {
                let a = self.ayar.lock().unwrap().clone();
                depo().ignele(id, mantik("deger"), &a);
                self.degisti();
            }
            "ad" => {
                depo().ad_ver(id, metin("ad"));
                self.degisti();
            }
            "tasi" => {
                depo().tasi(id, i["sira"].as_u64().unwrap_or(0) as usize);
                self.degisti();
            }
            "temizle" => {
                depo().temizle(mantik("igneliler"));
                self.kol(Emir::Bosalt(0));
                self.degisti();
            }
            "ayar" => {
                let a = self.ayar.lock().unwrap().clone();
                let d = depo();
                let mut uygulamalar: Vec<uygulama::Uygulama> = vec![];
                for u in d.kartlar.iter().filter_map(|k| k.uyg.clone()).chain(a.yoksay.iter().map(|k| uygulama::bul(k))) {
                    if !u.kimlik.is_empty() && !u.kimlik.starts_with(AD) && !uygulamalar.iter().any(|x| x.kimlik == u.kimlik) {
                        uygulamalar.push(u);
                    }
                }
                let igneli = d.kartlar.iter().filter(|k| k.igne.is_some()).count();
                return Ok(json!({ "ayar": a, "uygulamalar": uygulamalar, "kart": d.kartlar.len(), "igneli": igneli }));
            }
            "ayarla" => self.ayar_degistir(metin("ad"), i["deger"].clone())?,
            "kapat" => {
                std::thread::spawn(|| {
                    std::thread::sleep(Duration::from_millis(60));
                    kapan(0)
                });
            }
            x => return Err(format!("bilinmeyen istek: {x}")),
        }
        Ok(Value::Null)
    }
    fn olay(&self, o: Olay) {
        match o {
            Olay::Kopya(y, sira) => {
                let a = self.ayar.lock().unwrap().clone();
                if a.duraklat || (y.resim.is_some() && !a.resimler) {
                    return;
                }
                let Some(h) = depo::hazirla(y, depo::simdi()) else { return };
                let id = self.depo.lock().unwrap().ekle(h, &a);
                if let Some(id) = id {
                    self.kol(Emir::Yedek { kart: id, sira });
                    self.degisti();
                }
                // Büyük resimlerden boşalan belleği sisteme geri ver.
                unsafe { libc::malloc_trim(0) };
            }
            Olay::Yapisti(oldu) => {
                if !oldu {
                    self.haber(json!({ "o": "bilgi", "tur": "gitmedi" }));
                }
            }
            Olay::Pencere(p) => *self.etkin.lock().unwrap() = p,
        }
    }
}

struct Hizmet(M);

#[zbus::interface(name = "io.github.oktayyavuz.stash")]
impl Hizmet {
    /// Tek kapı: JSON istek girer, JSON yanıt çıkar.
    async fn istek(&self, istek: &str, #[zbus(connection)] hat: &Connection) -> zbus::fdo::Result<String> {
        let i: Value = serde_json::from_str(istek).map_err(|e| zbus::fdo::Error::InvalidArgs(e.to_string()))?;
        let mut y = self.0.istek(&i).map_err(zbus::fdo::Error::Failed)?;
        if i["k"] == "ayar" {
            y["kisayol"] = json!(kisayol::suanki(hat).await);
        }
        Ok(y.to_string())
    }
    #[zbus(signal)]
    async fn olay(e: &SignalEmitter<'_>, olay: &str) -> zbus::Result<()>;
}

static MERKEZ: OnceLock<M> = OnceLock::new();

/// Her çıkış yolu buradan geçer.
pub fn kapan(kod: i32) -> ! {
    static BIR_KEZ: Mutex<()> = Mutex::new(());
    let _k = BIR_KEZ.lock();
    if let Some(m) = MERKEZ.get() {
        if let Some(h) = m.hat.get() {
            kisayol::birak(h);
        }
        for c in [&m.arayuz, &m.ayar_penceresi] {
            if let Ok(mut c) = c.lock()
                && let Some(c) = c.as_mut()
            {
                unsafe { libc::kill(c.id() as i32, libc::SIGTERM) };
                let _ = c.wait();
            }
        }
    }
    std::process::exit(kod)
}

/// Stash ölürse arayüz de kapansın; bizim için kapatılan sinyaller çocukta açık olsun.
fn birlikte_kapan(c: &mut Command) {
    let ana = std::process::id() as i32;
    unsafe {
        c.pre_exec(move || {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            if libc::getppid() != ana {
                libc::_exit(0);
            }
            let mut s = std::mem::zeroed();
            libc::sigemptyset(&mut s);
            libc::sigprocmask(libc::SIG_SETMASK, &s, std::ptr::null_mut());
            Ok(())
        });
    }
}

fn sinyalleri_bekle() {
    unsafe {
        let mut s = std::mem::zeroed();
        libc::sigemptyset(&mut s);
        for n in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
            libc::sigaddset(&mut s, n);
        }
        libc::pthread_sigmask(libc::SIG_BLOCK, &s, std::ptr::null_mut());
        std::thread::spawn(move || {
            let mut n = 0;
            libc::sigwait(&s, &mut n);
            kapan(0);
        });
    }
}

/// Arayüz dosyaları: önce STASH_ARAYUZ, sonra kurulu yer.
fn arayuz_klasoru() -> Option<PathBuf> {
    [std::env::var_os("STASH_ARAYUZ").map(PathBuf::from), Some(ayar::klasor("XDG_DATA_HOME", ".local/share").join("stash/arayuz"))].into_iter().flatten().find(|p| p.join("main.qml").is_file())
}

fn qml(dosya: &str) -> Option<Child> {
    let y = arayuz_klasoru()?.join(dosya);
    let mut c = Command::new("qml6");
    // Süreç adı pencerenin uygulama kimliğini belirler: görev çubuğunda doğru ad ve simge.
    c.arg0(AD).arg(y).env("QT_QPA_PLATFORM", "wayland").stdin(Stdio::null());
    // qml6 pencereye kendi simgesini takmasın; KWin .desktop dosyasındakini göstersin.
    c.env("QT_WAYLAND_DISABLED_INTERFACES", "xdg_toplevel_icon_manager_v1");
    birlikte_kapan(&mut c);
    c.spawn().map_err(|e| eprintln!("stash: qml6 çalıştırılamadı: {e}")).ok()
}

fn uzaktan(i: Value) -> Result<Value, String> {
    let hat = block_on(Connection::session()).map_err(|e| format!("D-Bus'a bağlanılamadı: {e}"))?;
    let y = block_on(hat.call_method(Some(AD), YOL, Some(AD), "Istek", &(i.to_string(),))).map_err(|e| {
        let e = e.to_string();
        if e.contains("ServiceUnknown") { "Stash açık değil. Önce `stash` ile başlat.".into() } else { e }
    })?;
    let s: String = y.body().deserialize().map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| e.to_string())
}

fn baslat(hemen_ac: bool) -> Result<(), String> {
    arayuz_klasoru().ok_or("Arayüz dosyaları bulunamadı. kur.sh ile yeniden kur.")?;
    let ayar_yolu = Ayar::yol();
    let a = Ayar::oku(&ayar_yolu);
    // Tek örnek: ad alınamıyorsa zaten açıktır. Depoya ondan önce dokunma.
    let onceki = uzaktan(json!({ "k": if hemen_ac { "ac" } else { "kapandi" } }));
    if onceki.is_ok() {
        if !hemen_ac {
            println!("Stash zaten açık.");
        }
        return Ok(());
    }
    sinyalleri_bekle();
    let gecici = ayar::klasor("XDG_RUNTIME_DIR", ".cache").join("stash");
    let mut depo = Depo::ac(ayar::klasor("XDG_STATE_HOME", ".local/state").join("stash"), gecici).map_err(|e| format!("geçmiş klasörü açılamadı: {e}"))?;
    depo.yerlestir(&a);
    let (haber, haberler) = channel::<Value>();
    let m: M = Arc::new(Merkez {
        depo: Mutex::new(depo),
        ayar: Mutex::new(a),
        ayar_yolu,
        kol: OnceLock::new(),
        hat: OnceLock::new(),
        haber,
        etkin: Mutex::new(None),
        arayuz: Mutex::new(None),
        ayar_penceresi: Mutex::new(None),
        acilacak: Mutex::new(hemen_ac),
    });
    let hat = block_on(connection::Builder::session().serve_at(YOL, Hizmet(m.clone())).name(AD).allow_name_replacements(false).replace_existing_names(false).build());
    let hat = match hat {
        Ok(h) => h,
        Err(zbus::Error::NameTaken) => return Ok(()),
        Err(e) => return Err(format!("D-Bus'a bağlanılamadı: {e}")),
    };
    let _ = m.hat.set(hat.clone());
    let _ = MERKEZ.set(m.clone());
    let sinyal = SignalEmitter::new(&hat, YOL).map_err(|e| e.to_string())?.into_owned();
    std::thread::spawn(move || {
        for v in haberler {
            let _ = block_on(Hizmet::olay(&sinyal, &v.to_string()));
        }
    });

    let (olay, olaylar) = channel();
    let (s, u, y) = (m.clone(), m.clone(), m.clone());
    let kol = pano::baslat(
        olay,
        Box::new(move |k| {
            let a = s.ayar.lock().unwrap();
            !a.duraklat && !k.is_some_and(|k| a.yoksayilir(k))
        }),
        Box::new(move |k| u.ayar.lock().unwrap().ucbirim(k)),
        Box::new(move |k| y.depo.lock().unwrap().sunum(k, false)),
    )?;
    let _ = m.kol.set(kol);
    m.arayuz_baslat();
    let k = m.clone();
    std::thread::spawn(move || {
        let ac = k.clone();
        if let Err(e) = kisayol::dinle(&hat, move || ac.ac()) {
            eprintln!("stash: kısayol kaydedilemedi: {e}");
        }
    });

    // Olayları işle; arada süresi dolan kartı sil.
    loop {
        let bekle = {
            let a = m.ayar.lock().unwrap().clone();
            m.depo.lock().unwrap().siradaki_sure(&a, depo::simdi())
        };
        let o = match bekle {
            Some(ms) => olaylar.recv_timeout(Duration::from_millis(ms.clamp(1000, 3_600_000))),
            None => olaylar.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match o {
            Ok(o) => m.olay(o),
            Err(RecvTimeoutError::Timeout) => {
                let a = m.ayar.lock().unwrap().clone();
                let mut d = m.depo.lock().unwrap();
                if d.buda(&a, depo::simdi()) {
                    d.kaydet();
                    drop(d);
                    m.degisti();
                }
            }
            Err(RecvTimeoutError::Disconnected) => kapan(1),
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tek = |k: &str| uzaktan(json!({ "k": k })).map(|_| ());
    let sonuc = match args.first().map(String::as_str) {
        None => baslat(false),
        Some("ac") => baslat(true),
        Some("ayarlar") => tek("ayarlar"),
        Some("duraklat") => uzaktan(json!({ "k": "ayarla", "ad": "duraklat", "deger": true })).map(|_| println!("Kayıt duraklatıldı.")),
        Some("surdur") => uzaktan(json!({ "k": "ayarla", "ad": "duraklat", "deger": false })).map(|_| println!("Kayıt sürüyor.")),
        Some("temizle") => tek("temizle").map(|_| println!("Geçmiş silindi, iğneli kartlar duruyor.")),
        Some("kapat") => tek("kapat"),
        Some("--surum" | "--version") => {
            println!("stash {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--yardim" | "--help" | "-h") => {
            println!("{YARDIM}");
            Ok(())
        }
        Some(x) => Err(format!("Bilinmeyen komut: {x}\n\n{YARDIM}")),
    };
    match sonuc {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("stash: {e}");
            ExitCode::FAILURE
        }
    }
}
