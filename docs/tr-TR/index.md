---
title: ARGVUS Connect
description: Linux masaüstünde Google Drive, FUSE üzerinden salt okunur bir klasör olarak bağlanır.
---

# ARGVUS Connect

ARGVUS Connect, Google Drive’ınızı Linux masaüstünde bir klasör olarak gösterir. Klasör FUSE3 ile bağlanır ve salt okunurdur: dosyaları açabilir, okuyabilir ve kopyalayabilirsiniz, ancak içine yazmaya çalışmak `Read-only file system` hatasıyla başarısız olur. Bu sürümde dosya yükleme ve iki yönlü senkronizasyon yoktur.

ARGVUS Connect bağımsız ve isteğe bağlı bir projedir. ARGVUS masaüstü gerektirmez, ama onunla birlikte çalışır: `argvus` kuruluysa `argvus connect` komutu onu başlatır ve ARGVUS’un temasını ve dilini izler.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Sınırlamalar

- Klasör salt okunurdur. Yükleme, düzenleme, silme ve yeni klasör oluşturma desteklenmez.
- Google Fotoğraflar desteklenmez. 31 Mart 2025’ten itibaren Google Photos Library API yalnızca uygulamanın kendi oluşturduğu medyaya erişim verir; bu yüzden tüm fotoğraf kitaplığı bağlanamaz.
- Google Dokümanlar, E-Tablolar ve Slaytlar tarayıcıda açılan bağlantı dosyaları olarak görünür (aşağıdaki klasör bölümüne bakın).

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
4. **Data Access** > **Add or remove scopes** bölümüne gidin, `https://www.googleapis.com/auth/drive.readonly` kapsamını ekleyin (Google Drive API, `.../auth/drive.readonly` olarak listelenir), ardından **Update** ve **Save** seçin. Bu kısıtlı bir kapsamdır: ARGVUS Connect yalnızca dosyaları okur.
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

## Klasör

- Varsayılan bağlama noktası `~/Google Drive` konumudur. Başka bir mutlak yol kullanmak için yapılandırmada `mount.path` değerini ayarlayın. Klasör yoksa oluşturulur. Boş olmayan bir dizin reddedilir, çünkü içindeki dosyalar gizlenirdi.
- Klasöre yazmaya çalışmak `Read-only file system` hatasıyla başarısız olur.
- Google Dokümanlar, E-Tablolar, Slaytlar ve diğer yerel Google dosyaları `.desktop` bağlantı dosyaları olarak görünür, örneğin `Plan.desktop`. Birini açmak belgeyi tarayıcıda açar. Web bağlantısı olmayan yerel dosyalar ve çöp kutusundaki dosyalar gösterilmez.
- Dosya adındaki `/` karakteri `／` (tam genişlikli eğik çizgi) olarak gösterilir. Aynı klasördeki iki öğe aynı adı taşıyorsa ikincisine bir numara verilir: `rapor (2).pdf`, ya da klasörler ve uzantısız adlar için `Photos (2)`. Numaralar yeniden başlatmadan sonra da aynı kalır.
- Google Drive’daki değişiklikler varsayılan olarak 60 saniyede bir denetlenir. Pencerede ya da terminal arayüzünde **Check for changes**, ya da `argvus-connect sync`, denetimi hemen yapar.

## Arayüzler

| Komut | Sonuç |
|---|---|
| `argvus-connect` | Ekran varsa GTK penceresini açar. Yoksa terminal arayüzünü açar. |
| `argvus-connect --gui` | GTK penceresini açar. Pencere, ARGVUS Kontrol Merkezi'nin boyutu olan `1380 × 840` ile açılır; ARGVUS'ta yüzer ve ekranın ortasında durur. |
| `argvus-connect --tui` | Terminal arayüzünü açar. Bir terminalin dışından başlatılırsa ve ARGVUS kuruluysa `argvus tui-terminal` aracılığıyla bir terminal penceresi açar. |
| `argvus-connect status [--json]` | Hesabı, bağlamayı, güncellemeleri ve önbelleği gösterir. `--json` durumu JSON olarak yazdırır. |
| `argvus-connect configure` | Google istemcisini ayarlar (`--client-id` ile `--client-secret`, ya da `--credentials-file`). |
| `argvus-connect login` | Google Drive’da oturum açar ve sonucu bekler. |
| `argvus-connect logout` | Oturumu kapatır. |
| `argvus-connect mount`, `unmount` | Klasörü bağlar veya bağlantısını keser. |
| `argvus-connect sync` | Google Drive’daki değişiklikleri hemen denetler. |
| `argvus-connect clear-cache` | İndirilen dosya bloklarını siler. |

