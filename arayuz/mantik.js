.pragma library
// Arayüzün saf hesapları: destenin dizilişi, süre ve boyut yazıları.

function sinirla(n, a, b) { return Math.max(a, Math.min(b, n)) }
function ara(a, b, t) { return a + (b - a) * t }

// Ekrana kaç kart sığar?
function sigan(genislik, kartG, adim) {
    return Math.max(3, Math.floor((genislik - 72 - kartG) / adim) + 1)
}
// Destenin ortasındaki kartın (kesirli) sırası; uçlarda boşluk kalmaz.
function merkez(istenen, adet, gorunen) {
    if (adet <= gorunen) return (adet - 1) / 2
    const y = (gorunen - 1) / 2
    return sinirla(istenen, y, adet - 1 - y)
}
// Seçilen kart görünür alandan çıkıyorsa desteyi en az kaydırarak içeri al.
function secileneKay(m, sec, adet, gorunen) {
    const y = (gorunen - 1) / 2
    if (sec < m - y + 0.5 && sec > 0) m = sec + y - 1
    else if (sec <= m - y) m = sec + y
    else if (sec > m + y - 0.5 && sec < adet - 1) m = sec - y + 1
    else if (sec >= m + y) m = sec - y
    return merkez(m, adet, gorunen)
}
// k numaralı çizim yuvasının göstereceği kart; yuvalar kaydıkça baştan kullanılır.
function yuvaninKarti(k, yuva, m) {
    const bas = Math.round(m) - Math.floor(yuva / 2)
    return bas + (((k - bas) % yuva) + yuva) % yuva
}
// Kartın destedeki yeri. u: ortaya uzaklık, sec: seçilene uzaklık, e: açılış (0..1)
function yer(u, sec, e, o) {
    const kalk = Math.max(0, 1 - Math.abs(sec))
    const it = sinirla(sec, -1, 1) * o.itme
    const yay = 0.42 + 0.58 * e
    return {
        x: (u * o.adim + it) * yay,
        y: Math.min(o.enCokInis, u * u * o.inis) * (1 - kalk) * e - kalk * o.kalkis + (1 - e) * o.gizli,
        aci: sinirla(u * o.aci, -9, 9) * (1 - kalk) * e,
        kalk: kalk
    }
}
// Açılışta ortadan kenara doğru yayılma; t 0..1
function acilis(t, u, gecikme) {
    const g = Math.min(0.32, Math.abs(u) * gecikme)
    const p = sinirla((t - g) / (1 - 0.32), 0, 1)
    return 1 - Math.pow(1 - p, 3)
}
// Fare hangi kartın üstünde? (yalnız yataya bakar, kart kalkınca kaçmasın)
function altindaki(x, orta, adim, m, adet) {
    if (!adet) return -1
    const i = Math.round(m + (x - orta) / adim)
    return i < 0 || i >= adet ? -1 : i
}

function sure(ms, simdi) {
    const s = Math.max(0, (simdi - ms) / 1000)
    if (s < 60) return "az önce"
    if (s < 3600) return Math.floor(s / 60) + " dk önce"
    if (s < 86400) return Math.floor(s / 3600) + " sa önce"
    const g = Math.floor(s / 86400)
    return g === 1 ? "dün" : g < 30 ? g + " gün önce" : g < 365 ? Math.floor(g / 30) + " ay önce" : Math.floor(g / 365) + " yıl önce"
}
function boyut(b) {
    if (b < 1024) return b + " B"
    const u = ["KB", "MB", "GB", "TB"]
    let i = -1
    do { b /= 1024; i++ } while (b >= 1000 && i < 3)
    return (b < 10 ? b.toFixed(1).replace(".", ",") : Math.round(b)) + " " + u[i]
}
function sayi(n) { return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ".") }

const TURLER = { yazi: "Yazı", baglanti: "Bağlantı", resim: "Resim", kod: "Kod", renk: "Renk", dosya: "Dosya" }
function turAdi(k) { return k.tur === "dosya" && k.dosyaSayisi > 1 ? sayi(k.dosyaSayisi) + " dosya" : TURLER[k.tur] ?? "Yazı" }

// Kartın altındaki kısa bilgi
function bilgi(k, simdi) {
    const l = [sure(k.zaman, simdi)]
    if (k.tur === "resim" || (k.tur === "dosya" && k.g)) { if (k.g) l.push(k.g + " × " + k.y) }
    else if (k.tur === "yazi" || k.tur === "kod") l.push(k.satir > 2 ? sayi(k.satir) + " satır" : sayi(k.harf) + " harf")
    if (k.bicimli) l.push("biçimli")
    return l.join(" · ")
}

function onalti(r) {
    const h = r.slice(0, r[3] < 255 ? 4 : 3).map(n => n.toString(16).padStart(2, "0")).join("")
    return "#" + h.toUpperCase()
}
function rgbYaz(r) {
    return r[3] < 255 ? `rgba(${r[0]}, ${r[1]}, ${r[2]}, ${+(r[3] / 255).toFixed(2)})` : `rgb(${r[0]}, ${r[1]}, ${r[2]})`
}
function hslYaz(r) {
    const [a, b, c] = r.map(n => n / 255), u = Math.max(a, b, c), d = Math.min(a, b, c), f = u - d, l = (u + d) / 2
    let h = 0
    if (f) h = u === a ? ((b - c) / f + 6) % 6 : u === b ? (c - a) / f + 2 : (a - b) / f + 4
    const s = f ? f / (1 - Math.abs(2 * l - 1)) : 0
    return `hsl(${Math.round(h * 60)}, %${Math.round(s * 100)}, %${Math.round(l * 100)})`
}
// Rengin üstüne koyu mu açık mı yazılmalı?
function acikMi(r) {
    const f = r.slice(0, 3).map(n => { n /= 255; return n <= 0.04045 ? n / 12.92 : Math.pow((n + 0.055) / 1.055, 2.4) })
    return 0.2126 * f[0] + 0.7152 * f[1] + 0.0722 * f[2] > 0.28
}

// Yazının boyu içeriğin uzunluğuna göre
function yaziBoyu(s) {
    const enUzun = Math.max(0, ...s.split(/\s+/).map(x => x.length))
    if (s.length <= 44 && enUzun <= 14) return 21
    if (s.length <= 110 && enUzun <= 20) return 17
    return 14
}
// Seçilen resim kartı kendi oranına açılır.
function dogalGenislik(k, g, y, enCok) {
    return k && k.g && k.y && k.kucuk ? sinirla(y * k.g / k.y, g, enCok) : g
}

const SUZGECLER = [["", "Tümü"], ["igneli", "İğneli"], ["yazi", "Yazı"], ["baglanti", "Bağlantı"], ["resim", "Resim"], ["kod", "Kod"], ["renk", "Renk"], ["dosya", "Dosya"]]
// Yalnız içinde kart olan süzgeçler; seçili olan boşalsa da kalır.
function suzgecler(kartlar, secili) {
    const var_ = new Set(kartlar.map(k => k.tur))
    if (kartlar.some(k => k.igne)) var_.add("igneli")
    return SUZGECLER.filter(s => s[0] === "" || s[0] === secili || var_.has(s[0])).map(s => ({ id: s[0], ad: s[1] }))
}
