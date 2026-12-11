# Kod kalitesi (SonarQube)

[← README](../README.md)

Kod tabanı yerel bir SonarQube sunucusunda **tek proje** (`prova`) olarak analiz edilir. Arayüz de Rust (Leptos → WASM) ile yazıldığından Rust, JavaScript, CSS ve HTML aynı taramada birlikte incelenir. Üçüncü parti kod (`assets/vendor/`), derleme çıktıları (`dist/`, `target/`) ve sınav içerikleri (`exams/`, `samples/`) analiz dışıdır.

**Kapsam ölçümünün dışında kalan dosyalar.** Testler tarayıcı olmadan (`cargo test`) çalışır. Yalnızca tarayıcıda çalışabilen kod bu yüzden hiçbir testle çalıştırılamaz ve kapsam oranına katılmaz (`sonar.coverage.exclusions`):

- `src/components/**`: Leptos bileşenleri
- `src/app.rs`: uygulama durumu ve ekran akışı
- `src/storage.rs`: `localStorage` erişimi
- `src/source/browser.rs`: dosya, adres ve `fetch` ile yükleme
- `src/main.rs`, `assets/enhance.js`

Bu dosyalar bulgu, karmaşıklık ve tekrar açısından **analiz edilmeye devam eder**; yalnızca kapsam oranı, testlerin ulaşabildiği kod üzerinden hesaplanır. Bileşenlerdeki mantık mümkün olduğunca saf fonksiyonlara çıkarılıp test edilir (ör. `components/runner.rs` içindeki `key_action` ve `item_class`).

## Son analiz raporu

> SonarQube 26.8 · 11 Aralık 2026 · commit `3a46489` (v0.12.0)

