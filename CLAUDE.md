# Prova: çalışma talimatları

Rust + Leptos (CSR) ile yazılmış, WASM olarak tarayıcıda çalışan sınav uygulaması. Ayrıntılar için [README.md](README.md).

## Temel komutlar

- Geliştirme sunucusu: `trunk serve --open`
- Testler (tarayıcı gerekmez): `cargo test`
- Lint: `cargo clippy --all-targets`
- Windows'ta `cargo` doğrudan çalıştırıldığında VS Insiders'ın linker'ı seçilip `LNK1104` hatası alınabilir. `scripts/sonar-scan.ps1` VS 2022 ortamını kendisi yükler; elle derlerken de VS 2022 Developer ortamı kullanılmalı.

## Commit kuralları

- Mesajlar İngilizce ve emir kipinde: `Add ...`, `Fix ...`, `Set a new minor version`.

## Feature sonrası kod kalitesi raporu

`main` dalına yeni bir **feature** eklendiğinde, yani uygulama kodu değiştiğinde, SonarQube analizi tekrarlanır ve rapor güncellenir. Kodun kalitesine dair kanıt her zaman son sürümü yansıtmalıdır.

**Uygulama kodu:** `src/`, `assets/enhance.js`, `style.css`, `index.html`, `Cargo.toml` bağımlılıkları.

**Tetiklemeyen değişiklikler:** Yalnızca sınav içeriği (`exams/`, `samples/`), yalnızca sürüm numarası, yalnızca dokümantasyon ya da CI değişiklikleri. Bunlardan sonra rapor güncellenmez.

### Adımlar

1. **Sunucuyu kontrol et.**
   ```bash
   curl -s -u "$SONAR_TOKEN:" http://localhost:9000/api/system/status
   ```
   `SONAR_TOKEN` tanımlı değilse ya da sunucu `UP` dönmüyorsa adımları atla ve kullanıcıya raporun güncellenmediğini söyle.
2. **Analizi çalıştır.** Proje kökünden `.\scripts\sonar-scan.ps1` (PowerShell) komutunu çalıştır. Betik Clippy ve kapsam raporlarını üretir, ardından taramayı gönderir. Sonra `api/ce/task` ile işlemin `SUCCESS` olmasını bekle.
3. **Quality Gate'e bak.**
   ```bash
   curl -s -u "$SONAR_TOKEN:" "http://localhost:9000/api/qualitygates/project_status?projectKey=prova"
   ```
   - Sonuç `OK` değilse **hiçbir şey commit etme**. Düşen koşulları ve yeni bulguları (`api/issues/search`) kullanıcıya raporla, karar onundur.
4. **Ölçümleri topla.**
   - `api/measures/component`: alert_status, bugs, vulnerabilities, code_smells, security_hotspots, sqale_index, coverage, duplicated_lines_density, ncloc, files, functions, ncloc_language_distribution ve not ölçütleri.
   - `api/measures/component_tree`: dizin ve dosya bazında kapsam.
   - `api/issues/search?resolved=false`: açık bulgular.
   - Clippy uyarı sayısını `clippy.json` içindeki `"reason":"compiler-message"` satırlarından, test sayısını `#[test]` sayısından al.
5. **Ekran görüntülerini yenile.**
   ```bash
   node scripts/sonar-screenshots.js
   ```
   Betik ilk kez kullanılıyorsa önce `npm install --prefix .tools playwright-core@1` çalıştır. Görüntüleri açıp kontrol et: proje adı görünmeli, bilgilendirme bandı kalmamalı.
6. **Raporu güncelle.**
   - `docs/CODE_QUALITY.md`: başlıktaki tarih, commit ve sürüm satırı; ölçüm tablosu; dil dağılımı; kapsam tablosu; açık bulgular paragrafı.
   - `README.md` → "Kod kalitesi": tarih/commit satırı ve özet tablo.
   - Commit olarak, raporun ölçtüğü feature commit'inin kısa hash'ini yaz. Sürüm `Cargo.toml`'dan alınır.
   - Sayılar Türkçe biçimde yazılır: `%48,1`, `7.770`.
   - `docs/CODE_QUALITY.md` → "Önceki analizlere göre" tablosunun en üstüne yeni bir satır ekle.
   - Önceki rapora göre belirgin bir değişiklik varsa (kapsam düşüşü, yeni yüksek önemde bulgu) kullanıcıya özetle.
7. **Commit et.** Feature commit'inden **ayrı** bir commit at: `Refresh code quality report`. Push için kullanıcıdan onay al.

`clippy.json`, `lcov.info`, `.scannerwork/` ve `.tools/` git'e eklenmez.

### Kapsam ölçümü ve tarayıcıya bağlı kod

`cargo test` tarayıcı olmadan çalışır. Bu yüzden yalnızca tarayıcıda çalışabilen dosyalar, `sonar-project.properties` içindeki `sonar.coverage.exclusions` ile kapsam oranının dışında tutulur. Bu dosyalar bulgu, karmaşıklık ve tekrar için analiz edilmeye devam eder.

- Yeni bir dosya **yalnızca** tarayıcı API'lerine bağlıysa (Leptos bileşeni, `web_sys`, `localStorage`, `fetch`) listeye eklenebilir. Bunu `docs/CODE_QUALITY.md`'deki listeye de yaz.
- Test edilebilir mantık bu dosyalara gömülmez. Mantık `domain/` ya da saf fonksiyonlara çıkarılır ve test edilir (örnek: `components/runner.rs` içindeki `key_action`).
- Quality Gate'i geçirmek için eşik düşürülmez, kural kapatılmaz, test edilebilir kod listeye eklenmez.
