# Alıştırma 00 *(SOLID İlkeleri ve Tasarım Kalıpları)*

<!--
Açıklamalar sonradan eklenmiştir. Açıklamalar şıklara harfle
atıf yaptığı için her soruda "lock" yorumu ile şık sırası sabitlenmiştir.
-->

Bu testin amacı **SOLID *(Single Responsibility, Open/Closed, Liskov Substitution, Interface Segregation, Dependency Inversion)*** ilkeleri ile kurumsal projelerde sık kullanılan bazı tasarım kalıplarını *(Template Method, Strategy, State, Chain of Responsibility, Decorator, Adapter, Command)* **Java** dili üzerinden, kod parçaları ve senaryolar yardımıyla değerlendirmektir. Testin sonunda cevap anahtarı yer almaktadır.

*Not: Sorular Java 21 *(JDK 21)* sürümü üzerinden hazırlanmıştır.*

---

## Soru 1
<!-- lock -->

Geliştirilmekte olan bir abonelik platformunda yazılım geliştirici olarak görev alıyorsunuz. Müşteri modülünde yeni abonelerin JSON *(JavaScript Object Notation)* formatında gelen istekler üzerinden sisteme kaydedildiği bir senaryo söz konusu. Bu işi üstlenen **SubscriberController** sınıfının ilk sürümü aşağıdaki kod parçasında olduğu gibi yazılıyor.

```java
public class SubscriberController {
    private Database db = new Database();

    public String createSubscriber(String jsonValue) throws IOException {
        ObjectMapper mapper = new ObjectMapper();
        Subscriber subscriber = mapper.readValue(jsonValue, Subscriber.class);
        if (!isValidSubscriber(subscriber)) {
            return "ERROR";
        }
        db.save(subscriber);
        return "SUCCESS";
    }

    private boolean isValidSubscriber(Subscriber subscriber) { /* trim + regex kontrolleri */ }
    private boolean isValidAlphaNumeric(String value) { /* ... */ }
    private boolean isValidEmail(String value) { /* ... */ }
}
```

Bu sınıf JSON dönüşümü, verinin temizlenmesi *(trim)*, doğrulama *(validation)* ve depolama *(persistence)* işlerini tek başına üstlenmektedir. Bu nedenle e-posta kuralında, JSON kütüphanesinde veya veritabanında yapılacak herhangi bir değişiklik bu sınıfın değiştirilmesini de gerektirir. Buna göre **Single Responsibility Principle *(SRP)*** prensibi açısından aşağıdaki düzenlemelerden hangisinin doğru olduğu söylenebilir?

- A) Doğrulama metotlarını **static** hale getirip bir **Utility** sınıfına taşımak, JSON dönüşümü ve veritabanı kaydını controller içinde bırakmak.
- B) **SubscriberController** sınıfını **abstract** yapıp JSON, doğrulama ve kayıt işlemlerini farklı alt sınıflarda **override** etmek.
- C) **SubscriberMapper**, **SubscriberNormalizer**, **SubscriberValidator** ve **SubscriberRepositoryService** gibi her biri tek bir işten sorumlu sınıflar oluşturmak ve controller'ın sadece akışı yönetmesini *(orchestration)* sağlamak.
- D) Tüm **private** metotları **public** yaparak sınıfın birim testlerle daha kolay test edilmesini sağlamak.

> Açıklama: **SRP**, bir sınıfın değişmek için yalnızca **tek bir nedeni** olmasını ister. Bu controller'ın dört değişme nedeni var: JSON kütüphanesi, temizleme kuralları, doğrulama kuralları ve veritabanı. Her sorumluluğu ayrı bir sınıfa taşıyıp controller'a yalnızca akışı yönetme *(orchestration)* görevini bırakmak, her değişikliğin tek bir sınıfa dokunmasını sağlar. Parçalar ayrı ayrı test edilebilir ve bağımlılık olarak verilebilir hale gelir.
>
> - **A** yanlış: Sorumluluklardan yalnızca biri taşınır, JSON dönüşümü ve kayıt hâlâ controller'dadır. `static` yardımcı metotlar da sahte *(mock)* nesnelerle değiştirilemediği için test edilebilirliği azaltır.
> - **B** yanlış: Kalıtım sorumlulukları ayırmaz, sadece hiyerarşiye dağıtır. Her alt sınıf yine üst sınıfın tüm sorumluluklarını taşır ve sınıflar arası bağ güçlenir.
> - **D** yanlış: Erişim belirleyicisini değiştirmek sorumluluk sayısını değiştirmez. Üstelik iç detayları dışarı açarak kapsüllemeyi *(encapsulation)* bozar.

## Soru 2
<!-- lock -->

Bir e-ticaret sisteminin müşteri kayıt modülünde **CustomerRegistrationService** sınıfı, kayıt öncesinde müşteri bilgilerini aşağıdaki metot ile kontrol etmektedir.

```java
private boolean isValidCustomer(Customer customer) {
    if (customer.getName() == null || customer.getName().isBlank()) {
        return false;
    }
    customer.setName(customer.getName().trim());
    if (!isValidAlphaNumeric(customer.getName())) {
        return false;
    }
    if (customer.getEmail() == null || customer.getEmail().trim().length() == 0) {
        return false;
    }
    customer.setEmail(customer.getEmail().trim());
    return isValidEmail(customer.getEmail());
}

private boolean isValidEmail(String value) {
    return Pattern.compile("^[\\w.+-]+@[\\w-]+\\.[\\w.]+$").matcher(value).matches();
}
```

Bu metodu tasarım açısından değerlendirdiğinizde dikkat çeken en kritik sorun aşağıdakilerden hangisidir?

- A) Metot adı doğrulama yaptığını söylese de **setName** ve **setEmail** çağrıları ile nesne verisini değiştirmektedir *(side effect)*. Verinin temizlenmesi *(normalization)* ve doğrulanması *(validation)* iki ayrı sorumluluktur ve doğrulama yapan kodun yan etkisinin olmaMAsı beklenir.
- B) **Pattern.compile** çağrısı metot her çalıştığında tekrarlandığı için kod derlenmez.
- C) Metot **private** tanımlandığı için **Customer** nesnesinin setter metotlarına erişemez.
- D) Java'da **boolean** dönen metotlar içinde birden fazla **return** ifadesi kullanılamaz.

> Açıklama: `isValidCustomer` adı bir **sorgu** *(query)* vaat ediyor: "Bu müşteri geçerli mi?" Ama metot `setName` ve `setEmail` ile nesneyi değiştiriyor, yani aynı zamanda bir **komut** *(command)*. **Command-Query Separation** ilkesine göre bir metot ya durum değiştirmeli ya da bilgi döndürmelidir. Doğrulama yalnızca kontrol etmek için çağrıldığında bile nesnenin değişmesi beklenmeyen bir yan etkidir *(side effect)*. Temizleme *(normalization)* ve doğrulama *(validation)* ayrı adımlar olmalıdır.
>
> - **B** yanlış: `Pattern.compile` çağrısının her seferinde yapılması bir **performans** konusudur *(desen bir `static final` alanda tutulabilir)*, derleme hatası değildir.
> - **C** yanlış: Erişim belirleyicisi metodun **kendisinin** nereden çağrılabileceğini belirler. `private` bir metot, `public` setter'ları rahatlıkla çağırabilir.
> - **D** yanlış: Java'da bir metotta istediğiniz kadar `return` ifadesi kullanılabilir. Erken dönüş *(guard clause)* yaygın ve okunabilir bir tekniktir.

## Soru 3
<!-- lock -->

Farklı LLM *(Large Language Model)* sağlayıcılarına abone olan kullanıcıların harcadığı AI kredi harcamalarını hesaplayan bir faturalandırma servisi geliştirdiğimizi düşünelim. Bu servisin içeriği aşağıdaki gibidir. **ClaudeSubscriber**, **GrokSubscriber** ve **LlamaSubscriber** sınıfları arasında hesaplama davranışını tanımlayan ortak bir üst tip *(abstraction)* bulunmaMAktadır.

