# DevPulse — Kişiselleştirilmiş Masaüstü Teknoloji Haber & Fırsat Widget'ı

**DevPulse**, bilgisayar mühendisliği öğrencileri ve geliştiriciler için tasarlanmış; **Tauri 2 + React 19 + TypeScript (strict) + Tailwind CSS v4 + Rust + SQLite** tabanlı, hafif ve özelleştirilebilir bir **Windows 11 masaüstü widget'ıdır**.

Harici bir sunucu, Electron, bulut hesabı veya ücretli yapay zeka API'si gerektirmez; tamamen yerel olarak çalışır.

---

## Özellikler

- **29 Bilgisayar Mühendisliği Kategorisi:** Yapay Zeka, Makine Öğrenmesi, LLM, Bilgisayarlı Görü, Görüntü İşleme, Backend/Frontend/Full Stack, Yazılım Mühendisliği, Programlama Dilleri, Java & Spring Boot, Python, Veritabanları, Siber Güvenlik, Bulut Bilişim, DevOps, İşletim Sistemleri, Bilgisayar Ağları, Donanım, Gömülü Sistemler, Robotik, Mobil Geliştirme, Açık Kaynak, Bilimsel Araştırma, Yazılım Sürümleri, Teknoloji Sektörü, Hackathonlar, Yarışmalar ve Etkinlikler.
- **Deterministik Kişiselleştirme:** İlk açılış kurulum sihirbazı, kategori öncelikleri (`Yüksek`/`Orta`/`Düşük`), takip edilen teknolojiler, özel anahtar kelimeler, kaynak takip/hariç tutma, kategori gizleme ve TR/EN dil tercihi.
- **18 Canlı Doğrulanmış Haber Kaynağı + Özel RSS:** Hacker News, GitHub Blog, Google Developers, Microsoft Developer, Spring Blog, Hugging Face, InfoQ, arXiv CS, The Hacker News, DEV Community, Rust Blog, Kubernetes Blog, Webrazzi, Technopat, ShiftDelete.Net, Webtekno, DonanımHaber, Evrim Ağacı ve özel RSS/Atom ekleme.
- **Türkiye Geneli & Uluslararası Hackathon Takibi:** EventRadar Türkiye (Coderspace, TechCareer.net, Komünite, Tech Istanbul vb.), GDG & GDG on Campus Türkiye (81 il, `country_code=TR`), Türkiye Hackathon Duyuruları RSS, Devpost, GDG Global ve DEV Challenges; Türkiye/Uluslararası, Online/Yüz Yüze, Öğrenci Dostu, İlgi Alanlarım ve Yaklaşan Son Başvuru filtreleri.
- **Masaüstü Widget Davranışı:** Çerçevesiz, sürüklenebilir, yeniden boyutlandırılabilir, çoklu monitör uyumlu, son konum/boyutu hatırlayan pencere; Kompakt/Geniş mod, Normal / Her Zaman Üstte / Yalnızca Masaüstünde modları, Sistem Tepsisi (System Tray), isteğe bağlı Windows başlangıcı ve tek örnek (single-instance) kilidi.
- **Güvenlik ve Düşük Kaynak Tüketimi:** HTML/XSS temizleme (`ammonia`), SSRF koruması, `http`/`https` protokol kısıtlaması, 5 MiB yanıt boyutu sınırı, koşullu HTTP (`ETag`/`Last-Modified`), uyarlanabilir aktif/boşta/uyku zamanlayıcısı ve boşta **%0 CPU** tüketimi.

---

## Kurulum

### Seçenek 1: Hazır Kurulum Dosyası (Son Kullanıcı — Önerilen)

1. GitHub **Releases** sayfasından en son **`DevPulse_1.0.0_x64-setup.exe`** dosyasını indirin.
2. Kurulum dosyasını çalıştırıp ileri adımlarını tamamlayın (Node.js, Rust veya IDE gerektirmez; Windows 11'de yerleşik Edge WebView2 Runtime'ı kullanır).
3. Başlat menüsünden **DevPulse**'u açın ve ilk açılış ekranında ilgi alanlarınızı seçin.

*(Taşınabilir/portable sürümü kullanıyorsanız `devpulse.exe` ve `WebView2Loader.dll` dosyalarının aynı klasörde bulunması gerekir.)*

---

### Seçenek 2: Kaynaktan Derleme ve Geliştirme

#### Gereksinimler
- **Windows 11** (x64)
- **Node.js 20+** ve **npm**
- **Rust** (`rustup` — `x86_64-pc-windows-msvc` + Visual Studio C++ Build Tools **veya** `x86_64-pc-windows-gnu` + MinGW-w64)
- **Microsoft Edge WebView2 Runtime** (Windows 11'de varsayılan olarak kuruludur)

#### Adımlar

```powershell
# 1. Depoyu klonlayın
git clone https://github.com/<kullanici-adin>/<repo-adin>.git
cd <repo-adin>

# 2. Frontend bağımlılıklarını yükleyin
npm install

# 3. Geliştirme modunda çalıştırın
npm run tauri dev
```

#### Test ve Üretim (Release) Derlemesi

```powershell
# TypeScript tip kontrolü ve frontend derlemesi
npm run build

# Frontend birim testleri (Vitest)
npm test

# Rust birim testleri
cargo test --manifest-path src-tauri/Cargo.toml

# Windows Release (.exe + NSIS kurulum paketi) derlemesi
npm run tauri build
```

> **GNU / MinGW Notu:** `x86_64-pc-windows-gnu` hedefiyle derlerken `npm run tauri build -- --target x86_64-pc-windows-gnu` komutunu kullanın ve proje yolunda Türkçe/Unicode karakter varsa `CARGO_TARGET_DIR` değişkenini ASCII bir yola (ör. `C:\temp\devpulse-target`) ayarlayın.

---

## Proje Yapısı

```text
├── src/                  # React 19 + TypeScript (strict) + Tailwind CSS v4 arayüz
│   ├── components/       # TitleBar, NavBar, OnboardingModal, NewsFeed, EventsView, SavedView, SettingsView
│   ├── lib/              # Tauri IPC sarmalayıcı ve TR/EN i18n sözlüğü
│   ├── types/            # Katı tip tanımları ve 29 kategori meta verileri
│   └── __tests__/        # Vitest birim testleri
├── src-tauri/            # Tauri 2 + Rust arka plan motoru
│   ├── src/              # db, sources, fetcher, events, ranking, dedup, sanitizer, notifier, scheduler, window_manager, win_state
│   └── capabilities/     # En az yetki prensipli Tauri 2 izinleri
└── docs/                 # Kaynak yönetimi, performans ölçüm raporu ve bilinen sınırlamalar
```

## Klavye Kısayolları

| Kısayol | İşlev |
|---|---|
| `Ctrl + R` | Haberleri ve hackathonları şimdi yenile |
| `/` | Arama kutusuna odaklan |
| `Escape` | Aramayı temizle |
| `1` – `5` | Sekmeler arası geçiş (Sana Özel, Tüm Haberler, Hackathonlar, Kaydedilenler, Ayarlar) |

## Ek Dokümantasyon

- [Haber ve Etkinlik Kaynakları Yönetimi](docs/SOURCES.md)
- [Performans Ölçüm Raporu](docs/PERFORMANCE_REPORT.md)
- [Bilinen Sınırlamalar](docs/KNOWN_LIMITATIONS.md)
