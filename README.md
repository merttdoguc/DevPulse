# DevPulse — Kişiselleştirilmiş Masaüstü Teknoloji Haber & Fırsat Widget'ı

DevPulse, bilgisayar mühendisliği öğrencileri ve geliştiriciler için tasarlanmış, **Tauri 2 + React + TypeScript + Tailwind CSS v4 + Rust + SQLite** tabanlı, düşük kaynak tüketimli bir Windows 11 masaüstü widget'ıdır.

## Özellikler

- **29 Bilgisayar Mühendisliği Kategorisi:** Yapay Zeka, Makine Öğrenmesi, LLM, Bilgisayarlı Görü, Backend/Frontend/Full Stack, Java & Spring Boot, Python, Siber Güvenlik, Bulut, DevOps, İşletim Sistemleri, Gömülü Sistemler, Robotik, Açık Kaynak, Bilimsel Araştırma, Hackathonlar ve daha fazlası.
- **Deterministik Kişiselleştirme (AI/LLM API gerektirmez):** İlk açılış sihirbazı, kategori öncelik seviyeleri (Yüksek/Orta/Düşük), takip edilen teknolojiler, özel anahtar kelimeler, kaynak takip/hariç tutma, kategori gizleme ve Türkçe/İngilizce dil seçimi.
- **Canlı Doğrulanmış Haber Kaynakları:** Hacker News, GitHub Blog, Google Developers, Microsoft Developer, Spring Blog, Hugging Face, InfoQ, arXiv CS, The Hacker News, DEV Community, Rust Blog, Kubernetes Blog, Webrazzi, Technopat, ShiftDelete.Net, Webtekno, DonanımHaber, Evrim Ağacı + özel RSS/Atom ekleme.
- **Hackathon & Etkinlik Takibi:** Devpost, GDG Türkiye/Global (Bevy API) ve DEV Challenges otomatik senkronizasyonu; Türkiye/Uluslararası, Online/Yüz Yüze, Öğrenci Dostu, İlgi Alanlarım ve Yaklaşan Son Başvuru filtreleri.
- **Masaüstü Widget Davranışı:** Çerçevesiz, sürüklenebilir, yeniden boyutlandırılabilir, çoklu monitör uyumlu, son konum/boyutu hatırlayan pencere; Kompakt ve Geniş mod, Her Zaman Üstte / Normal / Yalnızca Masaüstünde modları, Sistem Tepsisi (System Tray), isteğe bağlı Windows başlangıcı ve temiz çıkış.
- **Akıllı Zamanlama & Bildirimler:** Aktifken 15 dk (5/15/30/60 dk ayarlanabilir), boştayken 30 dk, uyku dönüşü otomatik yakalama, koşullu HTTP (`ETag` / `Last-Modified`), üstel geri çekilme, widget odaktayken ve DND/tam ekranda bildirim bastırma.

## Kurulum (Son Kullanıcı)

`release/DevPulse_1.0.0_x64-setup.exe` (NSIS kurulum dosyası) ile doğrudan Windows 11'e kurabilir veya `release/portable/devpulse.exe` dosyasını (`WebView2Loader.dll` ile aynı klasörde) kurulumsuz çalıştırabilirsiniz. Kurulum sırasında harici Node.js, IDE veya Python gerekmez.

## Geliştirme ve Derleme

### Gereksinimler
- Node.js 20+
- Rust (`x86_64-pc-windows-msvc` veya `x86_64-pc-windows-gnu` + MinGW-w64)
- Microsoft Edge WebView2 Runtime (Windows 11'de yerleşik gelir)

### Komutlar

```powershell
# Bağımlılıkları yükle
npm install

# TypeScript tip kontrolü ve frontend derlemesi
npm run build

# Frontend birim testleri
npm test

# Rust birim testleri
cargo test --manifest-path src-tauri/Cargo.toml

# Geliştirme modunda çalıştır
npm run tauri dev

# Üretim (Release) derlemesi ve Windows kurulum paketi
npm run tauri build
```

## Klavye Kısayolları
- `Ctrl + R`: Şimdi yenile
- `/`: Arama kutusuna odaklan
- `1` – `5`: Sekmeler arası geçiş (Sana Özel, Tüm Haberler, Hackathonlar, Kaydedilenler, Ayarlar)

## Ek Dokümantasyon
- [Kaynak Yönetimi ve Doğrulanmış Uç Noktalar](docs/SOURCES.md)
- [Performans Ölçüm Raporu](docs/PERFORMANCE_REPORT.md)
- [Bilinen Sınırlamalar](docs/KNOWN_LIMITATIONS.md)