```java
public class BillingService {
    public double calculateTotalCredit(List<Object> subscribers) {
        double total = 0;
        for (Object subscriber : subscribers) {
            total += calculateCredit(subscriber);
        }
        return total;
    }

    public double calculateCredit(Object subscriber) {
        if (subscriber instanceof ClaudeSubscriber claude) {
            return claude.calculateAiCredit();
        } else if (subscriber instanceof GrokSubscriber grok) {
            return grok.calculateAiCredit();
        } else if (subscriber instanceof LlamaSubscriber llama) {
            return llama.calculateAiCredit();
        }
        throw new IllegalArgumentException("Bilinmeyen abone türü: " + subscriber.getClass().getSimpleName());
    }
}
```

Bu kod parçası ile ilgili aşağıdaki görüşler ortaya atılmıştır;

- **I.** Sisteme **MistralSubscriber** gibi yeni bir abone türü eklendiğinde **BillingService** sınıfına yeni bir **else if** dalı eklemek gerekir. Bu durum **Open/Closed Principle *(OCP)*** ihlalidir.
- **II.** Yeni dalı eklemeyi unutmak derleme zamanında fark edilmez. Hata ancak çalışma zamanında **IllegalArgumentException** olarak ortaya çıkar.
- **III.** Abone sınıfları `calculateAiCredit()` metodunu bildiren ortak bir soyut sınıftan *(abstract class)* türeseydi, servis `List<Subscriber>` üzerinde dolaşarak tip kontrolü yapmadan polimorfik çağrı yapabilirdi.
- **IV.** `List<Object>` kullanımı derleyiciye daha fazla bilgi verdiğinden tip güvenliğini *(type safety)* artırır.

Sizce hangi ifade/ifadeler doğrudur?

- A) Yalnız I
- B) I, II ve III
- C) II ve IV
- D) Hepsi

> Açıklama: Tip kontrolüne dayalı `if/else if` zincirleri, polimorfizmin eksik olduğunu gösteren klasik bir koku *(code smell)* örneğidir.
>
> - **I** doğru: Her yeni abone türü mevcut, test edilmiş bir sınıfın değiştirilmesini gerektirir. OCP, davranışın değiştirmek yerine **genişleterek** eklenebilmesini ister.
> - **II** doğru: Parametre `Object` olduğu için derleyici hiçbir türü reddetmez. Eksik dal ancak çalışma zamanında, o türden bir abone geldiğinde patlar.
> - **III** doğru: Ortak bir soyut tip *(abstract class veya interface)* ile döngü sadece `subscriber.calculateAiCredit()` çağırır. Yeni abone türü yeni bir alt sınıf demektir ve `BillingService` hiç değişmez.
> - **IV** yanlış: Tam tersi. `Object` derleyiciye **en az** bilgiyi veren türdür. `List<Subscriber>` kullanılsaydı yanlış tür listeye daha derleme zamanında eklenemezdi.

## Soru 4
<!-- lock -->

Bir raporlama modülünde farklı formatlarda *(PDF, Excel, CSV)* rapor üretilmektedir. Tüm formatlarda raporun verisi aynı şekilde yüklenip filtrelenmekte, yalnızca çıktının oluşturulma biçimi değişmektedir. Bu amaçla aşağıdaki soyut sınıf tasarlanmıştır.

```java
public abstract class ReportExporter {
    protected final ReportRepository repository;

    protected ReportExporter(ReportRepository repository) {
        this.repository = repository;
    }

    public final byte[] export(ReportQuery query) {
        List<ReportRow> rows = repository.load(query).stream()
                .filter(ReportRow::isVisible)
                .toList();
        return render(rows);
    }

    protected abstract byte[] render(List<ReportRow> rows);
}

public class CsvReportExporter extends ReportExporter {
    public CsvReportExporter(ReportRepository repository) { super(repository); }

    @Override
    protected byte[] render(List<ReportRow> rows) {
        return rows.stream()
                .map(ReportRow::toCsvLine)
                .collect(Collectors.joining("\n"))
                .getBytes(StandardCharsets.UTF_8);
    }
}
```

**export** metodunda kullanılan **final** anahtar kelimesinin amacı ve bu yapının bilinen adı için aşağıdaki ifadelerden hangisi doğrudur?

- A) **final**, metodun dönüş değerinin bir kez hesaplandıktan sonra değişmeyeceğini belirtir. **Singleton** kalıbı kullanılmıştır.
- B) **final**, **ReportExporter** sınıfından kalıtım yapılmasını engeller. **Factory Method** kalıbı kullanılmıştır.
- C) **final**, metodun sonucunu ilk çağrıdan sonra önbelleğe *(cache)* alır. **Decorator** kalıbı kullanılmıştır.
- D) **final**, alt sınıfların ortak akışı *(veriyi yükleme + filtreleme + çıktı üretme)* ezmesini *(override)* engeller. Değişen adım ise **protected abstract** metot ile alt sınıflara bırakılır. **Template Method** kalıbı kullanılmıştır.

> Açıklama: Bu yapı **Template Method** kalıbıdır: Algoritmanın iskeleti *(yükle, filtrele, çıktı üret)* üst sınıfta bir kez tanımlanır, değişen adım *(render)* alt sınıflara bırakılır. Bir **metoda** uygulanan `final`, alt sınıfların o metodu ezmesini *(override)* engeller. Böylece hiçbir alt sınıf, örneğin filtreleme adımını atlayarak görünmemesi gereken satırları rapora ekleyemez. `protected abstract` ise "bu adımı sen doldurmalısın ama dışarıdan çağrılmamalı" demektir.
>
> - **A** yanlış: `final` metodun dönüş değeriyle ilgili değildir. Ayrıca burada tek örnek garantisi veren bir yapı *(Singleton)* yoktur.
> - **B** yanlış: Kalıtımı engelleyen `final` **sınıfa** yazılan `final`'dır. Burada metot `final`'dır ve `CsvReportExporter` sınıfı `ReportExporter`'dan türeyebilmektedir. Nesne oluşturma da kalıbın konusu değildir *(Factory Method)*.
> - **C** yanlış: Java'da `final` hiçbir şeyi önbelleğe almaz. Decorator ise aynı arayüzü uygulayan sarmalayıcılar içindir, kalıtımla iskelet kurmaz.

## Soru 5
<!-- lock -->

Bir bildirim servisinde **Object** türünden gelen mesaj nesnesinin tipine göre farklı işlem yapmak için aşağıdaki gibi bir söz dizimi *(syntax)* kullanılmaktadır.

```java
public String describe(Object message) {
    if (message instanceof EmailMessage email) {
        return "E-posta: " + email.subject();
    }
    return "Bilinmeyen mesaj";
}
```

Bu söz dizimi ile ilgili aşağıdaki ifadeler ortaya atılmıştır:

- **I.** Tip kontrolü ve tip dönüşümü *(cast)* tek adımda yapılır. Ayrıca `(EmailMessage) message` şeklinde bir dönüşüm yazmaya gerek kalmaz.
- **II.** **email** değişkeni yalnızca koşulun **true** olduğu kapsamda *(scope)* kullanılabilir.
- **III.** Bu söz dizimi **Java 8** sürümünden beri dilde yer almaktadır.
- **IV.** **message** değişkeni **null** ise bu ifade **NullPointerException** fırlatır.

Sizce hangi ifade/ifadeler doğrudur?

- A) I ve III
- B) Yalnız I
- C) I ve II
- D) Hepsi

