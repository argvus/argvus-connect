---
title: ARGVUS Connect
description: Linux masaüstünde Google Drive, FUSE üzerinden okuma ve yazma erişimli bir klasör olarak bağlanır.
---

# ARGVUS Connect

ARGVUS Connect, Google Drive’ınızı Linux masaüstünde bir klasör olarak gösterir. Klasör FUSE3 ile bağlanır ve değişikliklere izin verir: dosyaları açabilir ve kopyalayabilir, klasöre yeni dosyalar kopyalayabilir, dosyaları düzenleyip üzerine yazabilir, klasör oluşturabilir, dosya ve klasörleri yeniden adlandırıp taşıyabilir ve silebilirsiniz. Değişiklikler doğrudan Google Drive’a gider. Silme işlemi öğeyi Google Drive çöp kutusuna gönderir. Çevrimdışı kopya ve iki yönlü senkronizasyon yoktur: başka bir yerde yapılan değişiklikler, periyodik denetimden sonra klasörde görünür.

ARGVUS Connect bağımsız ve isteğe bağlı bir projedir. ARGVUS masaüstü gerektirmez, ama onunla birlikte çalışır: `argvus` kuruluysa `argvus connect` komutu onu başlatır ve ARGVUS’un temasını ve dilini izler.

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Sınırlamalar

- Google Fotoğraflar desteklenmez. 31 Mart 2025’ten itibaren Google Photos Library API yalnızca uygulamanın kendi oluşturduğu medyaya erişim verir; bu yüzden tüm fotoğraf kitaplığı bağlanamaz.
- Google Dokümanlar, E-Tablolar ve Slaytlar tarayıcıda açılan bağlantı dosyaları olarak görünür (aşağıdaki klasör bölümüne bakın). Yeniden adlandırılabilir, taşınabilir ve çöp kutusuna silinebilirler, ancak içerikleri klasör üzerinden düzenlenemez.
- Sırayla yazılmış, 8 MiB’tan büyük bir dosyada Google Drive’a gönderilmiş baytları yeniden yazan bir program G/Ç hatası alır.
- `fsync` yüklemeyi zorlamaz. Yükleme, program dosyayı kapattığında yapılır.
- İzin ve sahiplik değişiklikleri (`chmod`, `chown`) başarılı olur ama yok sayılır, çünkü Google Drive bunları saklamaz.
- Bir dosya hâlâ yazılırken klasör bağlantısı kesilirse, o dosyanın son değişiklikleri kaybolur.
- Değişikliklere çevrimdışı erişim ve iki yönlü senkronizasyon yoktur.

## Paketler

| Paket | Gerekli | Sağladığı |
|---|---|---|
| `argvus-connect` | Evet | `argvus-connect` komutu, pencere, terminal arayüzü, arka plan hizmeti ve masaüstü girdisi. `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` ve `glibc` paketlerine bağlıdır. ARGVUS masaüstü gerekmez. |
| `argvus` | İsteğe bağlı | `argvus connect` komutu ile ARGVUS teması ve dili. |
| `gnome-keyring` | İsteğe bağlı, önerilir | Google oturum açma bilgisini saklar. Herhangi bir Secret Service sağlayıcısı çalışır. |

```bash
sudo pacman -S argvus-connect
```

`argvus-connect` kurulu değilse `argvus connect` durur ve kurulum komutunu gösterir.

## Google istemcisini ayarlama

ARGVUS Connect bir Google istemcisi içermez. Her kullanıcı kendi Google Cloud projesinde, **Google Auth Platform** üzerinden bir OAuth istemcisi oluşturur. Google Auth Platform’daki değişikliklerin uygulanması birkaç dakika sürebilir.

