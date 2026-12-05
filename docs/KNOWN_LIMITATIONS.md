# DevPulse — Bilinen Sınırlamalar

1. **Windows 11 "Yalnızca Masaüstünde" (Desktop-Only) Modu**
   - Windows 11 masaüstü kabuğu (`WorkerW` / `Progman`) altına pencere gömmek, Explorer yeniden başlatmalarında, sanal masaüstlerinde ve farklı GPU ölçeklemelerinde kararsızlığa yol açabilmektedir.
   - Bu nedenle DevPulse, `desktop_only` modunda standart Win32 `SetWindowPos(HWND_BOTTOM, ...)` API'si ile pencereyi diğer uygulama pencerelerinin en altında tutar ve odak kaybedildiğinde tekrar en alta yerleştirir. Bu yaklaşım oyunlar, IDE'ler veya tarayıcıların üstüne çıkmasını kesin olarak engeller ve kararlı çalışır; ancak `Win+D` (Masaüstünü Göster) kısayolunda tüm pencerelerle birlikte küçülebilir.

2. **Bildirim Görünürlük Tespiti (Masaüstü Odak Fallback)**
   - Ekran görüntüsü alma veya sürekli ekran izleme yapılmadığı için kullanıcının başka bir monitörde/pencerede widget'ı pasif olarak okuyup okumadığı piksel düzeyinde izlenmez.
   - Bunun yerine hafif Win32 `GetForegroundWindow()` ve Tauri pencere görünürlük/odak durumu (`is_visible() && !is_minimized() && is_focused()`) kullanılır. Widget odaktayken bildirimler bastırılır; ayrıca Windows Rahatsız Etmeyin / Tam Ekran / Sunum Modu (`SHQueryUserNotificationState`) aktifken bildirim gönderilmez.

3. **Resmi API/RSS Sunmayan Hackathon Platformları**
   - **TEKNOFEST, BTK Akademi, MLH, HackerEarth ve Hackathon.com** kamuya açık resmi JSON API veya RSS akışı sunmamaktadır (veya bot/TLS koruması altındadır).
   - Kullanım koşullarına uymak ve uydurma veri üretmemek için bu platformlardan izinsiz HTML kazıma yapılmaz. Bunun yerine uygulama içinde **Portallar** panelinde doğrudan resmi bağlantıları verilir ve kullanıcının özel etkinlik RSS'i veya kişisel etkinlik kaydı eklemesine izin verilir.
   - Benzer şekilde etkinlik nesnelerinde kaynak tarafından sağlanmayan alanlar (ör. katılım koşulu veya kesin saat) asla tahmin edilmez ve açıkça **"Belirtilmedi"** olarak gösterilir.

4. **Windows Derleme Araç Zinciri (GNU / MinGW-w64)**
   - Bu makinede Visual Studio C++ Build Tools (MSVC) kurulu olmadığı için uygulama `x86_64-pc-windows-gnu` (MinGW-w64 MSVCRT) araç zinciri ile derlenmiştir.
   - `tauri-build` kaynak derleyicisi (`windres`) proje yolundaki Türkçe karakterlerden (`Masaüstü`) etkilenmemesi için `build.rs` ikon dosyasını derleme anında ASCII `OUT_DIR` dizinine kopyalayarak derler.
   - `x86_64-pc-windows-gnu` hedefinde `WebView2Loader.dll` ikili dosyasının `devpulse.exe` yanında bulunması gerekir; bu dosya paketleme aşamasında yanına ve kurulum paketine dahil edilir.
