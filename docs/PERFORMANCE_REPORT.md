# DevPulse — Performans Ölçüm Raporu

Bu rapordaki tüm sayısal değerler **tahmini değil**, doğrudan derlenmiş üretim (Release) ikili dosyası (`release/portable/devpulse.exe`, Tauri 2 + Edge WebView2 `158.0.4370.45`) Windows 11 üzerinde çalıştırılarak PowerShell (`Get-CimInstance Win32_Process` + `Get-Process` süreç ağacı toplamı) ile **gerçek zamanlı ölçülmüştür**.

## 1. Gerçek Ölçüm Sonuçları (`devpulse.exe` + 6 × `msedgewebview2.exe`)

### Optimizasyon Sonrası (Güncel Sürüm)

| Aşama | Süreç Sayısı | Working Set (MB) | Private Memory (MB) | Kümülatif CPU (sn) | Ortalama CPU (%) |
|---|---:|---:|---:|---:|---:|
| **Başlatma (T+3 sn)** | 7 (`devpulse`×1, `msedgewebview2`×6) | 375.75 MB | 194.00 MB | 2.219 sn | — |
| **Aktif / İlk Senkronizasyon (T+10 sn)** | 7 (`devpulse`×1, `msedgewebview2`×6) | 390.36 MB | 172.85 MB | 5.234 sn | — |
| **Boşta / Idle (T+45 sn)** | 7 (`devpulse`×1, `msedgewebview2`×6) | 395.17 MB | **163.73 MB** | 8.609 sn | — |
| **Boşta + 5 sn (T+50 sn)** | 7 (`devpulse`×1, `msedgewebview2`×6) | 395.18 MB | **163.73 MB** | 8.609 sn | **0.00%** |

### Optimizasyon Karşılaştırması (Önce vs Sonra)
- **Başlatma Private RAM:** `212.09 MB` → **`194.00 MB`** (-18.1 MB)
- **Aktif Senkronizasyon Private RAM:** `221.49 MB` → **`172.85 MB`** (-48.6 MB)
- **Boşta (Idle) Private RAM:** `182.87 MB` → **`163.73 MB`** (-19.1 MB)
- **Boşta CPU Kullanımı:** **`0.00%`** (T+45 sn ile T+50 sn arasında CPU süresi `8.609 sn` sabit)
- **SQLite Veritabanı Boyutu:** `C:\Users\ASUS\AppData\Local\DevPulse\devpulse.db` (**360 KB**)
- **Temiz Çıkış:** Kapatma sonrası kalan `devpulse` süreci: **0**

> **Not:** WebView2'nin çoklu süreç (Browser, GPU, Network, Renderer, Utility) mimarisi nedeniyle Windows 11'de tüm alt süreçler dahil toplam Private Memory **163.73 MB** olarak ölçülmüştür (`additionalBrowserArgs` ile `--renderer-process-limit=1` ve `--js-flags=--max-old-space-size=64` uygulanarak 183 MB'den 163.7 MB'ye düşürülmüştür).

---

## 2. Güvenlik ve Kabul Testleri Durumu

### Otomatik Testler & Güvenlik Denetimi
- **Rust Birim Testleri (`cargo test`):** **13 / 13 başarılı** (`0.01s`):
  - 29 kategori taksonomisi ve sınıflandırma (`categories::tests`)
  - Deterministik sıralama (`ranking::tests`)
  - URL kanonizasyonu & başlık benzerliği çift haber tespiti (`dedup::tests`, `db::tests`)
  - HTML/XSS temizleme, protokol kısıtlaması (`http`/`https`) ve **SSRF (localhost/özel IP) engelleme** (`sanitizer::tests`)
  - Yer imlerini koruyan önbellek temizliği (`db::tests`)
  - Devpost tarih ayrıştırma ve etkinlik durumu (`events::tests`)
  - İlk açılışta bildirim bastırma (`notifier::tests`)
- **Frontend Testleri (`vitest v5.1.2`):** **3 / 3 başarılı**, TypeScript `tsc --noEmit`: **0 hata**.
- **Bağımlılık Güvenliği (`npm audit`):** **0 güvenlik açığı**.
- **XSS / Enjeksiyon Taraması:** `src/` altında `dangerouslySetInnerHTML`, `innerHTML`, `eval(` kullanımı **0**.

### Manuel Fiziksel Doğrulama Gerektiren Senaryolar
- Fiziksel ikinci monitörün çıkarılıp takılması (`available_monitors()` doğrulaması mevcut).
- Bilgisayarın gerçek uyku (Sleep) moduna alınıp uyandırılması (`SystemTime` vs `Instant` fark kontrolü mevcut).
- Windows başlangıcında otomatik açılış (`tauri-plugin-autostart` entegre).
