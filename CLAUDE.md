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

### Nasıl yapılır

Bu iş **`/quality-report`** skill'iyle yapılır ([`.claude/skills/quality-report/SKILL.md`](.claude/skills/quality-report/SKILL.md)). Skill üç agent'ı ([`.claude/agents/`](.claude/agents)) kontrollü bir döngüde çalıştırır:

1. `sonar-scanner`: `scripts/sonar-scan.ps1` ile tarar, `scripts/sonar-collect.mjs` ile sonucu `.scannerwork/prova-quality.json`'a toplar.
2. `issue-fixer`: Quality Gate düşerse ya da yeni kodda bulgu çıkarsa bulguları düzeltir ve testleri (`cargo test`, clippy, uçtan uca) çalıştırır. Düzeltme `Fix SonarQube findings` commit'i olur ve yeniden taranır. En fazla 3 tur sürer. Aynı bulgu iki tur üst üste kalırsa ya da testleri geçen bir düzeltme bulunamazsa döngü durur ve rapor yazılmaz.
3. `report-writer`: gate geçince `docs/CODE_QUALITY.md`, README'deki "Kod kalitesi" bölümü ve `docs/sonarqube/` ekran görüntülerini günceller. Sonuç ayrı bir `Refresh code quality report` commit'i olur.

Gereksinimler: SonarQube `http://localhost:9000` adresinde çalışıyor olmalı ve `SONAR_TOKEN` tanımlı olmalı. Biri eksikse rapor güncellenmez ve kullanıcıya söylenir. Push için her zaman kullanıcıdan onay alınır.

`clippy.json`, `lcov.info`, `.scannerwork/` ve `.tools/` git'e eklenmez.

### Kapsam ölçümü ve tarayıcıya bağlı kod

`cargo test` tarayıcı olmadan çalışır. Bu yüzden yalnızca tarayıcıda çalışabilen dosyalar, `sonar-project.properties` içindeki `sonar.coverage.exclusions` ile kapsam oranının dışında tutulur. Bu dosyalar bulgu, karmaşıklık ve tekrar için analiz edilmeye devam eder.

- Yeni bir dosya **yalnızca** tarayıcı API'lerine bağlıysa (Leptos bileşeni, `web_sys`, `localStorage`, `fetch`) listeye eklenebilir. Bunu `docs/CODE_QUALITY.md`'deki listeye de yaz.
- Test edilebilir mantık bu dosyalara gömülmez. Mantık `domain/` ya da saf fonksiyonlara çıkarılır ve test edilir (örnek: `components/runner.rs` içindeki `key_action`).
- Quality Gate'i geçirmek için eşik düşürülmez, kural kapatılmaz, test edilebilir kod listeye eklenmez.
