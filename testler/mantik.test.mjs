import { test } from "node:test"
import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
import vm from "node:vm"

const M = {}
const kaynak = readFileSync(new URL("../arayuz/mantik.js", import.meta.url), "utf8").replace(".pragma library", "")
const adlar = [...kaynak.matchAll(/^(?:function|const) (\w+)/gm)].map(m => m[1])
vm.runInNewContext(kaynak + `\nObject.assign(M, { ${adlar.join(", ")} })`, { M, Set, Math, String })
const O = { adim: 180, itme: 26, kalkis: 56, inis: 1, enCokInis: 34, aci: 1.3, gizli: 320 }

test("deste uçlarda boş kalmaz, azsa ortalanır", () => {
    assert.equal(M.merkez(0, 100, 11), 5)
    assert.equal(M.merkez(500, 100, 11), 94)
    assert.equal(M.merkez(50, 100, 11), 50)
    assert.equal(M.merkez(0, 3, 11), 1)
    assert.equal(M.sigan(1920, 204, 180), 10)
    assert.ok(M.sigan(300, 204, 180) >= 3)
})
test("okla gezerken seçili kart hep görünür", () => {
    for (const n of [1, 2, 9, 10, 11, 12, 40]) {
        const g = 10, y = (g - 1) / 2
        let m = M.merkez(0, n, g)
        for (const s of [...Array(n).keys(), ...[...Array(n).keys()].reverse()]) {
            m = M.secileneKay(m, s, n, g)
            assert.ok(Math.abs(s - m) <= Math.max(y, (n - 1) / 2) + 1e-9, `${n} ${s} ${m}`)
        }
    }
})
test("her görünen kartın tek bir yuvası var", () => {
    for (const m of [0, 3.4, 4.5, 77.9]) {
        const l = [...Array(14).keys()].map(k => M.yuvaninKarti(k, 14, m))
        assert.equal(new Set(l).size, 14)
        assert.ok(Math.min(...l) <= m - 6 && Math.max(...l) >= m + 5)
    }
    // Kayınca yuvadaki kart değişmez, yalnız uçtan bir tanesi yenilenir
    const a = [...Array(14).keys()].map(k => M.yuvaninKarti(k, 14, 20)), b = [...Array(14).keys()].map(k => M.yuvaninKarti(k, 14, 21))
    assert.equal(a.filter((x, i) => x !== b[i]).length, 1)
})
test("seçilen kart kalkar, düzelir, komşusunu iter", () => {
    const s = M.yer(3, 0, 1, O), k = M.yer(4, 1, 1, O)
    assert.equal(s.y, -56); assert.equal(s.aci, 0); assert.equal(s.kalk, 1)
    assert.equal(k.x - s.x, 180 + 26); assert.equal(k.kalk, 0)
    assert.equal(M.yer(0, 2, 0, O).y, 320)
})
test("açılış 0'dan başlar 1'de biter", () => {
    for (const u of [0, 3, -9]) { assert.equal(M.acilis(0, u, 0.05), 0); assert.ok(Math.abs(M.acilis(1, u, 0.05) - 1) < 1e-9) }
    assert.ok(M.acilis(0.3, 0, 0.05) > M.acilis(0.3, 4, 0.05))
})
test("fare altındaki kart", () => {
    assert.equal(M.altindaki(960, 960, 180, 5, 20), 5)
    assert.equal(M.altindaki(960 + 100, 960, 180, 5, 20), 6)
    assert.equal(M.altindaki(0, 960, 180, 1, 3), -1)
    assert.equal(M.altindaki(960, 960, 180, 0, 0), -1)
})
test("süre, boyut ve sayı yazıları", () => {
    const s = (d) => M.sure(0, d * 1000)
    assert.deepEqual([5, 90, 7300, 90000, 86400 * 3, 86400 * 65, 86400 * 800].map(s), ["az önce", "1 dk önce", "2 sa önce", "dün", "3 gün önce", "2 ay önce", "2 yıl önce"])
    assert.equal(M.sure(5000, 0), "az önce")
    assert.deepEqual([900, 1536, 2 << 20, 150 << 20].map(M.boyut), ["900 B", "1,5 KB", "2,0 MB", "150 MB"])
    assert.equal(M.sayi(1234567), "1.234.567")
})
test("renk yazıları", () => {
    const r = [255, 92, 70, 255]
    assert.equal(M.onalti(r), "#FF5C46"); assert.equal(M.rgbYaz(r), "rgb(255, 92, 70)"); assert.equal(M.hslYaz(r), "hsl(7, %100, %64)")
    assert.equal(M.onalti([1, 2, 3, 128]), "#01020380"); assert.equal(M.rgbYaz([1, 2, 3, 128]), "rgba(1, 2, 3, 0.5)")
    assert.equal(M.hslYaz([0, 0, 0, 255]), "hsl(0, %0, %0)")
    assert.ok(M.acikMi([255, 255, 255, 255]) && !M.acikMi([20, 20, 60, 255]))
})
test("kart bilgisi ve süzgeçler", () => {
    const k = { tur: "yazi", zaman: 0, harf: 1200, satir: 1, bicimli: true }
    assert.equal(M.bilgi(k, 0), "az önce · 1.200 harf · biçimli")
    assert.equal(M.bilgi({ tur: "resim", zaman: 0, g: 10, y: 20 }, 0), "az önce · 10 × 20")
    assert.equal(M.turAdi({ tur: "dosya", dosyaSayisi: 3 }), "3 dosya")
    assert.deepEqual([...M.suzgecler([{ tur: "kod", igne: true }], "renk")].map(s => s.id), ["", "igneli", "kod", "renk"])
    assert.equal(M.suzgecler([], "").length, 1)
})
test("yazı boyu ve resim kartının eni", () => {
    assert.ok(M.yaziBoyu("Selam") > M.yaziBoyu("a ".repeat(40)) && M.yaziBoyu("x".repeat(40)) === 14)
    assert.equal(M.dogalGenislik({ g: 1600, y: 900, kucuk: "x" }, 204, 262, 420), 420)
    assert.equal(M.dogalGenislik({ g: 500, y: 900, kucuk: "x" }, 204, 262, 420), 204)
    assert.equal(M.dogalGenislik(null, 204, 262, 420), 204)
})