> Açıklama: Bu söz dizimi **pattern matching for instanceof** olarak bilinir. Java 14 ve 15'te önizleme *(preview)* olarak gelmiş, **Java 16** ile kalıcı hale gelmiştir.
>
> - **I** doğru: Tip kontrolü başarılı olursa değer, belirtilen türde yeni bir değişkene atanır. Ayrı bir cast satırına gerek kalmaz.
> - **II** doğru: Pattern değişkeni yalnızca derleyicinin koşulun **kesin olarak doğru** olduğunu bildiği yerlerde kapsamdadır *(flow scoping)*. Örneğin `if` bloğunun dışında `email` kullanılamaz.
> - **III** yanlış: Java 8'de bu söz dizimi yoktu; tip kontrolünden sonra ayrıca `(EmailMessage) message` dönüşümü yazmak gerekirdi.
> - **IV** yanlış: `null instanceof X` ifadesi her zaman **false** döner, exception fırlatmaz. Bu yüzden metot "Bilinmeyen mesaj" döner.

## Soru 6
<!-- lock -->

Token maliyeti hesaplayan bir hiyerarşide üst sınıf *(base class)* şu sözleşmeyi *(contract)* vaat etmektedir; *"Her zaman geçerli ve sıfırdan büyük veya eşit bir değer döner, asla exception fırlatmaz. Pozitif token tüketimi son geçerli birim fiyat üzerinden ücretlendirilir. Bağlantı kesildiğinde kullanılabilecek geçerli bir fiyat yerel olarak saklanır."* Bu taban sınıftan türeyen sınıflardan birisi de aşağıdaki gibidir.

```java
public class OfflineTokenCalculator extends TokenCalculator {
    private boolean isConnected = false;

    @Override
    public double calculateCost(long tokens) {
        if (!isConnected) {
            throw new UnsupportedOperationException(
                "Offline modu: Token hesaplama hizmeti kullanılamıyor.");
        }
        return 0;
    }
}
```

`TokenCalculator` türünden bir değişken bekleyen istemci kod, bu sınıfın bir örneği verildiğinde çalışma zamanında hata almaktadır. Sizce burada hangi ilke ihlal edilmiştir ve en uygun çözüm hangisidir?

- A) **Liskov Substitution Principle *(LSP)*** ihlal edilmiştir. Alt sınıf, temel sınıfın yerine kullanılamaMAktadır. Çözüm olarak bağlantı yokken de sözleşmeyi koruyan *(örneğin önbellekteki son bilinen oranla hesaplayan)* bir implementasyon yazılmalı, bağlantı yönetimi ise **Connectable** gibi ayrı bir rol arayüzüne alınmalıdır.
- B) **Interface Segregation Principle *(ISP)*** ihlal edilmiştir. Çözüm olarak **calculateCost** metodu iki farklı arayüze bölünmelidir.
- C) **Open/Closed Principle *(OCP)*** ihlal edilmiştir. Çözüm olarak temel sınıfa **if (calculator instanceof OfflineTokenCalculator)** kontrolü eklenmelidir.
- D) **Liskov Substitution Principle *(LSP)*** ihlal edilmiştir. Çözüm olarak exception fırlatmak yerine bağlantı yokken sessizce **0** döndürülmelidir.

> Açıklama: **LSP**, bir alt tipin üst tipin beklendiği her yerde, istemciyi şaşırtmadan kullanılabilmesini ister. Üst sınıf "asla exception fırlatmaz" diye söz vermişken alt sınıfın exception fırlatması sözleşmeyi zayıflatır; `TokenCalculator` ile çalışan istemci bu durumu bilemez. Doğru çözüm sözleşmeyi bağlantı yokken de korumaktır: Sözleşme zaten "son geçerli fiyatın yerel olarak saklandığını" söylüyor. Bağlantı yönetimi ise maliyet hesaplamadan ayrı bir sorumluluktur ve ayrı bir rol arayüzüne aittir.
>
> - **B** yanlış: Sorun arayüzün şişkin olması değil, alt sınıfın sözleşmeyi bozmasıdır. Tek bir metodu iki arayüze bölmek anlamsızdır.
> - **C** yanlış: Üst sınıfın alt sınıflarını tanıyıp `instanceof` ile kontrol etmesi hem OCP'yi hem de LSP'yi daha da kötüleştirir.
> - **D** yanlış: Exception kalkar ama sözleşme yine bozulur: Pozitif token tüketimi ücretlendirilmelidir. Sessizce `0` dönmek hatayı gizler ve ücretsiz kullanıma yol açar.

## Soru 7
<!-- lock -->

Aşağıdaki arayüzün sözleşmesi yorum satırlarında belirtilmiştir.

```java
/*
  Girdi     : Metot her long değerini kabul eder.
  Sonuç     : tokens <= 0 için 0 döner.
              Pozitif girdilerde sonuç deterministik ve negatif olmayan bir değerdir.
  Exception : Metot exception fırlatmaz.
  Alt tipler bu sözleşmeyi zayıflatamaz, sadece daha güçlü garantiler ekleyebilir.
*/
public interface TokenCalculator {
    double calculateCost(long tokens);
}
```

Aşağıdaki implementasyonlardan hangisi **Liskov Substitution Principle** açısından bu sözleşmeye uygundur? *(RATE = 0.002 kabul ediniz)*

A)

```java
public double calculateCost(long tokens) {
    return tokens * RATE;
}
```

B)

```java
public double calculateCost(long tokens) {
    if (tokens > 1_000_000) {
        throw new IllegalArgumentException("Çok büyük talep");
    }
    return tokens <= 0 ? 0 : tokens * RATE;
}
```

C)

```java
public double calculateCost(long tokens) {
    return tokens <= 0 ? 0 : tokens * RATE * (0.9 + Math.random() * 0.2);
}
```

D)

```java
public double calculateCost(long tokens) {
    double commission = 1.10; // %10 platform komisyonu
    return tokens <= 0 ? 0 : tokens * RATE * commission;
}
```

> Açıklama: Bir alt tip sözleşmenin **ön koşullarını güçlendiremez** *(daha az girdi kabul edemez)* ve **son koşullarını zayıflatamaz** *(daha az garanti veremez)*. Seçeneklerden yalnızca **D** tüm maddeleri karşılar: `tokens <= 0` için 0 döner, pozitif girdilerde sonuç deterministik ve negatif değildir, exception fırlatmaz. Komisyon eklemek fiyatı değiştirir ama sözleşme fiyatın kendisi hakkında bir şey söylemez.
>
> - **A** yanlış: Negatif bir girdi için negatif sonuç üretir *(örneğin -100 için -0.2)*. Sözleşme `tokens <= 0` için 0 dönmesini istiyor.
> - **B** yanlış: Bir milyonun üzerindeki girdilerde exception fırlatır. Bu hem "her long değerini kabul eder" hem de "exception fırlatmaz" maddelerini ihlal eder.
> - **C** yanlış: `Math.random()` yüzünden aynı girdi her çağrıda farklı sonuç verir; sonuç deterministik değildir.

## Soru 8
<!-- lock -->

Bellek üzerinde *(in-memory)* çalışan bir veri erişim katmanında tüm entity türleri için aşağıdaki generic arayüz tanımlanmıştır. **Customer** sınıfının **title** alanı vardır ancak **Invoice** sınıfının böyle bir alanı yoktur.

```java
public interface PersistenceService<T extends Entity> {
    void save(T entity);
    void delete(T entity);
    T findById(Long id);
    List<T> findByTitle(String title);
}

public class InvoicePersistenceService implements PersistenceService<Invoice> {
    // save, delete, findById implementasyonları...

    @Override
    public List<Invoice> findByTitle(String title) {
        // Invoice nesnelerinin title alanı yok!
        return null;
    }
}
```

Bu tasarımdaki problemi **Interface Segregation Principle *(ISP)*** doğrultusunda çözmek için aşağıdakilerden hangisi tercih edilmelidir?

- A) **Invoice** sınıfına kullanılmayacak olsa da boş bir **title** alanı eklemek.
- B) **findByTitle** metodunu `TitleSearchable<T extends Entity>` isimli ayrı bir rol arayüzüne *(role interface)* taşımak; **CustomerPersistenceService** sınıfının hem **PersistenceService** hem de **TitleSearchable** arayüzlerini, **InvoicePersistenceService** sınıfının ise yalnızca **PersistenceService** arayüzünü uygulamasını sağlamak.
- C) **null** döndürmek yerine **UnsupportedOperationException** fırlatmak.
- D) **findByTitle** metodunu arayüz içinde `default` metot olarak tanımlayıp varsayılan olarak **null** döndürmesini sağlamak.