`--gui` ve `--tui` birlikte kullanılamaz. Aynı komutlar, aynı argümanlarla `argvus connect` olarak da kullanılabilir; örneğin `argvus connect --tui` veya `argvus connect sync`.

Pencere ve terminal arayüzü aynı durumu gösterir ve aynı işlemleri sunar.

## Oturumla birlikte başlatma

Pencere ve terminal arayüzü **Start with the session** seçeneğini sunar; bu seçenek `argvus-connect.service` systemd kullanıcı birimini etkinleştirir. Etkinken klasör oturum açıldığında bağlanır. **Do not start with the session** birimi devre dışı bırakır. Etkin değilken arka plan hizmeti, bir arayüz ya da komut ona ihtiyaç duyduğunda başlar.

## Oturumu kapatma, bağlantıyı kesme ve önbellek

- **Sign out** klasörün bağlantısını keser, anahtarlıktaki kayıtlı oturum açma bilgisini siler ve önbelleği ile dizin anlık görüntüsünü temizler. ARGVUS Connect, yetkilendirmeyi iptal etmesi için Google’a istekte bulunmaz.
- **Unmount** klasörü dosya yöneticisinden kaldırır. Dosyalar Google Drive’da kalır. Klasördeki bir dosya açıksa klasör hemen ayrılır ve açık dosya kapanana kadar okunmaya devam eder. Klasör hâlâ yerinde duruyorsa bağlantı kesme, dosyaların hâlâ açık olduğunu bildirir: bunları kapatıp yeniden bağlantıyı kesin.
- **Clear cache** indirilmiş kopyaları siler. Açıldıklarında yeniden indirilirler.

Önbellek ve dizin anlık görüntüsü `$XDG_CACHE_HOME/argvus/connect` konumunda tutulur (varsayılan `~/.cache/argvus/connect`). Önbellek en fazla `cache.limit_mib` MiB dosya bloğu tutar.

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
| `cache.limit_mib` | `2048` | İndirilen dosya blokları için disk alanı, MiB cinsinden. En az 64. |
| `sync.poll_interval_seconds` | `60` | Uzak değişiklik denetimleri arasındaki saniye. En az 15. |

Yenileme jetonu bu dosyada değildir. GNOME Keyring gibi bir Secret Service anahtarlığında saklanır.

## Sorun giderme

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). Tarayıcıda seçilen Google hesabı test kullanıcısı değil. Bu hesabı **Audience** > **Test users** altına ekleyin ya da uygulamayı yayımlayın, ardından `argvus-connect login` komutunu yeniden çalıştırın.
- **Her hafta oturum kapanıyor.** Uygulama **Testing** durumunda ve Google oturumu 7 gün sonra geçersiz kılıyor. `argvus-connect login` ile yeniden oturum açın ya da uygulamayı yayımlayın (**Audience** > **Publish app**).
- **“Google hasn’t verified this app” uyarısı.** Kendi oluşturduğunuz bir uygulama için beklenen bir durumdur, In production modunda da. **Advanced** seçin ve kendi kullanımınız için devam edin.
- **“No keyring service is running” (Çalışan anahtarlık hizmeti yok).** `gnome-keyring` ya da başka bir Secret Service sağlayıcısını kurup başlatın, sonra yeniden oturum açın. Anahtarlık kilitliyse (“Anahtarlık kilitli”), kilidini açıp yeniden deneyin.
- **“Files … are still open” (Hâlâ açık dosyalar var) ya da bağlantıyı keserken “Device or resource busy”.** Bir program klasördeki bir dosyayı kullanıyor. Onu kapatıp yeniden bağlantıyı kesin.
- **Bağlarken “is not empty”.** Bağlama noktasında zaten dosyalar var. Klasörü taşıyın ya da boşaltın, ya da `mount.path` değerini başka bir dizine ayarlayın.
- **“Google Drive cannot be reached” (Google Drive’a ulaşılamıyor).** Ağ bağlantısını denetleyin, ardından `argvus-connect sync` çalıştırın.
- **“The cache cannot be used” (Önbellek kullanılamıyor).** `argvus-connect clear-cache` çalıştırın. Sorun sürerse `$XDG_CACHE_HOME/argvus/connect` içindeki boş disk alanını denetleyin.
- **Hizmet günlükleri.** `journalctl --user -u argvus-connect.service` çalıştırın.
