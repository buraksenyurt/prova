# Kod kalitesi (SonarQube)

[← README](../README.md)

Kod tabanı yerel bir SonarQube sunucusunda **tek proje** (`prova`) olarak analiz edilir. Arayüz de Rust (Leptos → WASM) ile yazıldığından Rust, JavaScript, CSS ve HTML aynı taramada birlikte incelenir. Üçüncü parti kod (`assets/vendor/`), derleme çıktıları (`dist/`, `target/`) ve sınav içerikleri (`exams/`, `samples/`) analiz dışıdır.

## Son analiz raporu

> SonarQube 26.8 · 2 Aralık 2026 · commit `f1bfdc8` (v0.10.0)

| Ölçüt | Sonuç |
|---|---|
| **Quality Gate** | ✅ **Passed** (Clean as You Code uyumlu) |
| Güvenilirlik (Reliability) | **A**, 0 bug |
| Güvenlik (Security) | **A**, 0 zafiyet |
| Güvenlik incelemesi (Hotspots) | **A**, 0 hotspot |
| Bakım kolaylığı (Maintainability) | **A**, 8 code smell, 96 dk teknik borç (%0,0 borç oranı) |
| Clippy uyarısı | 0 |
| Test kapsamı (coverage) | %48,1 (56 birim testi) |
| Kod tekrarı (duplication) | %2,1 |
| Kod satırı (ncloc) | 7.770 (33 dosya, 289 fonksiyon) |

![SonarQube proje özeti: Quality Gate Passed, güvenlik/güvenilirlik/bakım A](sonarqube/sonarqube-overview.png)

**Dil dağılımı:** Rust 6.032 · CSS 1.640 · JavaScript 81 · HTML 17 satır

**Kapsam dağılımı.** Testler tarayıcı olmadan (`cargo test`) çalıştığı için kapsam, uygulamanın iş mantığında yoğunlaşır. Leptos bileşenleri, `app.rs` ve `localStorage` erişimi tarayıcı gerektirdiğinden bu testlerin dışında kalır ve genel oranı aşağı çeker:

| Katman | Kapsam |
|---|---|
| `src/convert.rs` (Markdown → JSON) | %97,1 |
| `src/markdown.rs` | %96,9 |
| `src/catalog_view.rs` | %96,3 |
| `src/grading/` | %90,7 |
| `src/domain/` | %88,8 |
| `src/dto/` | %88,7 |
| `src/source/` | %72,5 |
| `src/components/`, `src/app.rs`, `src/storage.rs` (tarayıcı/UI) | %0 |

![SonarQube kapsam ölçümleri, src dizini](sonarqube/sonarqube-coverage.png)

**Açık bulgular (8, tamamı bakım kolaylığı):** 5 adet yüksek bilişsel karmaşıklık (`rust:S3776`: `components/runner.rs`, `convert.rs` içinde üç fonksiyon, `dto/v1.rs`), `enhance.js` içinde 2 küçük öneri (optional chaining, boş `catch`) ve `style.css` içinde 1 tekrarlanan seçici (`.md pre`).

![SonarQube açık bulgular listesi](sonarqube/sonarqube-issues.png)

> Ekran görüntüleri [`sonarqube/`](sonarqube/) klasöründedir ve yukarıdaki analize aittir.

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

Ekran görüntüleri [`scripts/sonar-screenshots.js`](../scripts/sonar-screenshots.js) ile alınır. Betik, makinede kurulu Edge'i görünmez modda açar ve token'ı her isteğe header olarak ekler; bu yüzden oturum açmayı zorunlu tutan sunucularda da çalışır:

```bash
npm install --prefix .tools playwright-core@1   # bir kez (.tools/ git'e eklenmez)
node scripts/sonar-screenshots.js               # SONAR_TOKEN ortam değişkeni gerekir
```

Edge yoksa `SONAR_BROWSER=chrome` verilebilir.