> Açıklama: **ISP**, istemcilerin kullanmadıkları metotlara bağımlı olmaya zorlanmamasını ister. `findByTitle` her entity için anlamlı değildir; bu yüzden ortak arayüzde durmamalıdır. Onu ayrı, küçük bir **rol arayüzüne** taşıyınca her servis yalnızca gerçekten sunabildiği yetenekleri uygular. İstemci de başlığa göre arama yapabilen bir servise ihtiyaç duyduğunda `TitleSearchable` türünü ister; derleyici `InvoicePersistenceService`'in verilmesini engeller.
>
> - **A** yanlış: Arayüze uymak için domain modelini bozar. Anlamsız bir alan, modeli okuyan herkesi yanıltır.
> - **C** yanlış: Belirti değişir ama hastalık aynı kalır. Arayüz hâlâ yerine getirilemeyen bir söz verir ve hata derleme zamanından çalışma zamanına kayar *(üstelik bu bir LSP sorunudur)*.
> - **D** yanlış: `default` metot sorunu arayüzün kendisine taşır. Metot hâlâ her serviste görünür ve `null` döndürmek istemcide `NullPointerException` riskini sürdürür.

## Soru 9
<!-- lock -->

Kodları aşağıda verilen DataInspectorService sınıfı veriyi **JSON** formatına çevirip bir dosyaya yazmak üzere kodlanmış writeData isimli bir fonksiyonellik sağlamaktadır.

```java
public class DataInspectorService {
    public void writeData(Data data, String destination) throws IOException {
        JsonFormatter jsonFormatter = new JsonFormatter();
        try (PrintWriter writer = new PrintWriter(new FileWriter(destination))) {
            writer.write(jsonFormatter.format(data));
        }
    }
}
```

İlerleyen zamanlarda **XML** ve **CSV** formatlarının da desteklenmesi, ayrıca çıktının dosya yerine konsola ya da belleğe yazılabilmesi de istenmektedir. **Dependency Inversion Principle *(DIP)*** açısından bu vakayı değerlendirdiğimizde, aşağıdaki tasarımlardan hangisi en uygun çözüm olur?

A)

```java
public interface Formatter {
    String format(Data data);
}

public class DataInspectorService {
    private final Formatter formatter;

    public DataInspectorService(Formatter formatter) {
        this.formatter = formatter;
    }

    public void writeData(Data data, Writer writer) throws IOException {
        writer.write(formatter.format(data));
        writer.flush();
    }
}
```

B)

```java
public class DataInspectorService {
    private final JsonFormatter formatter = new JsonFormatter();

    public void writeData(Data data, String destination) throws IOException {
        try (PrintWriter writer = new PrintWriter(new FileWriter(destination))) {
            writer.write(formatter.format(data));
        }
    }
}
```

C)

```java
public class DataInspectorService {
    public void writeData(Data data, String destination, String format) throws IOException {
        String output = switch (format) {
            case "json" -> new JsonFormatter().format(data);
            case "xml"  -> new XmlFormatter().format(data);
            default     -> new CsvFormatter().format(data);
        };
        Files.writeString(Path.of(destination), output);
    }
}
```

D)

```java
public class DataInspectorService extends JsonFormatter {
    public void writeData(Data data, String destination) throws IOException {
        Files.writeString(Path.of(destination), format(data));
    }
}
```

> Açıklama: **DIP**'e göre üst seviye modüller alt seviye detaylara değil, **soyutlamalara** bağımlı olmalıdır. Seçenek **A**'da servis hem biçimi *(`Formatter` arayüzü)* hem de hedefi *(`java.io.Writer`)* soyutlama olarak alır ve bunları kendisi oluşturmaz, dışarıdan alır *(constructor injection)*. Yeni bir format yeni bir `Formatter` sınıfı demektir. Dosya, konsol ya da bellek ise uygun `Writer` *(`FileWriter`, `PrintWriter(System.out)`, `StringWriter`)* verilerek desteklenir. Servis hiç değişmez ve testte bir `StringWriter` ile kolayca doğrulanabilir.
>
> - **B** yanlış: Sadece yerel değişkeni alana taşır. Servis hâlâ somut `JsonFormatter` sınıfına ve dosya sistemine bağımlıdır.
> - **C** yanlış: Her yeni format bu `switch` bloğunun değişmesini gerektirir *(OCP ihlali)*. Servis tüm somut formatlayıcıları tanır ve çıktı hâlâ yalnızca dosyaya yazılabilir.
> - **D** yanlış: Kalıtım bağımlılığı ortadan kaldırmaz, aksine en sıkı bağımlılık türüdür. Servis "bir JSON formatlayıcıdır" demek anlamsızdır ve başka bir format kullanılamaz.

## Soru 10
<!-- lock -->

Bir uygulamada kullanıcılara gösterilecek karşılama mesajları aşağıdaki arayüz ile üretilmektedir. Arayüzde `@FunctionalInterface` notasyonu *(annotation)* **bulunmamaktadır**. **User** ise `record User(int id, String name)` şeklinde tanımlanmış bir **record** türüdür.

```java
public interface Greeter {
    String greet(User user);
}
```

**throws IOException** bildirimi olan bir test metodunda aşağıdaki kod parçası çalıştırılıyor olsun.

```java
Greeter greeter = u -> "Merhaba " + u.name();

StringWriter out = new StringWriter();
out.write(greeter.greet(new User(7, "Ada")));

System.out.println(out.toString().strip());
```

Sizce bu kodun çıktısı ne olur?

- A) Kod derlenmez zira **Greeter** arayüzünde `@FunctionalInterface` notasyonu olmadığından lambda ifadesi atanamaz.
- B) `Merhaba Ada`
- C) `Merhaba User[id=7, name=Ada]`
- D) Kod derlenmez, çünkü lambda ifadeleri yalnızca **java.util.function** paketindeki arayüzlere atanabilir.

> Açıklama: Tek bir soyut metodu olan her arayüz bir **functional interface**'tir ve lambda ifadesi atanabilir. `@FunctionalInterface` notasyonu bu özelliği **kazandırmaz**; yalnızca derleyiciye bir kontrol yaptırır: Arayüze ikinci bir soyut metot eklenirse derleme hatası alınır. Bu yüzden notasyon kullanmak iyi bir alışkanlıktır ama zorunlu değildir. Lambda `u.name()` ile record'un `name` bileşenini okur, `StringWriter` metni biriktirir ve `strip()` baştaki ve sondaki boşlukları temizler.
>
> - **A** yanlış: Notasyon olmadan da lambda atanabilir. Notasyon sadece niyeti belgeleyen ve derleyiciye kontrol ettiren bir işarettir.
> - **C** yanlış: Bu çıktı `"Merhaba " + u` yazılsaydı record'un otomatik `toString()` metodu ile oluşurdu. Kod `u.name()` çağırmaktadır.
> - **D** yanlış: Lambda ifadeleri **herhangi bir** functional interface'e atanabilir. `java.util.function` paketi sadece hazır, genel amaçlı arayüzler sunar.

## Soru 11
<!-- lock -->

Bir CSV formatlayıcısı yazdığımızı düşünelim. Alanları bir separator ile birleştirmek için ilk etapta aşağıdaki gibi bir kod yazdığımızı varsayalım.

```java
int id = 42;
char separator = ',';
String line = id + separator + "hello";
System.out.println(line);
```

Sizce bu kodun çıktısı ne olur? *(İpucu: ',' karakterinin Unicode/ASCII değeri 44'tür.)*

- A) `42,hello`
- B) `42hello`
- C) Kod derlenmez, **int** ile **char** toplanamaz.
- D) `86hello`

