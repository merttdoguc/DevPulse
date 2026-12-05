# DevPulse — Haber ve Etkinlik Kaynakları Yönetimi

## 1. Yerleşik Doğrulanmış Haber Kaynakları

Tüm yerleşik kaynaklar canlı olarak HTTP 200 ve geçerli RSS/Atom/JSON formatında doğrulanmıştır.

### Uluslararası Kaynaklar (EN)
| Kaynak | Tür | Uç Nokta |
|---|---|---|
| Hacker News | Resmi Firebase JSON API | `https://hacker-news.firebaseio.com/v0/topstories.json` |
| GitHub Blog | RSS | `https://github.blog/feed/` |
| Google Developers Blog | RSS | `https://developers.googleblog.com/rss/` |
| Microsoft Developer Blog | RSS | `https://devblogs.microsoft.com/feed/` |
| Spring Blog | Atom | `https://spring.io/blog.atom` |
| Hugging Face Blog | RSS | `https://huggingface.co/blog/feed.xml` |
| InfoQ | RSS | `https://feed.infoq.com/` |
| arXiv CS (AI/ML/CV/SE) | Resmi Atom API | `https://export.arxiv.org/api/query?search_query=cat:cs.AI+OR+cat:cs.LG+OR+cat:cs.CV+OR+cat:cs.SE&sortBy=submittedDate&sortOrder=descending&max_results=20` |
| The Hacker News | RSS | `https://feeds.feedburner.com/TheHackersNews` |
| DEV Community | Resmi JSON API | `https://dev.to/api/articles?per_page=25` |
| Rust Blog | Atom | `https://blog.rust-lang.org/feed.xml` |
| Kubernetes Blog | RSS | `https://kubernetes.io/feed.xml` |

### Türkiye Kaynakları (TR)
| Kaynak | Tür | Uç Nokta |
|---|---|---|
| Webrazzi | RSS | `https://webrazzi.com/feed/` |
| Technopat | RSS | `https://www.technopat.net/feed/` |
| ShiftDelete.Net | RSS | `https://shiftdelete.net/feed/` |
| Webtekno | RSS | `https://www.webtekno.com/rss.xml` |
| DonanımHaber | RSS | `https://www.donanimhaber.com/rss/tum/` |
| Evrim Ağacı | RSS | `https://evrimagaci.org/rss.xml` |

---

## 2. Hackathon ve Etkinlik Kaynakları

### Otomatik Entegre Edilen Resmi API'ler ve Akışlar
- **EventRadar Türkiye:** `https://eventradar.dev/api/events` (Coderspace, TechCareer.net, Komünite, Tech Istanbul, Bilişim Vadisi vb. aktif Türkiye etkinlik ve hackathonları)
- **Devpost:** `https://devpost.com/api/hackathons?status[]=open&status[]=upcoming&order_by=deadline` (sayfa 1 ve 2)
- **GDG & GDG on Campus Türkiye / Global (Bevy API):** `https://gdg.community.dev/api/search/event/` (Türkiye şehirleri dahil yaklaşan etkinlikler) ve `https://gdg.community.dev/api/event/?status=Live&order_by=-start_date`
- **Türkiye Üniversite & Şehir Hackathon Duyuruları (RSS):** Google News TR hackathon/ideathon/datathon başvuru akışı
- **DEV Community Challenges:** `https://dev.to/api/articles?tag=devchallenge&per_page=10`

### Resmi Portal Bağlantısı Sunulan Platformlar
Aşağıdaki platformlar kamuya açık resmi RSS veya JSON API sunmadığından, kullanım koşullarına (ToS) saygı gereği izinsiz kazıma (scraping) yapılmaz; **Hackathonlar -> Portallar** bölümünde doğrudan resmi bağlantıları sunulur ve kullanıcı isterse kişisel etkinlik takip kaydı veya özel etkinlik RSS'i ekleyebilir:
- TEKNOFEST (`https://www.teknofest.org/tr/`)
- BTK Akademi (`https://www.btkakademi.gov.tr/`)
- Major League Hacking / MLH (`https://mlh.io/seasons/2026/events`)
- HackerEarth (`https://www.hackerearth.com/challenges/hackathon/`)
- Hackathon.com (`https://www.hackathon.com/`)

---

## 3. Özel Kaynak Ekleme ve Yönetme

1. **Ayarlar -> Kaynaklar** sekmesini açın.
2. **Özel RSS / Atom Kaynağı Ekle** formuna kaynak adını (isteğe bağlı), `https://` veya `http://` RSS/Atom adresini, dilini (`TR`/`EN`) ve türünü (`Haber Akışı` veya `Etkinlik Akışı`) girin.
3. **Doğrula ve Ekle** butonuna tıklayın. DevPulse adresi canlı olarak kontrol edip geçerli RSS/Atom olduğunu doğruladıktan sonra kaydeder.
4. Her kaynak için **Takip Et** (+15 sıralama bonusu), **Normal** veya **Hariç Tut** seçeneklerini kullanabilirsiniz.
5. Koşullu HTTP (`ETag` ve `Last-Modified`) destekleyen sunucularda değişmeyen içerik yeniden indirilmez (`304 Not Modified`). Başarısız kaynaklarda üstel geri çekilme (exponential backoff: 5 dk → 120 dk) uygulanır.