1. [Google Cloud konsolunu](https://console.cloud.google.com/) açın ve bir proje oluşturun ya da sayfanın üstündeki proje seçicide mevcut bir projeyi seçin.
2. Google Drive API’yi etkinleştirin: **APIs & Services** > **Library** bölümüne gidin, **Google Drive API** araması yapın ve **Enable** seçin.
3. **Google Auth Platform**’u açın. Projede henüz bir yapılandırma yoksa **Get started** seçin ve şunları doldurun:
   - **App information**: bir uygulama adı (ör. “ARGVUS Connect”) ve destek e-posta adresiniz;
   - **Audience**: **External**;
   - **Contact information**: e-posta adresiniz.

   Kullanıcı veri politikasını kabul edin ve **Create** seçin.
4. **Data Access** > **Add or remove scopes** bölümüne gidin, `https://www.googleapis.com/auth/drive` kapsamını ekleyin (Google Drive API, `.../auth/drive` olarak listelenir), ardından **Update** ve **Save** seçin. Bu kısıtlı bir kapsamdır; ARGVUS Connect’e Google Drive’ınızdaki dosyalar için okuma ve yazma erişimi verir. Liste zaten `https://www.googleapis.com/auth/drive.readonly` içeriyorsa orada bırakabilirsiniz; değişikliklere izin veren tam kapsamdır.
5. **Audience** bölümünde uygulamanın nasıl yayımlanacağını seçin. İki seçenek var:
   - **Testing** (varsayılan): **Test users** altında **Add users** seçin ve oturum açacağınız tam Google hesabını ekleyin. Yalnızca listelenen hesaplar oturum açabilir. Google, Testing durumundaki uygulamaların oturumlarını 7 gün sonra geçersiz kılar; bu nedenle her hafta yeniden oturum açmanız gerekir.
   - **In production**: **Publish app** seçin. Test kullanıcısı gerekmez ve oturum açma her hafta sona ermez. Google uygulamayı doğrulamadığı için tarayıcıda “Google hasn’t verified this app” görünür: **Advanced** seçin, uygulamaya gidin ve erişime izin verin. Kendi kullanımınız için doğrulama gerekmez.
6. **Clients** > **Create client** bölümüne gidin, **Application type** alanını **Desktop app** olarak ayarlayın, bir ad girin ve **Create** seçin. İstemcinin JSON dosyasını, iletişim kutusundaki indirme düğmesiyle veya daha sonra istemci listesinden indirin.
7. İstemciyi şu yollardan biriyle ARGVUS Connect’e verin:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

Pencerede **Google istemcisini ayarla** ardından **İstemci dosyasını içe aktar** kullanın ya da istemci kimliğini ve gizli anahtarı yapıştırın. İstemciyi değiştirmek sizi oturumdan çıkarır, çünkü oturum açma, onu veren istemciye bağlıdır. Ardından, sonraki bölümde anlatıldığı gibi `argvus-connect login` ile oturum açın.

## Oturum açma ve bağlama

```bash
argvus-connect login
```

Komut oturum açma adresini gösterir ve bir ekran varsa tarayıcıda açar. Oturum açma, `127.0.0.1` üzerinde sunulan bir sayfada tamamlanır. Komut sonucu bekler. Tamamlanmayan bir oturum açma beş dakika sonra kendiliğinden durur.

Oturum açma başarılı olduktan sonra, `mount.automount` açıksa (varsayılan) Google Drive `~/Google Drive` konumuna bağlanır. Bağlamayı ve bağlantıyı kesmeyi elle de yapabilirsiniz:

```bash
argvus-connect mount
argvus-connect unmount
```

Yazma desteği eklenmeden önce oturum açmış hesaplar yalnızca okuma iznine sahiptir. Klasör salt okunur kalır ve **Erişim** satırı değer olarak **Salt okunur** gösterir, ikinci satırda “Yeniden oturum açın ve dosyalarınızı değiştirmeye izin verin” yazar (`argvus-connect status` bu satırı değerin altına yazar). Pencere ve terminal arayüzü ardından yeniden **Sign in** sunar. **Data Access** bölümünde `https://www.googleapis.com/auth/drive` kapsamını ekleyin (yukarıdaki 4. adım) ve yazmayı etkinleştirmek için yeniden oturum açın.

Aynı hesapla yeniden oturum açmak (örneğin değişikliklere izin vermek için) dosya listesini ve önbelleği korur. Klasör daha önce bağlıysa veya `mount.automount` etkinse (varsayılan), yeni izinle yeniden bağlanır. Başka bir hesapla oturum açmak her şeyi değiştirir.

## Klasör

- Varsayılan bağlama noktası `~/Google Drive` konumudur. Başka bir mutlak yol kullanmak için yapılandırmada `mount.path` değerini ayarlayın. Klasör yoksa oluşturulur. Boş olmayan bir dizin reddedilir, çünkü içindeki dosyalar gizlenirdi.
- Google Dokümanlar, E-Tablolar, Slaytlar ve diğer yerel Google dosyaları `.desktop` bağlantı dosyaları olarak görünür, örneğin `Plan.desktop`. Birini açmak belgeyi tarayıcıda açar. Web bağlantısı olmayan yerel dosyalar ve çöp kutusundaki dosyalar gösterilmez.
- Dosya adındaki `/` karakteri `／` (tam genişlikli eğik çizgi) olarak gösterilir. Aynı klasördeki iki öğe aynı adı taşıyorsa ikincisine bir numara verilir: `rapor (2).pdf`, ya da klasörler ve uzantısız adlar için `Photos (2)`. Numaralar yeniden başlatmadan sonra da aynı kalır.
- Google Drive’daki değişiklikler varsayılan olarak 60 saniyede bir denetlenir. Pencerede ya da terminal arayüzünde **Check for changes**, ya da `argvus-connect sync`, denetimi hemen yapar.

### Klasöre yazma

- Klasör oluşturabilir, klasöre yeni dosyalar kopyalayabilir, mevcut dosyaların üzerine yazabilir veya bunları düzenleyebilir, dosya ve klasörleri yeniden adlandırabilir ve taşıyabilir (klasörler arasında da), ayrıca dosya ve boş klasörleri silebilirsiniz.
- Silme işlemi öğeyi **Google Drive çöp kutusuna** taşır; oradan geri yüklenebilir. Mevcut bir dosyanın üzerine başka bir dosyayı yeniden adlandırmak, değiştirilen dosyayı çöp kutusuna taşır.
- Boş olmayan bir klasör kaldırılamaz. Program `Directory not empty` alır; önce klasörün içini boşaltın.
- Yüklemeler yerel kopya olarak tutulmaz. Baştan sona yazılan bir dosya (örneğin `cp`, `rsync` veya bir dosya yöneticisiyle), yazılırken 8 MiB’lık parçalar hâlinde Google Drive’a gönderilir ve yalnızca bellek kullanılır; 8 MiB’a kadar olan dosyalar kapatılana kadar bellekte kalır. Yalnızca bir program sırayı bozarak yazarsa ya da mevcut bir dosyayı yerinde düzenlerse, içerik yükleme bitene kadar `~/.cache/argvus/connect/uploads` altında adsız bir geçici dosyada tutulur. Bu dosyanın adı yoktur ve bir çökmeden sonra bile otomatik olarak silinir.
- Yükleme, program dosyayı kapattığında tamamlanır. Hatalar kapatma sırasında programa bildirilir: Google Drive depolama alanı doluysa `No space left on device`, izin kaybedilmişse `Permission denied` alınır.
- `df` ve dosya yöneticilerinde görünen boş alan, Google Drive depolama kotasıdır.
- Google Drive bir değişikliği reddederse durumda “Klasördeki bir değişiklik Google Drive’a ulaşmadı: …” sorunu nedeniyle gösterilir.

## Arayüzler

| Komut | Sonuç |
|---|---|
| `argvus-connect` | ARGVUS’ta seçilen arayüzü açar (aşağıdaki bölüme bakın). Bu seçim yoksa ekran varsa GTK penceresini, yoksa terminal arayüzünü açar. |
| `argvus-connect --gui` | GTK penceresini açar. Pencere, ARGVUS Kontrol Merkezi'nin boyutu olan `1380 × 840` ile açılır; ARGVUS'ta yüzer ve ekranın ortasında durur. |
| `argvus-connect --tui` | Terminal arayüzünü açar. Bir terminalin dışından başlatılırsa ve ARGVUS kuruluysa `argvus tui-terminal` aracılığıyla bir terminal penceresi açar. |
| `argvus-connect status [--json]` | Hesabı, bağlamayı, erişimi, güncellemeleri ve önbelleği gösterir. `--json` durumu JSON olarak yazdırır. |
| `argvus-connect configure` | Google istemcisini ayarlar (`--client-id` ile `--client-secret`, ya da `--credentials-file`). |
| `argvus-connect login` | Google Drive’da oturum açar ve sonucu bekler. |
| `argvus-connect logout` | Oturumu kapatır. |
| `argvus-connect mount`, `unmount` | Klasörü bağlar veya bağlantısını keser. |
| `argvus-connect sync` | Google Drive’daki değişiklikleri hemen denetler. |
| `argvus-connect clear-cache` | İndirilen dosya bloklarını siler. |

`--gui` ve `--tui` birlikte kullanılamaz. Aynı komutlar, aynı argümanlarla `argvus connect` olarak da kullanılabilir; örneğin `argvus connect --tui` veya `argvus connect sync`.

Aynı anda yalnızca bir ARGVUS Connect penceresi çalışır. `argvus-connect --gui`, yeni bir pencere açmak yerine zaten açık olan pencereyi odaklar: Hyprland'da pencere öne getirilir ve Hyprland o çalışma alanına geçer. Hyprland dışında ikinci başlatma çalışan pencereye devredilir. Bir terminal dışından (örneğin bir menüden veya tuş kısayolundan) başlatılan `--tui`, açık olan ARGVUS Connect terminal penceresini odaklar; yoksa yenisini açar ve `$XDG_RUNTIME_DIR` içindeki `argvus-connect-tui.lock` kilit dosyası, hızlı iki başlatmanın iki pencere açmasını önler. Hyprland dışında açık bir terminal penceresi algılanmaz, bu nedenle sonraki bir başlatma başka bir pencere açar. Bir terminal içinde başlatılan `--tui` o terminalde çalışır ve denetlenmez.

Pencere ve terminal arayüzü aynı durumu gösterir ve aynı işlemleri sunar. Durumda **Erişim** satırı bulunur ve değeri “Okuma ve yazma” veya “Salt okunur” olur. Yeni oturum açma gerektiren salt okunur bir oturum “Salt okunur” gösterir ve ikinci satırda “Yeniden oturum açın ve dosyalarınızı değiştirmeye izin verin” yazar.

### Arayüzü seçme

`--gui` veya `--tui` olmadan `argvus-connect` (ve `argvus connect`), ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect içinde seçilen arayüzü açar. Seçim `/appearance/application_interfaces/connect` konumunda `gui` veya `tui` olarak saklanır; varsayılan pencere. ARGVUS kayan pencere modunda bu mod terminal uygulamalarına izin vermediği için pencere her zaman açılır. Ekran yoksa terminal arayüzü açılır. ARGVUS kurulu değilse ekran varsa pencere açılır. `--gui` ve `--tui` seçimin önüne geçer.

### Düzen

Pencere ve terminal arayüzü aynı düzeni kullanır:

Başlığın altında bir satır durumu özetler.
Solda **Bağlantı** bölümü (Hesap, Klasör, Erişim) ve **Etkinlik ve önbellek** bölümü (Güncellemeler, ve kullanım çubuklu Önbellek).
Sağda **Eylemler** bölümü, kartlardan oluşan bir ızgara. İlk eylem tüm genişliği kaplar, diğerleri satır başına ikişer gösterilir.
Altta **Yapılandırma** bölümü (Oturumla birlikte başlat, Google istemcisini ayarla) ve **Oturumu kapat** tek başına, kırmızıyla.

Dört ok tuşu kartlar arasında hareket eder; terminal arayüzü ayrıca `h`, `j`, `k` ve `l` tuşlarını kabul eder. Enter seçili kartı çalıştırır, F5 yeniler, Esc kapatır. Dar terminaller durumu eylemlerin üstünde gösterir. Kısa terminaller kart açıklamalarını gizler ve seçili kartın görünür kalması için kaydırır.

## Oturumla birlikte başlatma

Pencere ve terminal arayüzü **Start with the session** seçeneğini sunar; bu seçenek `argvus-connect.service` systemd kullanıcı birimini etkinleştirir. Etkinken klasör oturum açıldığında bağlanır. **Do not start with the session** birimi devre dışı bırakır. Etkin değilken arka plan hizmeti, bir arayüz ya da komut ona ihtiyaç duyduğunda başlar.

## Oturumu kapatma, bağlantıyı kesme ve önbellek

- **Sign out** klasörün bağlantısını keser, anahtarlıktaki kayıtlı oturum açma bilgisini siler ve önbelleği ile dizin anlık görüntüsünü temizler. ARGVUS Connect, yetkilendirmeyi iptal etmesi için Google’a istekte bulunmaz.
- **Unmount** klasörü dosya yöneticisinden kaldırır. Dosyalar Google Drive’da kalır. Klasördeki bir dosya açıksa klasör hemen ayrılır ve açık dosya kapanana kadar okunmaya devam eder. Klasör hâlâ yerinde duruyorsa bağlantı kesme, dosyaların hâlâ açık olduğunu bildirir: bunları kapatıp yeniden bağlantıyı kesin. Hâlâ yazılmakta olan bir dosya, bağlantı kesildiğinde son değişikliklerini kaybeder.
- **Clear cache** indirilmiş kopyaları siler. Açıldıklarında yeniden indirilirler.

Önbellek ve dizin anlık görüntüsü `$XDG_CACHE_HOME/argvus/connect` konumunda tutulur (varsayılan `~/.cache/argvus/connect`). Önbellek en fazla `cache.limit_mib` MiB dosya bloğu tutar. Geçici dosya gerektiren devam eden yüklemeler aynı dizindeki `uploads` alt klasöründe tutulur.

## Yapılandırma

Yapılandırma dosyası `$XDG_CONFIG_HOME/argvus/connect/config.toml` konumudur (varsayılan `~/.config/argvus/connect/config.toml`). OAuth istemcinizi içerdiği için özeldir (0600 kipi). Dosyayı arka plan hizmeti yazar; pencere, terminal arayüzü ve komut satırı yapılandırmayı hizmet üzerinden değiştirir.

```toml
version = 1

[google]
client_id = "YOUR_CLIENT_ID.apps.googleusercontent.com"
client_secret = "YOUR_CLIENT_SECRET"

[mount]
# path = "/home/you/Google Drive"   # empty: ~/Google Drive
automount = true
read_only = false

[cache]
limit_mib = 2048

[sync]
poll_interval_seconds = 60
```

| Anahtar | Varsayılan | Anlamı |
|---|---|---|
| `google.client_id`, `google.client_secret` | boş | Kendi OAuth istemciniz (Desktop app). |
| `mount.path` | `~/Google Drive` | Bağlama noktası. Mutlak bir yol olmalıdır. |
| `mount.automount` | `true` | Hizmet, oturumu açık bir hesapla başladığında sürücüyü bağlar. |
| `mount.read_only` | `false` | `true` ise, hesabın yazma izni olsa bile klasör salt okunur kalır. |
| `cache.limit_mib` | `2048` | İndirilen dosya blokları için disk alanı, MiB cinsinden. En az 64. |
| `sync.poll_interval_seconds` | `60` | Uzak değişiklik denetimleri arasındaki saniye. En az 15. |

Yenileme jetonu bu dosyada değildir. GNOME Keyring gibi bir Secret Service anahtarlığında saklanır.

## Sorun giderme

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). Tarayıcıda seçilen Google hesabı test kullanıcısı değil. Bu hesabı **Audience** > **Test users** altına ekleyin ya da uygulamayı yayımlayın, ardından `argvus-connect login` komutunu yeniden çalıştırın.
- **Her hafta oturum kapanıyor.** Uygulama **Testing** durumunda ve Google oturumu 7 gün sonra geçersiz kılıyor. `argvus-connect login` ile yeniden oturum açın ya da uygulamayı yayımlayın (**Audience** > **Publish app**).
- **“Google hasn’t verified this app” uyarısı.** Kendi oluşturduğunuz bir uygulama için beklenen bir durumdur, In production modunda da. **Advanced** seçin ve kendi kullanımınız için devam edin.
- **Yazma “Read-only file system” hatasıyla başarısız oluyor.** Hesap salt okuma izniyle oturum açtı ya da `mount.read_only` değeri `true`. `argvus-connect login` ile yeniden oturum açın ve dosyalarınızı değiştirmeye izin verin ya da `[mount]` bölümünde `read_only = false` ayarlayın. `argvus-connect status` “Erişim” satırını gösterir.
- **Klasör tüm programlarda boş görünüyor** (Nautilus, yazi, superfile, `ls`). Hizmet bağlı değil. Genellikle yapılandırılmamıştır (durum “Google istemcisi ayarlanmadı” gösterir ya da `~/.config/argvus/connect/config.toml` yoktur) veya oturum açılmamıştır. `argvus-connect status` komutunu çalıştırın. `argvus-connect configure --credentials-file <dosya>` ile istemciyi yapılandırın, ardından `argvus-connect login` komutunu çalıştırın. yazi ve superfile gibi terminal dosya yöneticileri klasörle diğer dizinlerdeki gibi çalışır.
- **Kopyalarken ya da kaydederken “No space left on device”.** Google Drive depolama alanı dolu. Google Drive’da yer açın ya da çöp kutusunu boşaltın, ardından dosyayı yeniden kopyalayın.
- **Yazarken “Permission denied”.** Oturum açma artık değişikliklere izin vermiyor. `argvus-connect login` komutunu yeniden çalıştırın.
- **Google oturum açarken her izin için bir onay kutusu gösterir.** ARGVUS Connect’in Google Drive dosyalarınızı görmesine, düzenlemesine, oluşturmasına ve silmesine izin veren kutuyu işaretleyin. Aksi halde **Erişim** **Salt okunur** olarak kalır. İşaretledikten sonra `argvus-connect login` komutunu yeniden çalıştırın.
- **“A change in the folder did not reach Google Drive: …” (Klasördeki bir değişiklik Google Drive’a ulaşmadı).** Google Drive, klasörde yapılan bir değişikliği reddetti. Mesajda neden yazar. Nedeni giderin ve değişikliği yeniden yapın.
- **Klasör kaldırırken “Directory not empty”.** Yalnızca boş klasörler kaldırılabilir. Önce içindeki dosyaları silin.
- **Bağlantıyı keserken “Files … are still open” (Hâlâ açık dosyalar var) ya da “Device or resource busy”.** Bir program klasördeki bir dosyayı kullanıyor. Onu kapatıp yeniden bağlantıyı kesin.
- **Bağlarken “is not empty”.** Bağlama noktasında zaten dosyalar var. Klasörü taşıyın ya da boşaltın, ya da `mount.path` değerini başka bir dizine ayarlayın.
- **“Google Drive cannot be reached” (Google Drive’a ulaşılamıyor).** Ağ bağlantısını denetleyin, ardından `argvus-connect sync` çalıştırın.
- **“The cache cannot be used” (Önbellek kullanılamıyor).** `argvus-connect clear-cache` çalıştırın. Sorun sürerse `$XDG_CACHE_HOME/argvus/connect` içindeki boş disk alanını denetleyin.
- **Hizmet günlükleri.** `journalctl --user -u argvus-connect.service` çalıştırın.
