# Prova

Öğrencilerin sınava hazırlanırken testleri **tamamen tarayıcıda** çözebildiği, Rust + [Leptos](https://leptos.dev) (CSR) ile yazılmış bir WebAssembly uygulaması. Test dosyası ve cevaplar hiçbir sunucuya gönderilmez.

**Canlı:** https://buraksenyurt.github.io/prova/

## Çalıştırma

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve --open

# release modda
trunk serve --release --open
```

Testler (tarayıcı gerekmez):

```bash
cargo test
```

### Uçtan uca testler

[`e2e/`](e2e) klasöründeki [Playwright](https://playwright.dev) testleri derlenmiş uygulamayı gerçek bir tarayıcıda çalıştırır. Cevap anahtarı elle yazılmaz: `npm test` önce katalogdaki her sınavı `md2quiz` ile JSON'a çevirir, testler doğru şıkları buradan okur. Yeni bir sınav kataloğa eklendiğinde kendiliğinden teste girer.

| Dosya | Kontrol ettiği |
|---|---|
| `catalog.spec.ts` | Her sınav `?exam=<id>` linkiyle uyarısız açılır, soru sayısı katalogla aynıdır. |
| `practice.spec.ts` | Antrenman modunda her sınavın her sorusu bir kez doğru, bir kez yanlış cevaplanır: doğru/yanlış işareti, doğru şıkkın gösterilmesi, açıklama ve sonuç. |
| `exam.spec.ts` | Sınav simülasyonunda (sorular ve şıklar karışık) hepsi doğru, hepsi yanlış ve karışık cevaplarla sonuç ekranındaki sayılar ve soru bazında sonuçlar; sınav bitmeden hiçbir sonuç gösterilmez; yarım kalan sınav sayfa yenilenince devam eder. |
| `theme.spec.ts` | Her ders temasında, açık ve koyu modda seçili şık doğru (yeşil) ya da yanlış (kırmızı) cevaba benzemez. |
| `version.spec.ts` | Sayfanın altındaki sürüm `Cargo.toml` ile, CI'da commit kimliği de derlenen commit ile aynıdır. |

Testler şıkları ekrandaki yazıya göre değil `data-choice-id`, `data-question-id`, `data-outcome` ve `data-testid` öznitelikleriyle bulur; arayüz dili değişse de çalışır.

```bash
trunk build --release --public-url /prova/
cd e2e
npm ci
npx playwright install chromium
npm test                      # dist/ klasörünü /prova/ altında sunar
npx playwright show-report    # son çalıştırmanın raporu
```

Açık bir `trunk serve` üzerinde çalıştırmak için: `PROVA_URL=http://127.0.0.1:8080/ npm test` (PowerShell: `$env:PROVA_URL="http://127.0.0.1:8080/"; npm test`). Windows'ta `cargo` için VS 2022 Developer ortamı gerekir (bkz. [CLAUDE.md](CLAUDE.md)).

## Özellikler

- **Ders sınavları:** "Yapay Zeka Destekli Yazılım Geliştirme" dersinin sınavları uygulamayla birlikte gelir ve ana sayfadan tek tıkla açılır:
  - Final örnek soruları, 27 soru: `?exam=ai-dev-final-00`
  - Senaryo Soruları I, 10 açıklamalı senaryo sorusu (RAG, MCP, Skill, döngü mühendisliği, LoRA, güvenlik): `?exam=ai-dev-practice-01`
- **OOP in Enterprise sınavları:** C# ağırlıklı dört set; OOP temelleri (`oop-00`), SOLID ve kod kalitesi (`oop-01`), veri yapıları ve algoritma performansı (`oop-02`), Dependency Injection (`oop-03`).
- **Java sınavları:** SOLID ilkeleri ve tasarım kalıpları (`java-00`); value object, aggregate, parasal hesaplamalar, Stream API, domain event'ler, transaction ve persistence (`java-01`), 20'şer soru. Tasarım kalıpları senaryoları (`java-02`), 10 açıklamalı soru. Tümü Java 21.
- **Yükleme:** JSON test dosyasını veya [Markdown ile yazılmış bir sınavı](#markdown-ile-sınav-yazmak) sürükle-bırak veya seç, bir adresten yükle ya da gömülü örnek testi dene.
- **Paylaşılabilir link:** `https://buraksenyurt.github.io/prova/?quiz=<adres>` testi açılışta otomatik yükler. Raw GitHub veya gist adresleri CORS'a izin verdiği için doğrudan çalışır; GitHub'daki `.../blob/...` sayfa linki de otomatik olarak raw adrese çevrilir.
- **İki mod**
  - *Antrenman:* her cevaptan sonra doğru şık ve açıklama gösterilir, süre baskısı yoktur.
  - *Sınav simülasyonu:* geri sayım, cevap değiştirme, "sonra bak" işareti; sonuçlar en sonda. Süre dolunca test kendiliğinden biter.
- **Soru ve şık karıştırma.** Karıştırma, tekrar üretilebilir olsun diye tohumlu (seeded) bir PRNG ile yapılır. `lock_options` işaretli sorularda ("Hepsi", "Yalnızca I ve II" gibi) şıkların sırası korunur.
- **Şık eleme:** sağ tık, uzun basma veya ⊘ düğmesiyle şıkkın üstü çizilir.
- **Olumsuz kök vurgusu:** soru kökündeki "değildir", "yanlıştır", "söylenemez", "NOT" gibi kelimeler otomatik olarak işaretlenir.
- **Sonuç ekranı:** skor, doğru/yanlış/boş sayıları, süre, zayıftan güçlüye konu kırılımı, filtrelenebilir gözden geçirme listesi ve **yanlış ve boşları tekrar çöz** düğmesi.
- **Kaldığı yerden devam:** deneme her değişiklikte `localStorage`'a yazılır, sayfa yenilense de kaybolmaz. Her testin son 10 denemesi saklanır.
- **Sınav seçimi:** ana ekranda ders sekmeleri, arama (`/` kısayolu, Türkçe karakterlerden bağımsız), durum filtreleri (çözülmedi, devam ediyor, tamamlandı, %70 altı), etiket ve seviye filtresi, sıralama (önerilen, ada göre, soru sayısına göre). Seçim tarayıcıda hatırlanır. "Önerilen" sıralama önce yarım kalanları, sonra tekrar zamanı gelmiş sorusu olanları, sonra hiç çözülmemişleri, sonra %70 altında kalanları getirir.
- **Tekrar destesi:** yanlış yapılan sorular (sınav modunda boş bırakılanlar da) sınavın tekrar destesine girer. Giriş ekranındaki **Tekrar et** düğmesi yalnızca zamanı gelen sorulardan bir antrenman başlatır. Zamanı gelmiş soru doğru bilinirse 1, 3, 7 ve 14 gün sonra yeniden sorulur, son tekrarda da doğru bilinirse desteden çıkar; zamanından önce verilen doğru cevaplar soruyu ilerletmez. Ana ekranda zamanı gelen sorusu olan sınavlar `↻` rozetiyle gösterilir, sonuç ekranı da destede neyin değiştiğini söyler. Deste her sınav için ayrı tutulur (`localStorage`).
- **Konulara göre gelişim:** giriş ekranında her konunun son 5 tam denemedeki başarısı küçük grafiklerle, sonuç ekranında ise önceki denemeye göre değişim (▲/▼) gösterilir. "Tekrar çöz" denemeleri bu karşılaştırmaya katılmaz.
- **Kod renklendirme ve formüller:** kod blokları highlight.js, `$...$` / `$$...$$` formüller KaTeX ile gösterilir. Kütüphaneler repoda (`assets/vendor`) durur ve yalnızca içerikte kod ya da formül varsa yüklenir; CDN'e bağımlılık yoktur.
- **Klavye:** `A–H` / `1–9` şık seçer, `←` / `→` gezinir, `F` işaretler.
- TR/EN arayüz, açık/koyu tema, mobil uyumlu yerleşim.
- **Sürüm bilgisi:** sayfanın altında çalışan sürüm (`Cargo.toml`) ve GitHub Actions ile derlenen sürümlerde commit kimliği gösterilir; sürüm release notlarına, commit kimliği GitHub'daki commit'e bağlanır. Commit kimliği derleme sırasında `PROVA_COMMIT` ortam değişkeninden alınır, yerel derlemelerde görünmez.

## Test dosyası formatı (`schema_version: 1`)

Örnek: [`samples/demo.json`](samples/demo.json)

```json
{
  "schema_version": 1,
  "id": "ai-dev-exam-00",
  "title": "Final Sınavı Örnek Soruları",
  "description": "Markdown (isteğe bağlı)",
  "assets_base_url": "https://raw.githubusercontent.com/<kullanıcı>/<repo>/main/",
  "settings": { "shuffle_questions": true, "shuffle_options": true, "time_limit_minutes": 60 },
  "questions": [
    {
      "id": "q01",
      "topics": ["Test", "TDD"],
      "stem": "Markdown",
      "options": [
        { "id": "a", "text": "Markdown" },
        { "id": "b", "text": "Markdown" }
      ],
      "lock_options": false,
      "answer": "a",
      "explanation": "Markdown (isteğe bağlı)"
    }
  ]
}
```

| Alan | Açıklama |
|---|---|
| `id` | Testin kimliği. Deneme geçmişi bu kimlikle saklanır. |
| `assets_base_url` | Markdown içindeki göreli görsel yolları (`./images/x.png`) bu adrese göre çözülür. |
| `settings` | Yazarın önerdiği varsayılanlar; öğrenci başlamadan önce değiştirebilir. Süre yalnızca sınav modunda uygulanır. |
| `options[].id` | Şıkkın sabit kimliği. Ekrandaki A, B, C harfleri gösterim sırasına göre verilir; karıştırma bu sayede mümkün. |
| `lock_options` | Şıkların sırası anlam taşıyorsa `true`. |
| `answer` | Doğru şıkkın `id`'si. Ya tüm sorularda olmalı ya da hiçbirinde. |
| `topics` | Sonuç ekranındaki konu kırılımı için. |

Metin alanlarında Markdown kullanılabilir: kod blokları, tablolar, listeler, görseller, `$...$` ve `$$...$$` formüller. İçerikteki ham HTML çalıştırılmaz, metin olarak gösterilir. Bilinmeyen alanlar yok sayılır.

Dosyadaki hatalar soru kimliğiyle birlikte anlaşılır bir mesajla gösterilir (geçersiz JSON'da satır/sütun bilgisiyle).

## Ders sınavları

Uygulamayla birlikte gelen sınavlar [`exams/`](exams) klasöründe durur ve [`exams/catalog.json`](exams/catalog.json) ile listelenir. Trunk bu klasörü olduğu gibi derlemeye kopyalar; uygulama kataloğu açılışta okur.

Yeni bir sınav eklemek için:

1. Sınavı [Markdown biçiminde](#markdown-ile-sınav-yazmak) (ya da JSON olarak) `exams/` altına koy. Görseller `exams/images/` altına, Markdown'da `./images/...` yoluyla.
2. `catalog.json`'a bir kayıt ekle. Kataloğun `id`'si testin kimliği olur; böylece başka bir repodan gelen dosyaları değiştirmeden olduğu gibi kopyalayabilirsin. `file` alt klasör içerebilir (`oop-in-enterprise/quiz00.md`):

```json
{
  "id": "ai-dev-final-00",
  "title": "Final Sınavı Örnek Soruları",
  "course": "Yapay Zeka Destekli Yazılım Geliştirme",
  "description": "Kısa açıklama",
  "file": "ai-dev-final-00.md",
  "questions": 27
}
```

İsteğe bağlı alanlar ana ekrandaki filtreleri ve kartları besler:

| Alan | Değer | Ne işe yarar? |
|---|---|---|
| `course` | Ders adı | Ana ekrandaki sekmeler. Aynı yazılan adlar aynı sekmede toplanır; `?course=<ad-slug>` linki o sekmeyi açar (ör. `?course=oop-in-enterprise`). |
| `level` | `beginner`, `intermediate`, `advanced` | Seviye rozeti ve seviye filtresi. |
| `minutes` | Pozitif tam sayı | Kartta tahmini süre (`~20 dk`). |
| `tags` | Metin listesi | Etiket filtresi ve kart üzerindeki etiketler. Etiketler ve konular İngilizce yazılır (`Code Quality`, `Design Patterns`, `AI Security` gibi). Soruların `<!-- topics: -->` etiketleriyle **aynı adları** kullanırsan "Önerilen" sıralama, öğrencinin zayıf olduğu konuları içeren sınavları öne alır. |

Bir derse alan teması (renk paleti) atamak için kataloğun üst seviyesindeki `courses` bölümünü kullan. Anahtar, sınav kayıtlarındaki `course` adıyla birebir aynı yazılır:

```json
"courses": {
  "Java": { "theme": "java" },
  "OOP in Enterprise": { "theme": "csharp" }
}
```

Geçerli temalar: `java`, `csharp`, `ai`, `rust`, `default`. Tema; o dersin sekmesini, sınav kartlarını ve dersin bir sınavı açıldığında giriş/soru/sonuç ekranlarının vurgu rengini belirler. Tema atanmamış dersler adlarından türetilen renkle görünmeye devam eder. Renkler `style.css` içindeki `[data-domain="<tema>"]` bloklarında (açık ve koyu mod için ayrı) tanımlıdır; yeni tema eklemek için orada bir blok ve `src/source/catalog.rs` içindeki `DomainTheme`'e bir değer eklenir.

3. `cargo test` çalıştır. `shipped_exams_are_valid` testi her sınavın uyarısız dönüştüğünü, tüm cevapların olduğunu, kimliğin ve soru sayısının katalogla aynı olduğunu ve göreli görsellerin klasörde bulunduğunu doğrular. Aynı test CI'da her push'ta çalışır.

`oop-in-enterprise/` altındaki dosyalar `oop-in-enterprise` reposunun `exams` klasörüyle birebir aynıdır; güncellemek için klasörü üzerine kopyalamak yeterli.

`ai-dev-final-00.md`, ders reposundaki [Exam00.md](https://github.com/buraksenyurt/ai-based-development-lecture/blob/main/Exam00.md) dosyasının kopyasıdır; konu ilerlemesi için her soruya `<!-- topics: ... -->` etiketi eklenmiş, Soru 25'teki tablo Soru 26 ve 27'ye de konmuştur (sorular sıra karıştırıldığında ya da tek başına tekrar çözüldüğünde de anlaşılır olsun diye).

## Markdown ile sınav yazmak

Sınavları JSON yerine doğrudan Markdown ile yazabilirsin. `.md` dosyası uygulamaya yüklendiğinde tarayıcıda JSON'a çevrilir; giriş ekranındaki **JSON olarak indir** düğmesiyle dönüştürülmüş hali alınabilir. Örnek: [`samples/exam-sample.md`](samples/exam-sample.md)

````markdown
# Sınav başlığı
İsteğe bağlı açıklama.

<!-- id: final-00 -->
<!-- time: 40 -->

## Soru 1
Soru kökü: kod blokları, tablolar, görseller, "- I." öncülleri olabilir.

- A) Birinci şık
- B) İkinci şık

> Açıklama: İsteğe bağlı; şıklardan sonra '>' ile.

<!-- topics: RAG, Testing -->

## Cevap Anahtarı
| Soru No | Doğru Cevap |
|---|---|
| 1 | B |
````

- Sorular `## Soru N` veya `## Question N` başlıklarıyla başlar. Şıklar A'dan başlayıp sırayla gider ve şu biçimlerden biriyle yazılabilir: `- A) ...`, `- **A)** ...`, `A) ...`, `A-) ...` ya da tek başına `A)` satırı ve altında bir kod bloğu (şıkların kod olduğu sorular için). Kod bloklarının girintisi korunur.
- Cevaplar `## Cevap Anahtarı` / `## Answer Key` tablosundan ya da soru içindeki `<!-- answer: B -->` yorumundan okunur. Başlığı olmayan bir `| Soru | Doğru Cevap |` tablosu da cevap anahtarı sayılır. Ya tüm soruların cevabı olmalı ya da hiçbirinin.
- Testin kimliği sırasıyla katalogdaki `id`'den, dosyadaki `<!-- id: ... -->` yorumundan ya da dosya adından gelir.
- `<!-- topics: ... -->` konu etiketleri, `<!-- lock -->` şık sırasını korur. "Hepsi", "Yalnızca I ve II" gibi şıklarda sıra zaten otomatik korunur.
- Açıklama şıklara harfle atıf yapıyorsa (`**A**` yanlış, çünkü ...) soruya `<!-- lock -->` ekle; aksi halde şıklar karıştırıldığında harfler tutmaz. Dönüştürücü bu durumda uyarı verir.
- Dosya bir URL'den yüklendiğinde göreli görsel yolları (`./images/x.png`) dosyanın klasörüne göre çözülür.

Komut satırından:

```bash
cargo run --bin md2quiz -- Exam00.md -o exam00.json \
    --assets-base-url https://raw.githubusercontent.com/<kullanıcı>/<repo>/main/
```

`md2quiz --help` diğer seçenekleri (`--id`, `--time`, `--shuffle-questions`, `--no-shuffle-options`) listeler. Çıktı yazılmadan önce uygulamanın kendi şema doğrulamasından geçirilir.

## Mimari

```
src/
├── domain/       Saf model, tarayıcı API'si yok → cargo test ile test edilir
│   ├── quiz.rs       Quiz, Question, Choice; AnswerKey ayrı tutulur
│   ├── attempt.rs    Deneme durumu: sıra, cevaplar, işaretler, süre, kurallar
│   ├── summary.rs    Skor ve konu kırılımı
│   ├── history.rs    Deneme geçmişi ve konu bazlı gelişim
│   └── rng.rs        Tohumlu karıştırma
├── dto/          Dosya formatları (v1) → domain dönüşümü ve doğrulama
├── convert.rs    Sınav Markdown'ı → JSON (uygulama ve md2quiz ortak kullanır)
├── bin/md2quiz.rs  Komut satırı dönüştürücü
├── source/       QuizSource trait'i: dosya, URL, katalog, gömülü/saklanan metin
├── grading/      Grader trait'i: LocalGrader (cevap anahtarıyla, tarayıcıda)
├── markdown.rs   Güvenli Markdown render, görsel yolları, olumsuz kök vurgusu
├── build_info.rs Sürüm ve derlenen commit (sayfa altında gösterilir)
exams/            Uygulamayla gelen sınavlar ve catalog.json
e2e/              Playwright uçtan uca testleri (cevap anahtarı md2quiz ile üretilir)
assets/
├── enhance.js    highlight.js ve KaTeX'i ihtiyaç anında yükleyip uygular
└── vendor/       highlight.js 11.11.1 ve KaTeX 0.16.25 (lisanslarıyla)
├── catalog_view.rs  Ana ekran: sınav durumu, arama, filtre ve sıralama mantığı
├── storage.rs    localStorage: devam eden deneme, son test, geçmiş, ana ekran seçimi
├── i18n.rs       TR/EN, eksik çeviri derleme hatası verir
├── app.rs        Uygulama durumu ve ekranlar arası akış
└── components/   home, intro, runner, results, question, header, footer
```

### Servise geçişe hazırlık

İki soyutlama, ileride soruların ve değerlendirmenin bir servise taşınmasını arayüze dokunmadan mümkün kılar:

- **`QuizSource`**: soruların nereden geldiği. Bir `ApiSource` eklemek yeterli.
- **`Grader`**: cevabın doğru olup olmadığına kim karar verir. Sorular (`Question`) doğru cevabı **taşımaz**; cevap anahtarı yalnızca `LocalGrader`'ın içindedir. `RemoteGrader` aynı toplu (batch) API'yi kullanarak cevapları servise gönderebilir. Antrenman modu tek soru, sınav modu tüm soruları tek çağrıda yollar.

`answer` alanı olmayan bir dosya bugün de geçerlidir. Uygulama onu yükler ama değerlendirici olmadığı için başlatmaya izin vermez.

> **Not:** Şimdilik cevaplar JSON dosyasında açıkça durur. Uygulama antrenman amaçlı olduğu için bu bilinçli bir karardır; cevapları gizlemeye çalışmak yerine Faz 3'te değerlendirme servise taşınacak.

## Yol haritası

- ~~**Faz 2:** kod renklendirme, KaTeX ile formüller, Exam Markdown → JSON dönüştürücü, konu bazlı ilerleme geçmişi.~~
- **Faz 3 (beklemede):** `ApiSource` + `RemoteGrader`, servis tarafı, öğrenci kimliği ve sonuçların toplanması. Statik soru setleri ve cevaplar ayrı bir repoya taşınabilir; o zamana kadar sınavlar `exams/` klasöründe uygulamayla birlikte yayınlanıyor. Katalog adresi (`CATALOG_URL`) servise yönlendirilerek bu yapı kademeli olarak taşınabilir.

## Yayınlama

`main` dalına yapılan her push'ta GitHub Actions önce `cargo test`'i, ardından yayınlanacak `dist` klasörü üzerinde uçtan uca testleri çalıştırır; hepsi geçerse uygulamayı GitHub Pages'e yayınlar ([`.github/workflows/deploy.yml`](.github/workflows/deploy.yml)). Pull request'lerde aynı testler çalışır ama yayın yapılmaz. Bir test kırılırsa Playwright raporu workflow'a artifact olarak eklenir. İlk seferde repo ayarlarından **Settings → Pages → Source: GitHub Actions** seçilmelidir.

### Sürüm çıkarma

`v*` biçiminde bir tag push'landığında [`.github/workflows/release.yml`](.github/workflows/release.yml) testleri çalıştırır, uygulamayı derler, `dist` klasörünü `prova-<tag>.zip` olarak paketler ve sürüm notları commit'lerden üretilen bir GitHub Release oluşturur. Paket göreli adreslerle derlendiği için herhangi bir statik sunucuda, alt dizinde de çalışır.

Tag, `Cargo.toml`'daki sürümle aynı olmalıdır; değilse workflow durur.

```bash
# Cargo.toml: version = "0.1.0"
git tag -s v0.1.0 -m "Faz 1"
git push origin v0.1.0
```

## Kod kalitesi

Kod tabanı (Rust, JavaScript, CSS ve HTML) SonarQube'da tek proje olarak analiz edilir.

> SonarQube 26.8 · 11 Aralık 2026 · commit `3a46489` (v0.12.0)

| Quality Gate | Güvenilirlik | Güvenlik | Bakım | Clippy | Kapsam | Tekrar |
|---|---|---|---|---|---|---|
| ✅ Passed | A (0 bug) | A (0 zafiyet) | A (7 code smell) | 0 uyarı | %82,6* | %2,0 |

![SonarQube proje özeti: Quality Gate Passed, güvenlik/güvenilirlik/bakım A](docs/sonarqube/sonarqube-overview.png)

\* Tarayıcıya bağlı arayüz kodu `cargo test` ile çalıştırılamadığı için kapsam oranına katılmaz; ayrıntılar raporda.

Kapsam dağılımı, açık bulgular ve analizi kendi makinenizde çalıştırma adımları: **[docs/CODE_QUALITY.md](docs/CODE_QUALITY.md)**
