---
title: ARGVUS Connect
description: Linux डेस्कटॉप पर Google Drive, FUSE के जरिए केवल-पढ़ने योग्य फ़ोल्डर के रूप में माउंट।
---

# ARGVUS Connect

ARGVUS Connect आपके Google Drive को Linux डेस्कटॉप पर एक फ़ोल्डर के रूप में दिखाता है। यह फ़ोल्डर FUSE3 से माउंट होता है और केवल-पढ़ने योग्य है: आप इसकी फ़ाइलें खोल, पढ़ और कॉपी कर सकते हैं, लेकिन इसमें लिखने पर `Read-only file system` त्रुटि आती है। इस संस्करण में फ़ाइल अपलोड और दो-तरफ़ा सिंक शामिल नहीं हैं।

ARGVUS Connect एक स्वतंत्र और वैकल्पिक परियोजना है। इसे ARGVUS डेस्कटॉप की ज़रूरत नहीं है, लेकिन यह उसके साथ अच्छी तरह काम करता है: जब `argvus` इंस्टॉल हो, तो `argvus connect` इसे शुरू करता है और यह ARGVUS की थीम और भाषा का पालन करता है।

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## सीमाएँ

- फ़ोल्डर केवल-पढ़ने योग्य है। अपलोड, संपादन, हटाना और नए फ़ोल्डर समर्थित नहीं हैं।
- Google Photos समर्थित नहीं है। 31 मार्च 2025 से Google Photos Library API केवल उसी मीडिया तक पहुँच देता है जो ऐप ने स्वयं बनाया हो, इसलिए पूरी फ़ोटो लाइब्रेरी माउंट नहीं की जा सकती।
- Google Docs, Sheets और Slides लिंक फ़ाइलों के रूप में दिखते हैं जो ब्राउज़र में खुलती हैं (नीचे फ़ोल्डर वाला भाग देखें)।

## पैकेज

| पैकेज | आवश्यक | क्या प्रदान करता है |
|---|---|---|
| `argvus-connect` | हाँ | `argvus-connect` कमांड, विंडो, टर्मिनल इंटरफ़ेस, बैकग्राउंड सेवा और डेस्कटॉप एंट्री। यह `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` और `glibc` पर निर्भर है। ARGVUS डेस्कटॉप की ज़रूरत नहीं। |
| `argvus` | वैकल्पिक | `argvus connect` कमांड, और ARGVUS की थीम व भाषा। |
| `gnome-keyring` | वैकल्पिक, अनुशंसित | Google साइन-इन सहेजता है। कोई भी Secret Service प्रदाता चलेगा। |

```bash
sudo pacman -S argvus-connect
```

जब `argvus-connect` इंस्टॉल नहीं होता, तब `argvus connect` रुक जाता है और इंस्टॉल कमांड दिखाता है।

## Google क्लाइंट सेट करना

ARGVUS Connect के साथ कोई Google क्लाइंट नहीं आता। हर उपयोगकर्ता अपने Google Cloud प्रोजेक्ट में **Google Auth Platform** के जरिए OAuth क्लाइंट बनाता है। Google Auth Platform में किए गए बदलाव लागू होने में कुछ मिनट लग सकते हैं।

