---
name: quality-report
description: Prova'da uygulama kodu değiştikten sonra SonarQube taramasını çalıştırır, Quality Gate düşerse ya da yeni bulgu çıkarsa bulguları sınırlı bir döngüde düzeltip yeniden tarar, geçince kod kalitesi raporunu (README + docs/CODE_QUALITY.md + ekran görüntüleri) günceller ve commit'ler. "Sonar raporunu güncelle", "kod kalitesi raporu", "/quality-report" dendiğinde kullan.
---

# Kod kalitesi döngüsü

Bu skill, CLAUDE.md'deki "Feature sonrası kod kalitesi raporu" kuralını uygular. Üç agent'ı sırayla çağırır. Döngüyü **sen** (ana oturum) yönetirsin; agent'lar birbirini çağırmaz.

| Agent | Görevi |
|---|---|
| `sonar-scanner` | Taramayı çalıştırır, sonucu bekler, `.scannerwork/prova-quality.json` anlık görüntüsünü üretir ve özet döner. Kod değiştirmez. |
| `issue-fixer` | Verilen bulguları en küçük değişiklikle düzeltir, testleri çalıştırır. Commit atmaz. |
| `report-writer` | Anlık görüntüden raporu yazar ve ekran görüntülerini yeniler. Commit atmaz. |

Commit'leri sen atarsın: imzalı (`git commit -S`), İngilizce ve emir kipinde, şu satırla biten mesajla:

```
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
```

İmzalama başarısız olursa (GPG anahtarı veya agent yoksa) commit'i atlama, imzasız commit de atma. Değişiklikleri stage edilmiş bırak, commit komutunu Burak'a ver ve dur. **Push ve tag her zaman Burak'ın onayıyla yapılır.**

## 0. Ön koşullar

1. **Tetikleyici var mı?** Son rapor commit'inden bu yana uygulama kodu değişti mi?
   ```bash
   last=$(git log -1 --format=%H -- docs/CODE_QUALITY.md)
   git diff --name-only "$last"..HEAD -- src assets/enhance.js style.css index.html Cargo.toml
   ```
   Çıktı boşsa (yalnızca `exams/`, `samples/`, sürüm, doküman ya da CI değişmişse) "rapor güncel" de ve dur. `Cargo.toml`'da yalnızca `version` satırı değiştiyse bu da tetikleyici değildir.
2. **Çalışma ağacı temiz mi?** Rapor, ölçtüğü commit'in hash'ini yazar. `git status --porcelain` çıktısında commit'lenmemiş uygulama kodu varsa dur ve Burak'a önce commit edip etmeyeceğini sor.
3. **Sunucu ayakta mı?** `curl -s http://localhost:9000/api/system/status` çıktısında `"status":"UP"` olmalı ve `SONAR_TOKEN` tanımlı olmalı. Değilse dur ve raporun güncellenmediğini söyle.

## 1. Döngü (en fazla 3 tur)

Her turda:

1. `sonar-scanner` agent'ını çağır. Dönen özetten şunları al: Quality Gate durumu, düşen koşullar ve **yeni koddaki** bulgular (`newIssues`, anahtarlarıyla).
2. Gate `OK` **ve** `newIssues` boşsa döngüden çık ve 2. adıma geç.
3. Değilse `issue-fixer` agent'ını çağır. Ona düşen koşulları, yeni bulguların listesini (anahtar, kural, dosya, satır, mesaj) ve turun numarasını ver.
4. `issue-fixer`'ın sonucunu kontrol et:
   - `git diff` çıktısında yasaklı bir değişiklik var mı (aşağıdaki liste)? Varsa o değişiklikleri geri al ve döngüyü durdur.
   - Testler kırıldıysa agent kendi değişikliklerini geri almış olmalı; `git status` ile doğrula. Döngüyü durdur.
   - Hiçbir değişiklik yapmadıysa döngüyü durdur.
5. Testler geçtiyse düzeltmeyi commit et: `Fix SonarQube findings`. Bir sonraki tur, temiz bir commit üzerinde tarar.

**Durma kuralları (hangisi önce gelirse):**

- 3 tur tamamlandı.
- Aynı bulgu anahtarı iki tur üst üste `newIssues` içinde kaldı.
- `issue-fixer` testleri geçen bir düzeltme üretemedi.
- Gate `OK` ve yeni bulgu yok. Bu, başarılı çıkıştır.

**Yasak olanlar (hiçbir koşulda):**

- `sonar-project.properties` (hariç tutmalar, kapsam listesi), Quality Gate ve kural ayarları değiştirilmez.
- `#[allow(...)]`, `#[expect(...)]`, `// NOSONAR`, `eslint-disable` gibi bastırmalar eklenmez.
- Test silinmez, `#[ignore]` eklenmez, assert gevşetilmez.
- Uçtan uca testlerin dayandığı `data-*` / `data-testid` öznitelikleri kaldırılmaz.

## 2. Döngü başarısız durduysa

Gate hâlâ düşükse ya da yeni bulgu kaldıysa raporu **yazma**. Burak'a şunları anlat:

- Kaç tur sürdü, hangi bulgular kapandı.
- Hangi koşullar hâlâ düşük, hangi bulgular kaldı.
- Neden durdun (hangi durma kuralı).
- Atılan `Fix SonarQube findings` commit'leri (push edilmedi).

Karar Burak'ındır.

## 3. Rapor

Gate `OK` ve yeni bulgu yoksa:

1. Raporun ölçtüğü commit, son uygulama kodu commit'idir: `git log -1 --format=%h -- src assets/enhance.js style.css index.html Cargo.toml`. Döngü düzeltme commit'i attıysa bu, son `Fix SonarQube findings` commit'idir.
2. `report-writer` agent'ını çağır. Ona anlık görüntünün yolunu ve bu commit'i ver.
3. Dönen diff'i gözden geçir:
   - Tarih ve commit doğru mu?
   - Sayılar Türkçe biçimde mi (`%82,6`, `8.580`)?
   - Geçmiş tablosunun en üstünde tek bir yeni satır mı var?
   - Ekran görüntüleri yenilendi mi?
4. `README.md`, `docs/CODE_QUALITY.md` ve `docs/sonarqube/*.png` dosyalarını stage et ve commit et: `Refresh code quality report`. Bu commit, feature ve düzeltme commit'lerinden ayrıdır.
5. Burak'a önceki rapora göre farkları özetle: kapsam, bulgu sayısı, teknik borç, varsa düzeltilen bulgular. Push için onay iste; onay gelirse `git push`. Tag atmak bu skill'in işi değildir.