> Açıklama: Java'da `+` operatörü soldan sağa değerlendirilir ve davranışı işlenenlerin türüne göre belirlenir. İlk işlem `id + separator`: İkisi de sayısal türdür *(char, 16 bitlik işaretsiz bir tamsayıdır)*, bu yüzden aritmetik toplama yapılır ve `char` değeri `int`'e genişletilir: `42 + 44 = 86`. Ancak ikinci işlemde bir `String` devreye girer ve metin birleştirme başlar: `86 + "hello"` → `86hello`. Doğru sonuç için birleştirme bir `String` ile başlatılabilir *(`id + "" + separator`)*, `String.valueOf` ya da `String.join(",", ...)` kullanılabilir.
>
> - **A** yanlış: Ancak ifadede `String` daha önce yer alsaydı karakter metin olarak eklenirdi.
> - **B** yanlış: Ayraç kaybolmaz, sayısal değeri toplama katılır.
> - **C** yanlış: `int` ve `char` toplanabilir; `char` otomatik olarak `int`'e genişletilir *(widening primitive conversion)*.

## Soru 12
<!-- lock -->

Bir e-ticaret sitesinde kargo ücreti teslimat tipine *(STANDARD, EXPRESS, PICKUP_POINT, SAME_DAY)* göre hesaplanmaktadır. İlk sürümde tüm kurallar tek bir metot içinde **switch** ve iç içe **if** blokları ile yazılmış, statik kod analizi aracı yüksek **Cognitive Complexity** uyarısı vermiştir. Ekip, her teslimat tipinin fiyatlandırma kuralını ayrı bir sınıfa taşıyarak aşağıdaki tasarıma karar vermiştir.

```text
┌─────────────────────────────────┐      use     ┌──────────────── [ ? ] ─────────────────┐
│ ShippingCostCalculator          │─────────────>│                                        │
│ - strategies:                   │              │                                        │
│   EnumMap<DeliveryType, ?>      │              │                                        │
│ + calculate(shipment, type)     │              └───────────────────▲────────────────────┘
└─────────────────────────────────┘                                  │ implements
                    ┌───────────────────┬─────────────────────┬──────┴──────────────┐
                    │                   │                     │                     │
          ┌─────────┴────────┐ ┌────────┴────────┐ ┌──────────┴──────────┐ ┌────────┴────────┐
          │ StandardShipping │ │ ExpressShipping │ │ PickupPointShipping │ │ SameDayShipping │
          └──────────────────┘ └─────────────────┘ └─────────────────────┘ └─────────────────┘
```

Diyagramda **[ ? ]** ile gösterilen eksik parça için aşağıdaki arayüzlerden hangisi, her stratejinin sorumluluğunu yalnızca seçilen teslimat tipinin ücretini hesaplamakla sınırlar?

A)

```java
public abstract class ShippingStrategy {
    public abstract double calculate(Shipment shipment, DeliveryType type);
    // her alt sınıf içinde type değerine göre switch yapılır
}
```

B)

```java
public enum ShippingStrategy {
    STANDARD, EXPRESS, PICKUP_POINT, SAME_DAY
}
```

C)

```java
@FunctionalInterface
public interface ShippingStrategy {
    double calculate(Shipment shipment);
}
```

D)

```java
public interface ShippingStrategy {
    double calculate(Shipment shipment);
    DeliveryType nextDeliveryType(); // bir sonraki teslimat tipine kendisi karar verir
}
```

> Açıklama: Strategy kalıbının amacı, `switch` ile seçilen her algoritmayı ayrı bir sınıfa taşımaktır. Hangi stratejinin kullanılacağına `ShippingCostCalculator` karar verir *(`EnumMap` üzerinden)*. Bu yüzden stratejinin tek ihtiyacı gönderinin kendisidir ve tek bir metot yeterlidir. Tek soyut metodu olduğu için `@FunctionalInterface` olarak işaretlenebilir ve basit kurallar lambda ile de verilebilir.
>
> - **A** yanlış: Teslimat tipini stratejiye parametre olarak vermek, her alt sınıfın içinde yeniden `switch` yapılmasına yol açar. Kaçmaya çalışılan karmaşıklık sınıflara dağılarak geri döner.
> - **B** yanlış: Davranışı olmayan bir enum sadece etiketlerden oluşur ve ücret hesaplamaz. Diyagramdaki sınıflar da bir enum'u uygulayamaz *(implements)*.
> - **D** yanlış: Bir sonraki tipe nesnenin kendisinin karar vermesi **State** kalıbının sorumluluğudur. Bir ücret stratejisinin başka bir teslimat tipini bilmesi gerekmez.

## Soru 13
<!-- lock -->

Bir e-ticaret sitesinde müşteri seviyesine *(BRONZE, SILVER, GOLD)* göre indirim uygulanmaktadır. İndirim kuralları **DiscountPolicy** arayüzünü uygulayan sınıflarda tutulmakta ve aşağıdaki **DiscountCalculator** sınıfı tarafından kullanılmaktadır.

```java
@FunctionalInterface
public interface DiscountPolicy {
    double discount(Order order);
}

public class DiscountCalculator {
    private final Map<CustomerTier, DiscountPolicy> policies = new EnumMap<>(CustomerTier.class);

    public DiscountCalculator() {
        policies.put(CustomerTier.BRONZE, new BronzeDiscount());
        policies.put(CustomerTier.SILVER, new SilverDiscount());
        policies.put(CustomerTier.GOLD, new GoldDiscount());
    }

    public void register(CustomerTier tier, DiscountPolicy policy) {
        policies.put(tier, policy);
    }

    public double calculate(Order order, CustomerTier tier) {
        DiscountPolicy policy = policies.get(tier);
        if (policy == null) {
            throw new IllegalArgumentException("Bilinmeyen müşteri seviyesi: " + tier);
        }
        return Math.round(policy.discount(order) * 100) / 100.0;
    }
}
```

Kampanya döneminde **GOLD** müşterilere indirim uygulanmaması istendiği için aşağıdaki satır çalıştırılmıştır.

```java
calculator.register(CustomerTier.GOLD, order -> 0.0);
```

Eklenen bu yeni kod parçası ile ilgili aşağıdaki ifadeler ortaya atılmıştır.

- **I.** **DiscountPolicy** tek bir soyut metoda sahip olduğundan, yeni bir sınıf yazmadan lambda ifadesi ile politika verilebilir.
- **II.** **EnumMap** yalnızca belirtilen enum türünün sabitlerini anahtar olarak kabul eden, enum için optimize edilmiş bir **Map** implementasyonudur.
- **III.** **register** çağrısından sonra **GOLD** seviyesi için **calculate** metodu **0.0** döner. Çünkü mevcut politika yenisi ile değiştirilmiştir.
- **IV.** İleride **PLATINUM** gibi yeni bir müşteri seviyesi eklemek için **calculate** metoduna yeni bir **case** eklenmesi zorunludur.

Sizce bu ifadelerden hangisi/hangileri doğrudur?

- A) I, II ve III
- B) Hepsi
- C) I ve IV
- D) Yalnız II

> Açıklama: Bu tasarım Strategy kalıbının `EnumMap` ve lambda ile birleştiği yaygın bir Java uygulamasıdır.
>
> - **I** doğru: `DiscountPolicy` tek soyut metodu olan bir functional interface'tir. `order -> 0.0` lambda'sı yeni bir sınıf yazmadan bir politika üretir.
> - **II** doğru: `EnumMap`, anahtar olarak yalnızca yapıcıda verilen enum türünün sabitlerini kabul eder. İçeride sabitlerin sıra numarasıyla *(ordinal)* indekslenen bir dizi kullandığı için çok hızlı ve bellek dostudur.
> - **III** doğru: `Map.put` aynı anahtar için önceki değerin yerine yenisini koyar. `GOLD` için artık lambda çalışır ve `Math.round(0.0 * 100) / 100.0` sonucu `0.0` olur.
> - **IV** yanlış: Tasarımın kazancı tam da budur: `calculate` metodunda `switch` yoktur. Yeni seviye için enum'a sabit eklemek ve `register` ile politikasını vermek yeterlidir. Kayıt yapılmazsa metot anlamlı bir hata mesajı ile `IllegalArgumentException` fırlatır.