1. [Google Cloud कंसोल](https://console.cloud.google.com/) खोलें और एक प्रोजेक्ट बनाएँ, या पेज के ऊपर प्रोजेक्ट चयनकर्ता में कोई मौजूदा प्रोजेक्ट चुनें।
2. Google Drive API सक्षम करें: **APIs & Services** > **Library** पर जाएँ, **Google Drive API** खोजें, फिर **Enable** चुनें।
3. **Google Auth Platform** खोलें। अगर प्रोजेक्ट में अभी तक कोई कॉन्फ़िगरेशन नहीं है, तो **Get started** चुनें और भरें:
   - **App information**: ऐप का नाम (जैसे "ARGVUS Connect") और आपका सपोर्ट ईमेल;
   - **Audience**: **External**;
   - **Contact information**: आपका ईमेल।

   उपयोगकर्ता डेटा नीति स्वीकार करें और **Create** चुनें।
4. **Data Access** > **Add or remove scopes** पर जाएँ, `https://www.googleapis.com/auth/drive.readonly` जोड़ें (यह Google Drive API, `.../auth/drive.readonly` के रूप में दिखता है), फिर **Update** और **Save** चुनें। यह एक प्रतिबंधित स्कोप है। ARGVUS Connect केवल फ़ाइलें पढ़ता है।
5. **Audience** में चुनें कि ऐप कैसे प्रकाशित होगा। दो विकल्प हैं:
   - **Testing** (डिफ़ॉल्ट): **Test users** के अंतर्गत **Add users** चुनें और वह सटीक Google खाता जोड़ें जिससे आप साइन इन करेंगे। केवल सूचीबद्ध खाते साइन इन कर सकते हैं। Google Testing वाले ऐप्स का साइन-इन 7 दिन बाद समाप्त कर देता है, इसलिए आपको हर हफ़्ते फिर से साइन इन करना होगा।
   - **In production**: **Publish app** चुनें। टेस्ट उपयोगकर्ताओं की ज़रूरत नहीं है, और साइन-इन हर हफ़्ते समाप्त नहीं होता। चूँकि Google ने ऐप को सत्यापित नहीं किया है, इसलिए ब्राउज़र में "Google hasn't verified this app" दिखता है: **Advanced** चुनें, ऐप पर जाएँ और पहुँच की अनुमति दें। अपने उपयोग के लिए सत्यापन की ज़रूरत नहीं है।
6. **Clients** > **Create client** पर जाएँ, **Application type** को **Desktop app** चुनें, कोई भी नाम डालें और **Create** चुनें। क्लाइंट की JSON फ़ाइल डाउनलोड करें; डायलॉग के डाउनलोड बटन से, या बाद में क्लाइंट सूची से।
7. क्लाइंट को इनमें से किसी एक तरीके से ARGVUS Connect को दें:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

विंडो में **Google क्लाइंट सेट करें** और फिर **क्लाइंट फ़ाइल आयात करें** का उपयोग करें, या क्लाइंट ID और सीक्रेट पेस्ट करें। क्लाइंट बदलने पर आप साइन आउट हो जाते हैं, क्योंकि साइन-इन उसी क्लाइंट का होता है जिसने उसे जारी किया था। फिर अगले अनुभाग में बताए अनुसार `argvus-connect login` से साइन इन करें।

## साइन इन और माउंट

```bash
argvus-connect login
```

यह कमांड साइन-इन पता दिखाता है और डिस्प्ले उपलब्ध होने पर उसे ब्राउज़र में खोलता है। साइन-इन `127.0.0.1` पर चलने वाले पेज पर पूरा होता है। कमांड परिणाम का इंतज़ार करती है। जो साइन-इन पूरा नहीं होता, वह पाँच मिनट बाद अपने-आप रुक जाता है।

सफल साइन-इन के बाद, `mount.automount` सक्रिय होने पर (जो डिफ़ॉल्ट है) Google Drive `~/Google Drive` पर माउंट हो जाता है। आप मैन्युअल रूप से भी माउंट और अनमाउंट कर सकते हैं:

```bash
argvus-connect mount
argvus-connect unmount
```

## फ़ोल्डर

- डिफ़ॉल्ट माउंट पॉइंट `~/Google Drive` है। किसी दूसरे एब्सोल्यूट पाथ के लिए कॉन्फ़िगरेशन में `mount.path` सेट करें। फ़ोल्डर न होने पर बनाया जाता है। जो डायरेक्टरी खाली नहीं है, उसे मना कर दिया जाता है, क्योंकि उसकी फ़ाइलें छिप जातीं।
- फ़ोल्डर में लिखने पर `Read-only file system` त्रुटि आती है।
- Google Docs, Sheets, Slides और अन्य मूल Google फ़ाइलें `.desktop` लिंक फ़ाइलों के रूप में दिखती हैं, जैसे `Plan.desktop`। किसी एक को खोलने पर दस्तावेज़ ब्राउज़र में खुलता है। वेब लिंक के बिना मूल फ़ाइलें और ट्रैश में पड़ी फ़ाइलें नहीं दिखाई जातीं।
- फ़ाइल के नाम में `/` को `／` (फुल-विड्थ स्लैश) के रूप में दिखाया जाता है। जब एक ही फ़ोल्डर में दो प्रविष्टियों का नाम एक हो, तो दूसरी को एक संख्या मिलती है: `रिपोर्ट (2).pdf`, या फ़ोल्डर या बिना एक्सटेंशन वाले नाम के लिए `Photos (2)`। ये संख्याएँ पुनः आरंभ के बाद भी वही रहती हैं।
- Google Drive के बदलाव डिफ़ॉल्ट रूप से हर 60 सेकंड में जाँचे जाते हैं। विंडो या टर्मिनल इंटरफ़ेस में **Check for changes**, या `argvus-connect sync`, अभी जाँच करता है।

## इंटरफ़ेस

| कमांड | परिणाम |
|---|---|
| `argvus-connect` | डिस्प्ले उपलब्ध होने पर GTK विंडो खोलती है। नहीं तो टर्मिनल इंटरफ़ेस खोलती है। |
| `argvus-connect --gui` | GTK विंडो खोलती है। विंडो `1380 × 840` आकार में खुलती है, जो ARGVUS Control Center का आकार है; ARGVUS में यह स्क्रीन के बीच में तैरती हुई रहती है। |
| `argvus-connect --tui` | टर्मिनल इंटरफ़ेस खोलती है। टर्मिनल के बाहर शुरू होने पर, ARGVUS इंस्टॉल होने की स्थिति में, `argvus tui-terminal` के जरिए एक टर्मिनल खोलती है। |
| `argvus-connect status [--json]` | खाता, माउंट, अपडेट और कैश दिखाती है। `--json` स्थिति को JSON में प्रिंट करता है। |
| `argvus-connect configure` | Google क्लाइंट सेट करती है (`--client-id` के साथ `--client-secret`, या `--credentials-file`)। |
| `argvus-connect login` | Google Drive में साइन इन करती है और परिणाम का इंतज़ार करती है। |
| `argvus-connect logout` | साइन आउट करती है। |
| `argvus-connect mount`, `unmount` | फ़ोल्डर माउंट या अनमाउंट करती है। |
| `argvus-connect sync` | Google Drive में बदलाव अभी जाँचती है। |
| `argvus-connect clear-cache` | डाउनलोड किए गए फ़ाइल ब्लॉक हटाती है। |

`--gui` और `--tui` एक साथ नहीं दिए जा सकते। वही कमांड उन्हीं तर्कों के साथ `argvus connect` के रूप में भी उपलब्ध हैं, जैसे `argvus connect --tui` या `argvus connect sync`।

विंडो और टर्मिनल इंटरफ़ेस एक ही स्थिति दिखाते हैं और एक ही क्रियाएँ देते हैं।

## सत्र के साथ शुरू करना

विंडो और टर्मिनल इंटरफ़ेस **Start with the session** देते हैं, जो systemd उपयोगकर्ता यूनिट `argvus-connect.service` सक्षम करता है। इसके सक्रिय होने पर लॉगिन के समय फ़ोल्डर माउंट हो जाता है। **Do not start with the session** यूनिट को अक्षम करता है। इसके बिना, जब कोई इंटरफ़ेस या कमांड इसकी ज़रूरत समझता है, तभी बैकग्राउंड सेवा शुरू होती है।

## साइन आउट, अनमाउंट और कैश

- **Sign out** फ़ोल्डर को अनमाउंट करता है, कीरिंग से सहेजा हुआ साइन-इन हटाता है, और कैश तथा इंडेक्स स्नैपशॉट साफ़ करता है। ARGVUS Connect अधिकृति रद्द करने के लिए Google को नहीं कहता।
- **Unmount** फ़ाइल प्रबंधक से फ़ोल्डर हटाता है। फ़ाइलें Google Drive में ही रहती हैं। यदि फ़ोल्डर की कोई फ़ाइल खुली है, तो फ़ोल्डर तुरंत अलग हो जाता है और खुली फ़ाइल तब तक पढ़ी जाती रहती है जब तक वह बंद न हो। यदि फ़ोल्डर अपनी जगह पर है, तो अनमाउंट बताता है कि फ़ाइलें अभी खुली हैं: उन्हें बंद करें और फिर से अनमाउंट करें।
- **Clear cache** डाउनलोड की गई प्रतियाँ हटाता है। खोले जाने पर वे फिर से डाउनलोड होती हैं।

कैश और इंडेक्स स्नैपशॉट `$XDG_CACHE_HOME/argvus/connect` में रहते हैं (डिफ़ॉल्ट `~/.cache/argvus/connect`)। कैश में `cache.limit_mib` MiB तक फ़ाइल ब्लॉक रखे जाते हैं।

## कॉन्फ़िगरेशन

कॉन्फ़िगरेशन फ़ाइल `$XDG_CONFIG_HOME/argvus/connect/config.toml` है (डिफ़ॉल्ट `~/.config/argvus/connect/config.toml`)। यह निजी है (मोड 0600), क्योंकि इसमें आपका OAuth क्लाइंट है। इसे बैकग्राउंड सेवा लिखती है; विंडो, टर्मिनल इंटरफ़ेस और कमांड लाइन सेवा के जरिए कॉन्फ़िगरेशन बदलते हैं।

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

| कुंजी | डिफ़ॉल्ट | अर्थ |
|---|---|---|
| `google.client_id`, `google.client_secret` | खाली | आपका OAuth क्लाइंट (Desktop app)। |
| `mount.path` | `~/Google Drive` | माउंट पॉइंट। एब्सोल्यूट पाथ होना चाहिए। |
| `mount.automount` | `true` | सेवा के साइन-इन खाते के साथ शुरू होने पर ड्राइव माउंट करता है। |
| `cache.limit_mib` | `2048` | डाउनलोड किए गए फ़ाइल ब्लॉक के लिए डिस्क स्थान, MiB में। न्यूनतम 64। |
| `sync.poll_interval_seconds` | `60` | दूरस्थ बदलावों की जाँच के बीच सेकंड। न्यूनतम 15। |

रीफ़्रेश टोकन इस फ़ाइल में नहीं है। यह Secret Service कीरिंग में रहता है, जैसे GNOME Keyring।

## समस्या निवारण

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). ब्राउज़र में चुना गया Google खाता टेस्ट उपयोगकर्ता नहीं है। इसे **Audience** > **Test users** के अंतर्गत जोड़ें, या ऐप प्रकाशित करें, फिर `argvus-connect login` दोबारा चलाएँ।
- **हर हफ़्ते साइन आउट।** ऐप **Testing** स्थिति में है, और Google 7 दिन बाद साइन-इन समाप्त करता है। `argvus-connect login` से फिर साइन इन करें, या ऐप प्रकाशित (**Audience** > **Publish app**) करें।
- **"Google hasn't verified this app".** अपने खुद बनाए ऐप के लिए यह अपेक्षित है, प्रोडक्शन में भी। **Advanced** चुनें और फिर अपने उपयोग के लिए आगे बढ़ें।
- **"No keyring service is running" (कोई कीरिंग सेवा नहीं चल रही)।** `gnome-keyring` या कोई अन्य Secret Service प्रदाता इंस्टॉल और शुरू करें, फिर साइन इन करें। अगर कीरिंग लॉक है ("कीरिंग लॉक है"), तो उसे अनलॉक करके फिर कोशिश करें।
- **"Files … are still open" (फ़ाइलें अभी खुली हैं), या अनमाउंट के समय "Device or resource busy"।** कोई प्रोग्राम फ़ोल्डर की एक फ़ाइल उपयोग कर रहा है। उसे बंद करें और फिर अनमाउंट करें।
- **माउंट के समय "is not empty"।** माउंट पॉइंट में पहले से फ़ाइलें हैं। उस फ़ोल्डर को हटाएँ या खाली करें, या `mount.path` किसी और डायरेक्टरी पर सेट करें।
- **"Google Drive cannot be reached" (Google Drive तक नहीं पहुँचा जा सकता)।** नेटवर्क कनेक्शन जाँचें, फिर `argvus-connect sync` चलाएँ।
- **"The cache cannot be used" (कैश का उपयोग नहीं हो सकता)।** `argvus-connect clear-cache` चलाएँ। समस्या बनी रहे तो `$XDG_CACHE_HOME/argvus/connect` में खाली डिस्क स्थान जाँचें।
- **सेवा के लॉग।** `journalctl --user -u argvus-connect.service` चलाएँ।