| Ölçüt | Sonuç |
|---|---|
| **Quality Gate** | ✅ **Passed** (Clean as You Code uyumlu; yeni kod kapsamı %83,0, yeni kodda tekrar %0,6, yeni bulgu 0) |
| Güvenilirlik (Reliability) | **A**, 0 bug |
| Güvenlik (Security) | **A**, 0 zafiyet |
| Güvenlik incelemesi (Hotspots) | **A**, 0 hotspot |
| Bakım kolaylığı (Maintainability) | **A**, 7 code smell, 90 dk teknik borç (%0,0 borç oranı) |
| Clippy uyarısı | 0 |
| Test kapsamı (coverage) | %82,6 (72 birim testi + 1 entegrasyon testi; tarayıcıya bağlı dosyalar hariç, bkz. yukarısı). Arayüz ayrıca 62 Playwright uçtan uca testiyle doğrulanır (README'de "Uçtan uca testler"); bunlar kapsam oranına katılmaz. |
| Kod tekrarı (duplication) | %2,0 |
| Kod satırı (ncloc) | 8.580 (36 dosya, 355 fonksiyon) |

![SonarQube proje özeti: Quality Gate Passed, güvenlik/güvenilirlik/bakım A](sonarqube/sonarqube-overview.png)

**Dil dağılımı:** Rust 6.776 · CSS 1.706 · JavaScript 81 · HTML 17 satır

**Kapsam dağılımı:**

| Katman | Kapsam |
|---|---|
| `src/convert.rs` (Markdown → JSON) | %97,1 |
| `src/markdown.rs` | %96,9 |
| `src/catalog_view.rs` | %96,6 |
| `src/grading/` | %100 |
| `src/domain/` (`review.rs`: %99,6) | %92,7 |
| `src/dto/` | %88,7 |
| `src/source/` (`browser.rs` hariç) | %86,1 |
| `src/build_info.rs` (sürüm ve commit) | %88,9 |
| `src/i18n.rs` (çeviri tabloları) | %16,9 |
| `src/bin/md2quiz.rs` (komut satırı aracı) | %0 |

![SonarQube kapsam ölçümleri, src dizini](sonarqube/sonarqube-coverage.png)

**Açık bulgular (7, tamamı bakım kolaylığı):** 4 adet yüksek bilişsel karmaşıklık (`rust:S3776`: `convert.rs` içinde üç fonksiyon, `dto/v1.rs`), `enhance.js` içinde 2 küçük öneri (optional chaining, boş `catch`) ve `style.css` içinde 1 tekrarlanan seçici (`.md pre`).

![SonarQube açık bulgular listesi](sonarqube/sonarqube-issues.png)

> Ekran görüntüleri [`sonarqube/`](sonarqube/) klasöründedir ve yukarıdaki analize aittir.

### Önceki analizlere göre

| Tarih | Commit | Değişiklik | Quality Gate | Bulgu | Teknik borç | Kapsam |
|---|---|---|---|---|---|---|
| 11 Aralık 2026 | `3a46489` | Seçili şık rengi temadan bağımsız (`--select`); puanlama entegrasyon testi; uçtan uca test kancaları (`data-*`); sayfa altında sürüm ve commit (`build_info.rs` + 2 test). Yeni bulgu yok, yeni kod kapsamı %83,0 | ✅ | 7 | 90 dk | %82,6 |
| 2 Aralık 2026 | `b0536a7` | Tekrar destesi eklendi (`domain/review.rs` + 10 test); yeni kod kapsamı %82,5 | ✅ | 7 | 90 dk | %82,3 |
| 2 Aralık 2026 | `de2879f` | `runner.rs` parçalara ayrıldı (bilişsel karmaşıklık 75 → bulgu kapandı); tarayıcıya bağlı dosyalar kapsam ölçümünden çıkarıldı | ✅ | 7 | 90 dk | %82,3 |
| 2 Aralık 2026 | `f1bfdc8` | İlk analiz | ✅ | 8 | 96 dk | %48,1* |

\* Tüm dosyalar üzerinden. Sonraki satırlarda tarayıcıya bağlı dosyalar hariç tutulduğu için iki oran farklı tabanlara dayanır ve doğrudan karşılaştırılmamalıdır.

## Analizi çalıştırmak

**Gereksinimler**

- Erişilebilir bir SonarQube sunucusu (varsayılan: `http://localhost:9000`). Yoksa Docker ile ayağa kaldırılabilir:
  ```bash
  docker run -d --name sonarqube -p 9000:9000 sonarqube:community
  ```
- SonarQube'da oluşturulmuş bir token (**My Account → Security → Generate Token**, tür: *Global Analysis* veya *User*). İlk taramada `prova` projesi otomatik oluşturulur.
- Docker (tarayıcı `sonarsource/sonar-scanner-cli` imajı ile çalışır, ayrıca kurulum gerekmez).
- Clippy ve kapsam için:
  ```bash
  rustup component add clippy llvm-tools-preview
  cargo install cargo-llvm-cov
  ```
- Windows'ta MSVC araç zinciri (Visual Studio veya Build Tools, *Desktop development with C++*). Betik, linker PATH'te değilse ortamı kendisi yükler.

**Çalıştırma**

```powershell
# Windows (PowerShell)
$env:SONAR_TOKEN = "squ_..."
.\scripts\sonar-scan.ps1
```

```bash
# Linux / macOS
export SONAR_TOKEN=squ_...
./scripts/sonar-scan.sh
```

Betik sırasıyla şunları yapar:

1. `cargo clippy --all-targets --message-format=json` → `clippy.json`
2. `cargo llvm-cov --lcov` → `lcov.info` (dosya yolları container içindeki `/usr/src` yoluna çevrilir)
3. `sonar-scanner-cli` container'ını [`sonar-project.properties`](../sonar-project.properties) ayarlarıyla çalıştırır ve sonuçları sunucuya gönderir.

Sonuçlar: `http://localhost:9000/dashboard?id=prova`. Üretilen `clippy.json`, `lcov.info` ve `.scannerwork/` git'e eklenmez.

**Seçenekler**

| PowerShell | Bash (ortam değişkeni) | Açıklama |
|---|---|---|
| `-HostUrl` | `SONAR_HOST_URL` | Container'ın sunucuya eriştiği adres. Varsayılan `http://host.docker.internal:9000` (makinedeki `localhost:9000`). |
| `-Network` | `SONAR_DOCKER_NETWORK` | SonarQube bir docker-compose ağındaysa ağ adı. Bu durumda adres örneğin `http://sonarqube:9000` olur. |
| `-SkipClippy` | `SKIP_CLIPPY=1` | Clippy adımını atlar. |
| `-SkipCoverage` | `SKIP_COVERAGE=1` | Kapsam adımını atlar. |

PowerShell betik çalıştırma politikası engellerse: `powershell -ExecutionPolicy Bypass -File scripts\sonar-scan.ps1`.

**Rapordaki değerleri güncellemek.** Yeni bir analizden sonra bu dosyadaki tablolar, `docs/sonarqube/` altındaki ekran görüntüleri ve [README](../README.md#kod-kalitesi)'deki özet tablo yenilenir.

Ölçümler API'den alınabilir:

```bash
curl -s -u "$SONAR_TOKEN:" "http://localhost:9000/api/measures/component?component=prova&metricKeys=alert_status,bugs,vulnerabilities,code_smells,coverage,duplicated_lines_density,ncloc"
```

Bu ölçümlerin hepsini (Quality Gate, ölçümler, dosya bazında kapsam, açık ve yeni bulgular, Clippy ve test sayıları) tek bir dosyada toplamak için [`scripts/sonar-collect.mjs`](../scripts/sonar-collect.mjs) kullanılır. `--wait` seçeneği, son taramanın sunucuda işlenmesini bekler:

```bash
node scripts/sonar-collect.mjs --wait   # → .scannerwork/prova-quality.json (SONAR_TOKEN gerekir)
```

Bu adımların tamamı, gerektiğinde bulguları düzelten bir döngüyle birlikte Claude Code'daki `/quality-report` skill'iyle otomatik yapılır (bkz. [CLAUDE.md](../CLAUDE.md)).

Ekran görüntüleri [`scripts/sonar-screenshots.js`](../scripts/sonar-screenshots.js) ile alınır. Betik, makinede kurulu Edge'i görünmez modda açar ve token'ı her isteğe header olarak ekler; bu yüzden oturum açmayı zorunlu tutan sunucularda da çalışır:

```bash
npm install --prefix .tools playwright-core@1   # bir kez (.tools/ git'e eklenmez)
node scripts/sonar-screenshots.js               # SONAR_TOKEN ortam değişkeni gerekir
```

Edge yoksa `SONAR_BROWSER=chrome` verilebilir.