## Soru 14
<!-- lock -->

Bir e-ticaret platformunda siparişler **NEW -> PAID -> SHIPPED -> DELIVERED** şeklinde ilerlemekte, belirli aşamalarda ise **CANCELLED** durumuna geçebilmektedir. Mevcut **Order** sınıfında **pay()**, **ship()**, **deliver()** ve **cancel()** metotlarının her biri `switch (status)` bloğu ile başlamakta ve aynı durum kontrolleri tüm metotlarda tekrar etmektedir. Ayrıca *"ödenmiş sipariş iptal edilirse iade başlatılır"*, *"kargodaki sipariş iptal edilemez"* gibi kurallar bu bloklara dağılmış durumdadır. Amaç her durumun kendi davranışını bilmesi ve bir sonraki geçişe **durumun kendisinin** karar vermesidir.

Sizce bu senaryo için en uygun tasarım kalıbı hangisidir?

- A) **Strategy** - Çünkü hangi algoritmanın çalışacağını istemci seçer ve stratejiler birbirinden habersizdir.
- B) **State** - Çünkü nesnenin davranışı içinde bulunduğu duruma göre değişmekte, her durum ayrı bir sınıf olarak modellenmekte ve geçişlere durum nesneleri karar vermektedir.
- C) **Command** - Çünkü her sipariş işlemi geri alınabilir *(undo)* bir komut olarak saklanmalıdır.
- D) **Adapter** - Çünkü sipariş durumları dış bir sistemin formatına dönüştürülmelidir.

> Açıklama: Belirtiler State kalıbını tarif ediyor: Aynı `switch (status)` blokları birçok metotta tekrar ediyor, kurallar duruma göre dağılmış ve en önemlisi **bir sonraki duruma geçişe durumun kendisi karar vermeli**. State kalıbında her durum ayrı bir sınıftır, yalnızca kendisi için geçerli işlemleri tanımlar ve geçişi kendisi başlatır. `Order` ise işi aktif durum nesnesine devreder.
>
> - **A** yanlış: Strategy'nin sınıf diyagramı benzerdir ama niyet farklıdır: Stratejiyi **istemci** seçer ve stratejiler birbirini tanımaz. Burada ise durumlar birbirini bilir ve geçişleri kendileri yönetir.
> - **C** yanlış: Senaryoda geri alma veya işlem geçmişi ihtiyacı yoktur. Command, bir isteği nesne olarak saklama ihtiyacına çözümdür.
> - **D** yanlış: Senaryoda uyumsuz bir dış arayüz yoktur. Adapter iki uyumsuz arayüzü birbirine bağlamak içindir.

## Soru 15
<!-- lock -->

Bir destek talebi *(ticket)* sisteminde taleplerin yaşam döngüsü **OPEN -> ASSIGNED -> RESOLVED -> CLOSED** şeklindedir ve bazı aşamalarda talep **CANCELLED** durumuna geçebilmektedir. Her durum ayrı bir sınıf olarak aşağıdaki gibi modellenmiştir *(kodun sadece ilgili kısımları verilmiştir)*.

```java
public interface TicketState {
    String name();
    default void assign(Ticket ticket)  { throw invalid("atanamaz"); }
    default void resolve(Ticket ticket) { throw invalid("çözüldü olarak işaretlenemez"); }
    default void close(Ticket ticket)   { throw invalid("kapatılamaz"); }
    default void cancel(Ticket ticket)  { throw invalid("iptal edilemez"); }

    private IllegalStateException invalid(String action) {
        return new IllegalStateException(name() + " durumundaki talep " + action);
    }
}

final class AssignedState implements TicketState {
    public String name() { return "ASSIGNED"; }
    public void resolve(Ticket ticket) { ticket.transitionTo(new ResolvedState(), "Çözüldü"); }
    public void cancel(Ticket ticket)  { ticket.transitionTo(new CancelledState(), "İptal edildi, müşteriye bilgi verildi"); }
}

final class ResolvedState implements TicketState {
    public String name() { return "RESOLVED"; }
    public void close(Ticket ticket) { ticket.transitionTo(new ClosedState(), "Kapatıldı"); }
    public void cancel(Ticket ticket) {
        throw new IllegalStateException("Çözülmüş talep iptal edilemez, yeniden açma talebi oluşturulmalı");
    }
}
```

Aşağıdaki kod parçası çalıştırıldığında ekran çıktısı ne olur? *(OpenState sınıfının assign metodu talebi AssignedState durumuna geçirmektedir. `transitionTo` metoduna verilen geçiş mesajları talebin geçmişine kaydedilir; konsola yalnızca gösterilen `println` çağrıları yazar. `getStatus()` metodu aktif durumun adını döndürür.)*

```java
Ticket ticket = new Ticket("DT-1001");
ticket.assign();
ticket.resolve();
try {
    ticket.cancel();
} catch (IllegalStateException e) {
    System.out.println(e.getMessage());
}
System.out.println(ticket.getStatus());
```

- A)
  ```text
  İptal edildi, müşteriye bilgi verildi
  CANCELLED
  ```
- B) Kod derlenmez, çünkü **transitionTo** metodu **package-private** tanımlanmıştır.
- C)
  ```text
  Çözülmüş talep iptal edilemez, yeniden açma talebi oluşturulmalı
  RESOLVED
  ```
- D)
  ```text
  RESOLVED durumundaki talep iptal edilemez
  RESOLVED
  ```

> Açıklama: Akışı adım adım izleyelim: `assign()` talebi `OPEN`'dan `ASSIGNED`'a, `resolve()` ise `RESOLVED`'a taşır. `cancel()` çağrısı aktif durum olan `ResolvedState`'e devredilir. `ResolvedState`, `cancel` metodunu **kendisi ezdiği** *(override)* için arayüzdeki varsayılan *(default)* metot çalışmaz; kendi mesajıyla bir `IllegalStateException` fırlatır. Exception yakalanıp mesajı yazdırılır. Geçiş gerçekleşmediği için durum `RESOLVED` olarak kalır.
>
> - **A** yanlış: Bu mesaj ve durum, `cancel()` çağrısı `ASSIGNED` durumundayken yapılsaydı oluşurdu.
> - **B** yanlış: Soruda `transitionTo` metodunun erişim belirleyicisi hakkında bir bilgi yoktur. Ayrıca durum sınıfları `Ticket` ile aynı pakette olsaydı package-private bir metodu da çağırabilirlerdi.
> - **D** yanlış: Bu mesaj, arayüzdeki varsayılan `cancel` metodu çalışsaydı oluşurdu. Bir sınıfın kendi metodu her zaman arayüzün varsayılan metoduna göre önceliklidir.

## Soru 16
<!-- lock -->

Bir bankanın havale/EFT modülünde transfer talebi sırasıyla şu kontrollerden geçmektedir; *IBAN formatı -> alıcının kara listede olup olmadığı -> bakiye -> günlük limit -> 50.000 birim üzeri işlemlerde açıklama zorunluluğu*. İlk sürümde bu kontroller dokuz seviye iç içe **if** bloğundan oluşan *"arrow code"* biçiminde yazılmıştır. Kontrollerden herhangi biri başarısız olduğunda akış kesilmeli, başarılıysa talep bir sonraki kontrole devredilmelidir. Bu nedenle kod tekrardan gözden geçirilmiş ve **Chain of Responsibility** kalıbı tercih edilerek ve aşağıdaki soyut sınıf *(abstract class)* yazılmıştır.

```java
public abstract class TransferCheck {
    private TransferCheck next;

    public TransferCheck linkWith(TransferCheck next) {
        this.next = next;
        return next;
    }

    public final TransferResult check(TransferRequest request) {
        Optional<String> rejection = verify(request);
        if (rejection.isPresent()) {
            return TransferResult.reject(rejection.get());
        }
        if (next == null) {
            return TransferResult.approve();
        }
        ...................................
    }

    protected abstract Optional<String> verify(TransferRequest request);
}
```

Sizce boş bırakılan satıra *(...)* aşağıdaki ifadelerden hangisi gelmelidir?

- A) `return next.verify(request);`
- B) `return TransferResult.approve();`
- C) `next = null; return check(request);`
- D) `return next.check(request);`

> Açıklama: Chain of Responsibility'de her halka kendi kontrolünü yapar: Reddederse zincir burada biter, başarılı olursa talep **bir sonraki halkaya devredilir**. Devretmenin doğru yolu, sonraki halkanın `check` metodunu çağırmaktır; çünkü yalnızca `check` hem kontrolü yapar hem de zinciri devam ettirir. Kodda son halka da zaten ele alınmıştır *(`next == null` ise onay)*.
>
> - **A** yanlış: `verify` yalnızca o halkanın kendi kuralını çalıştırır ve `Optional<String>` döner; dönüş türü `TransferResult` olmadığı için derlenmez. Derlenseydi bile zincir ikinci halkada dururdu.
> - **B** yanlış: Sonraki halkalar hiç çalışmadan talep onaylanır. Örneğin bakiyesi yetersiz bir havale onaylanmış olur.
> - **C** yanlış: Zincir bağlantısı kalıcı olarak koparılır ve aynı halka için `check` yeniden çağrılır. Kontrol ikinci kez yapılır, sonraki halkalar ise yine çalışmaz.

## Soru 17
<!-- lock -->

Döviz kuru getiren bir servise önbellekleme *(cache)*, loglama ve geçici hatalarda yeniden deneme *(retry)* yetenekleri **Decorator** kalıbı ile eklenmiştir. Tüm sınıflar **ExchangeRateProvider** arayüzünü uygulamaktadır. Davranışlar şöyledir;

- **RemoteRateClient(2)**: Uzak servisi temsil eder, ilk **2** çağrıda zaman aşımı *(IllegalStateException)* fırlatır, sonrakilerde kur değerini döner. **getCallCount()** uzak servise kaç kez gidildiği bilgisini verir.
- **RetryingRateProvider(delegate, 3)**: **IllegalStateException** alındığında en fazla **3** deneme yapar.
- **CachingRateProvider(delegate)**: Sonuçları `computeIfAbsent` ile önbelleğe alır. Bir döviz kuru çifti için başarılı ve null olmayan bir sonuç önbellekte bulunduğu sürece sarmaladığı nesneye tekrar gitmez. Hesaplama exception ile biterse önbelleğe kayıt eklenmez.
- **LoggingRateProvider(delegate, log)**: Her çağrıda istek ve başarılı sonuç için birer log satırı yazar.

```java
RemoteRateClient client = new RemoteRateClient(2);
List<String> log = new ArrayList<>();

ExchangeRateProvider provider =
        new LoggingRateProvider(
                new CachingRateProvider(
                        new RetryingRateProvider(
                                new RemoteExchangeRateProvider(client), 3)),
                log::add);

provider.getRate("USD/TRY");
provider.getRate("USD/TRY");

System.out.println(client.getCallCount() + " / " + log.size());
```

Sizce bu kodun çalışma zamanı çıktısı ne olur?

- A) `3 / 4`
- B) `6 / 4`
- C) `3 / 2`
- D) `1 / 4`

> Açıklama: Sarmalama sırası dıştan içe şöyledir: **Logging → Caching → Retrying → Remote**.
>
> - **Birinci çağrı:** Logging istek satırını yazar *(1)*. Cache boş olduğu için Retrying'e gidilir. Uzak servis ilk iki denemede zaman aşımı verir, üçüncüde kuru döner: **3** uzak çağrı. Retrying başarılı sonuç döndüğü için cache sonucu saklar. Logging sonuç satırını yazar *(2)*.
> - **İkinci çağrı:** Logging istek satırını yazar *(3)*. `USD/TRY` cache'te olduğu için içerideki hiçbir katmana gidilmez. Logging sonuç satırını yazar *(4)*.
>
> Sonuç: `3 / 4`. Retrying'in Caching'in **içinde** olması, yeniden denemelerin dışarıdan tek bir çağrı gibi görünmesini sağlar.
>
> - **B** yanlış: İkinci çağrıda uzak servise tekrar gidildiğini varsayar; cache bunu engeller.
> - **C** yanlış: Logging her çağrıda **iki** satır yazar *(istek + sonuç)*.
> - **D** yanlış: Retry'ı yok sayar. İlk iki deneme başarısız olduğu için uzak servise üç kez gidilir.

## Soru 18
<!-- lock -->

Bir e-ticaret uygulaması iki farklı sanal POS sağlayıcısı *(provider)* ile çalışmaktadır. Sağlayıcıların kütüphaneleri bize ait değildir ve değiştirilemez.

- **PayFastClient**: Tutarı kuruş cinsinden **long** olarak bekler *(149.90 TL → 14990)* ve sonucu sayısal bir kod ile döner *(0 = başarılı)*.
- **LegacyBankPos**: XML metni ile çalışır, tutarı metinsel bilgi olarak ve virgüllü bekler *("1250,50")*, cevap kodu **"00"** ise başarılıdır.

İş akışının *(CheckoutService)* bu detayları bilmeMEsi ve yalnızca kendi dilinde tasarlanmış bir arayüzle *(`BigDecimal` türünde, iki ondalıklı TL tutarı ve PaymentResult dönüşü)* konuşması hedeflenmektedir. Aşağıdaki çizelgede yer alan tasarım ile ilerlenmesi kararlaştırılmıştır.

```text
┌──────────────────┐      use     ┌────────────────────────────────────┐
│ CheckoutService  │─────────────>│ <<interface>> PaymentGateway       │
└──────────────────┘              │ + charge(orderNo,                  │
                                  │     BigDecimal amount)             │
                                  │   : PaymentResult                  │
                                  └─────────────────▲──────────────────┘
                                                    │ implements
                          ┌─────────────────────────┴──────────────────────┐
                          │                                                │
                 ┌────────┴─────────┐                          ┌───────────┴───────────┐
                 │      [ ? ]       │                          │ LegacyBankPosAdapter  │
                 └────────┬─────────┘                          └───────────┬───────────┘
                          │ has-a                                          │ has-a
                 ┌────────▼──────────────────┐                 ┌───────────▼───────────┐
                 │ PayFastClient             │                 │ LegacyBankPos         │
                 │ + makePayment(ref,        │                 │ + process(xml)        │
                 │   long kurus, currency)   │                 └───────────────────────┘
                 └───────────────────────────┘
```

Sizce **[ ? ]** ile gösterilen eksik parça için aşağıdakilerden hangisi kullanılmalıdır?

A)

```java
public class PayFastAdapter extends PayFastClient {
    // PaymentGateway uygulanmaz, CheckoutService doğrudan makePayment çağırır
}
```

B)

```java
public class PayFastAdapter implements PaymentGateway {
    private final PayFastClient client;

    public PayFastAdapter(PayFastClient client) { this.client = client; }

    @Override
    public PaymentResult charge(String orderNo, BigDecimal amount) {
        long amountInKurus = amount.movePointRight(2).longValueExact();
        PayFastResponse response = client.makePayment(orderNo, amountInKurus, "TRY");
        return response.code() == 0
                ? PaymentResult.ok(response.transactionRef())
                : PaymentResult.failed("Ödeme alınamadı (PayFast kodu: " + response.code() + ")");
    }
}
```

C)

```java
public class CheckoutService {
    public PaymentResult pay(String provider, String orderNo, BigDecimal amount) {
        if ("PAYFAST".equals(provider)) { /* kuruş dönüşümü + kod kontrolü */ }
        else if ("BANK".equals(provider)) { /* XML oluşturma + "00" kontrolü */ }
        return PaymentResult.failed("Bilinmeyen sağlayıcı");
    }
}
```

D)

```java
public interface PaymentGateway {
    // Hedef arayüz PayFast'e uyacak şekilde değiştirilir
    PayFastResponse charge(String orderNo, long amountInKurus, String currencyCode);
}
```

> Açıklama: **Adapter** kalıbı, değiştiremediğimiz bir sınıfın arayüzünü, istemcinin beklediği arayüze dönüştürür. **B** seçeneğindeki `PayFastAdapter`, `PaymentGateway`'i uygular ve `PayFastClient`'ı **kompozisyon** ile içinde tutar *(object adapter)*. Kuruş dönüşümü ve sayısal kodun yorumlanması gibi sağlayıcıya özgü tüm detaylar burada kalır; `CheckoutService` bunların hiçbirini bilmez. `longValueExact()` ise ikiden fazla ondalık basamak gibi kayıplı bir dönüşümde sessizce yuvarlamak yerine exception fırlatarak parasal hatanın gizlenmesini önler.
>
> - **A** yanlış: Hedef arayüz uygulanmadığı için `CheckoutService` doğrudan sağlayıcının API'sine bağımlı kalır. Kalıbın amacı ortadan kalkar.
> - **C** yanlış: Tüm sağlayıcı detayları iş akışına taşınır. Her yeni sağlayıcı yeni bir `if` dalı ve `CheckoutService`'in değişmesi demektir.
> - **D** yanlış: Kendi arayüzümüzü bir sağlayıcıya göre biçimlendirmek bağımlılığın yönünü tersine çevirir. `LegacyBankPosAdapter` artık bu arayüze uyamaz.

## Soru 19
<!-- lock -->

Sıra tabanlı bir strateji oyununda hamlelerin geri alınması *(undo)* ve yinelenmesi *(redo)* için **Command** tasarım kalıbı kullanılmıştır. **CommandHistory** sınıfı aşağıdaki gibi tasarlanmıştır.

```java
public class CommandHistory {
    private final Deque<Command> undoStack = new ArrayDeque<>();
    private final Deque<Command> redoStack = new ArrayDeque<>();

    public void execute(Command command) {
        command.execute();
        undoStack.push(command);
        redoStack.clear();
    }

    public boolean undo() {
        if (undoStack.isEmpty()) return false;
        Command command = undoStack.pop();
        command.undo();
        redoStack.push(command);
        return true;
    }

    public boolean redo() {
        if (redoStack.isEmpty()) return false;
        Command command = redoStack.pop();
        command.execute();
        undoStack.push(command);
        return true;
    }
}
```

**MoveUnitCommand(board, unit, dx, dy)** birimi verilen miktar kadar hareket ettirir, **undo** çağrıldığında ise önceki konumuna geri götürür. Örnek bir kullanım senaryosu aşağıdaki gibidir.

```java
GameBoard board = new GameBoard();
board.addUnit("Okçu", new Position(0, 0), 100);
CommandHistory history = new CommandHistory();

history.execute(new MoveUnitCommand(board, "Okçu", 1, 0));
history.execute(new MoveUnitCommand(board, "Okçu", 0, 2));
history.undo();
history.execute(new MoveUnitCommand(board, "Okçu", 3, 0));
boolean result = history.redo();
```

Yukarıdaki kod çalıştırıldığında *Okçu* biriminin son konumu ve **result** değişkeninin değeri ne olur?

- A) Konum `(1, 2)`, result `true`
- B) Konum `(1, 2)`, result `false`
- C) Konum `(4, 2)`, result `true`
- D) Konum `(4, 0)`, result `false`

> Açıklama: İki yığının durumunu adım adım izleyelim:
>
> 1. `(1, 0)` hamlesi: Konum `(1, 0)`. Undo yığınında 1 komut var.
> 2. `(0, 2)` hamlesi: Konum `(1, 2)`. Undo yığınında 2 komut var.
> 3. `undo()`: Son hamle geri alınır, konum `(1, 0)` olur. Komut redo yığınına geçer.
> 4. `(3, 0)` hamlesi: Konum `(4, 0)`. `execute` metodu **redo yığınını temizler**.
> 5. `redo()`: Redo yığını boş olduğu için hiçbir şey yapılmaz ve metot `false` döner.
>
> Yeni bir komut çalıştırıldığında redo geçmişinin silinmesi bilinçli bir tasarımdır: Geri alınan hamle, artık değişmiş olan bir tahtaya göre kaydedilmiştir ve yeniden uygulanması tutarsız bir duruma yol açabilir. Metin editörleri de aynı şekilde davranır.
>
> - **A** ve **B** yanlış: Üçüncü hamlenin hiç çalışmadığını varsayar.
> - **C** yanlış: Redo yığınının yeni komut ile temizlendiğini gözden kaçırır.

## Soru 20
<!-- lock -->

Kod incelemelerinde *(code review)* karşılaşılan belirtilerden hangi tasarım kalıbına bakılması gerektiğini bilmek, doğru refactoring kararını vermeyi kolaylaştırır. Aşağıdaki tabloda kodda görülen belirtiler ve ilgili tasarım kalıpları yer almaktadır.

| | **Kodda görülen belirti** | | **Harf** | **Tasarım kalıbı** |
| --- | --- | --- | --- | --- |
| 1 | Bir **state alanına** göre dallanan ve birden çok metotta tekrar eden `switch` blokları | | a | **Chain of Responsibility** |
| 2 | Asıl işin etrafına eklenen `cache/log/retry` gibi yetenekler, metotlara eklenen `boolean` türü parametreler | | b | **Command** |
| 3 | Geri alma *(undo)*, yineleme *(redo)*, kuyruğa alma *(queue)* veya işlemleri tekrar oynatma *(replay)* ihtiyacı | | c | **Decorator** |
| 4 | Sırayla çalışan ve herhangi biri akışı kesebilen kontroller, iç içe `if` blokları | | d | **State** |

Sizce doğru eşleştirme hangisidir?

- A) 1-a, 2-c, 3-b, 4-d
- B) 1-d, 2-b, 3-c, 4-a
- C) 1-d, 2-c, 3-b, 4-a
- D) 1-c, 2-d, 3-a, 4-b

> Açıklama: Belirtilerden kalıba giden yol:
>
> - **1 → d (State):** Bir durum alanına göre dallanan ve birçok metotta tekrar eden `switch` blokları, her durumun ayrı bir sınıf olması gerektiğini gösterir.
> - **2 → c (Decorator):** `cache`, `log`, `retry` gibi asıl işten bağımsız yetenekler ve bunları açıp kapatan `boolean` parametreler, aynı arayüzü uygulayan ve birbirini sarmalayan sınıflarla çözülür. Hangi yeteneklerin kullanılacağına nesneler oluşturulurken karar verilir.
> - **3 → b (Command):** Geri alma, yineleme, kuyruğa alma ve tekrar oynatma için işlemin bir **nesne** olarak saklanması gerekir.
> - **4 → a (Chain of Responsibility):** Sırayla çalışan ve herhangi biri akışı kesebilen kontroller, iç içe `if` blokları *(arrow code)* yerine birbirine bağlanan halkalarla ifade edilir.
>
> Diğer seçenekler bu eşleşmelerin en az ikisini karıştırır *(örneğin **B**, Decorator ile Command'ın yerini değiştirir)*.

---

## Cevap Anahtarı

| Soru No | Doğru Cevap |
| ------- | ----------- |
| 1 | C |
| 2 | A |
| 3 | B |
| 4 | D |
| 5 | C |
| 6 | A |
| 7 | D |
| 8 | B |
| 9 | A |
| 10 | B |
| 11 | D |
| 12 | C |
| 13 | A |
| 14 | B |
| 15 | C |
| 16 | D |
| 17 | A |
| 18 | B |
| 19 | D |
| 20 | C |
