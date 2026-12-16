---
title: ARGVUS Connect
description: Linux ڈیسک ٹاپ پر Google Drive، FUSE کے ذریعے صرف پڑھنے والے فولڈر کے طور پر ماؤنٹ۔
---

# ARGVUS Connect

ARGVUS Connect آپ کے Google Drive کو Linux ڈیسک ٹاپ پر ایک فولڈر کے طور پر دکھاتا ہے۔ یہ فولڈر FUSE3 سے ماؤنٹ ہوتا ہے اور صرف پڑھنے کے لیے ہے: آپ اس کی فائلیں کھول، پڑھ اور کاپی کر سکتے ہیں، لیکن اس میں لکھنے کی کوشش `Read-only file system` کے ساتھ ناکام ہوتی ہے۔ اس ورژن میں فائل اپ لوڈ اور دو طرفہ ہم آہنگی شامل نہیں ہے۔

ARGVUS Connect ایک آزاد اور اختیاری منصوبہ ہے۔ اسے ARGVUS ڈیسک ٹاپ کی ضرورت نہیں، لیکن یہ اس کے ساتھ اچھی طرح کام کرتا ہے: جب `argvus` انسٹال ہو تو `argvus connect` اسے شروع کرتا ہے، اور یہ ARGVUS کی تھیم اور زبان کی پیروی کرتا ہے۔

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## حدود

- فولڈر صرف پڑھنے کے لیے ہے۔ اپ لوڈ، ترمیم، حذف اور نئے فولڈر سپورٹ نہیں ہیں۔
- Google Photos سپورٹ نہیں ہے۔ 31 مارچ 2025 سے Google Photos Library API صرف ان میڈیا تک رسائی دیتا ہے جو ایپ نے خود بنایا ہو، اس لیے پوری فوٹو لائبریری ماؤنٹ نہیں ہو سکتی۔
- Google Docs، Sheets اور Slides ایسی لنک فائلوں کے طور پر ظاہر ہوتی ہیں جو براؤزر میں کھلتی ہیں (نیچے فولڈر والا حصہ دیکھیں)۔

## پیکیج

| پیکیج | ضروری | کیا فراہم کرتا ہے |
|---|---|---|
| `argvus-connect` | ہاں | `argvus-connect` کمانڈ، ونڈو، ٹرمینل انٹرفیس، پس منظر کی سروس اور ڈیسک ٹاپ انٹری۔ یہ `dbus`، `fuse3`، `gtk4`، `glib2`، `hicolor-icon-theme`، `xdg-utils`، `gcc-libs` اور `glibc` پر انحصار کرتا ہے۔ ARGVUS ڈیسک ٹاپ کی ضرورت نہیں۔ |
| `argvus` | اختیاری | `argvus connect` کمانڈ، اور ARGVUS کی تھیم اور زبان۔ |
| `gnome-keyring` | اختیاری، تجویز کردہ | Google سائن ان محفوظ کرتا ہے۔ کوئی بھی Secret Service فراہم کنندہ کام کرتا ہے۔ |

```bash
sudo pacman -S argvus-connect
```

جب `argvus-connect` انسٹال نہ ہو تو `argvus connect` رک جاتا ہے اور انسٹالیشن کمانڈ دکھاتا ہے۔

## Google کلائنٹ سیٹ اپ کرنا

ARGVUS Connect کے ساتھ کوئی Google کلائنٹ نہیں آتا۔ ہر صارف اپنے Google Cloud پروجیکٹ میں **Google Auth Platform** کے ذریعے OAuth کلائنٹ بناتا ہے۔ Google Auth Platform میں تبدیلیاں لاگو ہونے میں چند منٹ لگ سکتے ہیں۔

1. [Google Cloud کنسول](https://console.cloud.google.com/) کھولیں اور ایک پروجیکٹ بنائیں، یا صفحے کے اوپر پروجیکٹ منتخب کنندہ میں کوئی موجودہ پروجیکٹ چنیں۔
2. Google Drive API فعال کریں: **APIs & Services** > **Library** پر جائیں، **Google Drive API** تلاش کریں، پھر **Enable** منتخب کریں۔
3. **Google Auth Platform** کھولیں۔ اگر پروجیکٹ کی ابھی کوئی ترتیب نہیں ہے تو **Get started** منتخب کریں اور بھریں:
   - **App information**: ایپ کا نام (مثلاً "ARGVUS Connect") اور آپ کا سپورٹ ای میل؛
   - **Audience**: **External**؛
   - **Contact information**: آپ کا ای میل۔

   صارف ڈیٹا پالیسی قبول کریں اور **Create** منتخب کریں۔
4. **Data Access** > **Add or remove scopes** پر جائیں، `https://www.googleapis.com/auth/drive.readonly` شامل کریں (یہ Google Drive API، `.../auth/drive.readonly` کے طور پر دکھائی دیتا ہے)، پھر **Update** اور **Save** منتخب کریں۔ یہ ایک محدود اسکوپ ہے۔ ARGVUS Connect صرف فائلیں پڑھتا ہے۔
5. **Audience** میں منتخب کریں کہ ایپ کیسے شائع ہوگی۔ دو اختیارات ہیں:
   - **Testing** (ڈیفالٹ): **Test users** کے تحت **Add users** منتخب کریں اور وہ درست Google اکاؤنٹ شامل کریں جس سے آپ سائن ان کریں گے۔ صرف فہرست میں شامل اکاؤنٹ ہی سائن ان کر سکتے ہیں۔ Google Testing میں موجود ایپس کا سائن ان 7 دن بعد ختم کر دیتا ہے، اس لیے آپ کو ہر ہفتے دوبارہ سائن ان کرنا ہوگا۔
   - **In production**: **Publish app** منتخب کریں۔ ٹیسٹ صارفین کی ضرورت نہیں، اور سائن ان ہر ہفتے ختم نہیں ہوتا۔ چونکہ Google نے ایپ کی تصدیق نہیں کی، اس لیے براؤزر میں "Google hasn't verified this app" دکھائی دیتا ہے: **Advanced** منتخب کریں، ایپ پر جائیں اور رسائی کی اجازت دیں۔ اپنے ذاتی استعمال کے لیے تصدیق ضروری نہیں۔
6. **Clients** > **Create client** پر جائیں، **Application type** کو **Desktop app** پر سیٹ کریں، کوئی بھی نام درج کریں اور **Create** منتخب کریں۔ کلائنٹ کی JSON فائل ڈائیلاگ کے ڈاؤنلوڈ بٹن سے، یا بعد میں کلائنٹ کی فہرست سے ڈاؤن لوڈ کریں۔
7. کلائنٹ کو ARGVUS Connect کو ان میں سے کسی ایک طریقے سے دیں:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

ونڈو میں **Google کلائنٹ سیٹ کریں** اور پھر **کلائنٹ فائل درآمد کریں** استعمال کریں، یا کلائنٹ ID اور سیکرٹ پیسٹ کریں۔ کلائنٹ بدلنے سے آپ سائن آؤٹ ہو جاتے ہیں، کیونکہ سائن ان اس کلائنٹ کا ہوتا ہے جس نے اسے جاری کیا تھا۔ اس کے بعد اگلے حصے میں بیان کے مطابق `argvus-connect login` سے سائن ان کریں۔

## سائن ان اور ماؤنٹ

```bash
argvus-connect login
```

کمانڈ سائن ان کا پتہ دکھاتی ہے اور ڈسپلے دستیاب ہونے پر اسے براؤزر میں کھولتی ہے۔ سائن ان `127.0.0.1` پر پیش کیے گئے صفحے پر مکمل ہوتا ہے۔ کمانڈ نتیجے کا انتظار کرتی ہے۔ جو سائن ان مکمل نہ ہو وہ پانچ منٹ بعد خود بخود رک جاتا ہے۔

کامیاب سائن ان کے بعد، اگر `mount.automount` فعال ہو (جو ڈیفالٹ ہے) تو Google Drive `~/Google Drive` پر ماؤنٹ ہو جاتا ہے۔ آپ خود بھی ماؤنٹ اور ان ماؤنٹ کر سکتے ہیں:

```bash
argvus-connect mount
argvus-connect unmount
```

## فولڈر

- ڈیفالٹ ماؤنٹ پوائنٹ `~/Google Drive` ہے۔ کسی دوسرے مطلق راستے کے لیے کنفیگریشن میں `mount.path` سیٹ کریں۔ فولڈر موجود نہ ہو تو بنایا جاتا ہے۔ جو ڈائریکٹری خالی نہ ہو اسے قبول نہیں کیا جاتا، کیونکہ اس کی فائلیں چھپ جاتیں۔
- فولڈر میں لکھنے کی کوشش `Read-only file system` کے ساتھ ناکام ہوتی ہے۔
- Google Docs، Sheets، Slides اور دیگر مقامی Google فائلیں `.desktop` لنک فائلوں کے طور پر ظاہر ہوتی ہیں، مثلاً `Plan.desktop`۔ کسی ایک کو کھولنے پر دستاویز براؤزر میں کھلتی ہے۔ ویب لنک کے بغیر مقامی فائلیں اور ردی کی ٹوکری کی فائلیں نہیں دکھائی جاتیں۔
- فائل کے نام میں `/` کو `／` (مکمل چوڑائی کا سلیش) کے طور پر دکھایا جاتا ہے۔ جب ایک ہی فولڈر کی دو اندراجات کا نام ایک ہو تو دوسری کو نمبر ملتا ہے: `رپورٹ (2).pdf`، یا فولڈر یا بغیر توسیع کے نام کے لیے `Photos (2)`۔ دوبارہ شروع ہونے کے بعد بھی نمبر وہی رہتے ہیں۔
- Google Drive کی تبدیلیاں ڈیفالٹ طور پر ہر 60 سیکنڈ میں چیک ہوتی ہیں۔ ونڈو یا ٹرمینل انٹرفیس میں **Check for changes**، یا `argvus-connect sync`، ابھی چیک کرتا ہے۔

## انٹرفیسز

| کمانڈ | نتیجہ |
|---|---|
| `argvus-connect` | ڈسپلے دستیاب ہو تو GTK ونڈو کھولتا ہے۔ ورنہ ٹرمینل انٹرفیس کھولتا ہے۔ |
| `argvus-connect --gui` | GTK ونڈو کھولتا ہے۔ ونڈو `1380 × 840` کے سائز میں کھلتی ہے، جو ARGVUS Control Center کا سائز ہے؛ ARGVUS میں یہ اسکرین کے وسط میں تیرتی ہوئی ہوتی ہے۔ |
| `argvus-connect --tui` | ٹرمینل انٹرفیس کھولتا ہے۔ ٹرمینل کے باہر سے شروع ہو تو ARGVUS انسٹال ہونے کی صورت میں `argvus tui-terminal` کے ذریعے ٹرمینل ونڈو کھولتا ہے۔ |
| `argvus-connect status [--json]` | اکاؤنٹ، ماؤنٹ، اپ ڈیٹس اور کیش دکھاتا ہے۔ `--json` حالت کو JSON میں پرنٹ کرتا ہے۔ |
| `argvus-connect configure` | Google کلائنٹ سیٹ کرتا ہے (`--client-id` کے ساتھ `--client-secret`، یا `--credentials-file`)۔ |
| `argvus-connect login` | Google Drive میں سائن ان کرتا ہے اور نتیجے کا انتظار کرتا ہے۔ |
| `argvus-connect logout` | سائن آؤٹ کرتا ہے۔ |
| `argvus-connect mount`، `unmount` | فولڈر ماؤنٹ یا ان ماؤنٹ کرتا ہے۔ |
| `argvus-connect sync` | Google Drive کی تبدیلیاں ابھی چیک کرتا ہے۔ |
| `argvus-connect clear-cache` | ڈاؤن لوڈ شدہ فائل بلاکس ہٹاتا ہے۔ |

`--gui` اور `--tui` ایک ساتھ استعمال نہیں ہو سکتے۔ یہی کمانڈز انہی دلائل کے ساتھ `argvus connect` کے تحت بھی دستیاب ہیں، مثلاً `argvus connect --tui` یا `argvus connect sync`۔

ونڈو اور ٹرمینل انٹرفیس ایک ہی حالت دکھاتے ہیں اور ایک ہی عمل پیش کرتے ہیں۔

## سیشن کے ساتھ شروع کرنا

ونڈو اور ٹرمینل انٹرفیس **Start with the session** پیش کرتے ہیں، جو systemd صارف یونٹ `argvus-connect.service` فعال کرتا ہے۔ اس کے فعال ہونے پر لاگ ان کے وقت فولڈر ماؤنٹ ہو جاتا ہے۔ **Do not start with the session** یونٹ کو غیر فعال کرتا ہے۔ اس کے بغیر بھی، جب کوئی انٹرفیس یا کمانڈ اسے چاہے، پس منظر کی سروس شروع ہو جاتی ہے۔

## سائن آؤٹ، ان ماؤنٹ اور کیش

- **Sign out** فولڈر کو ان ماؤنٹ کرتا ہے، کی رنگ سے محفوظ سائن ان ہٹاتا ہے، اور کیش اور انڈیکس اسنیپ شاٹ صاف کرتا ہے۔ ARGVUS Connect اجازت منسوخ کرنے کے لیے Google سے درخواست نہیں کرتا۔
- **Unmount** فائل مینیجر سے فولڈر ہٹاتا ہے۔ فائلیں Google Drive میں ہی رہتی ہیں۔ اگر فولڈر کی کوئی فائل کھلی ہو تو فولڈر فوراً الگ ہو جاتا ہے اور کھلی فائل بند ہونے تک پڑھی جاتی رہتی ہے۔ اگر فولڈر ابھی اپنی جگہ پر ہو تو ان ماؤنٹ بتاتا ہے کہ فائلیں ابھی کھلی ہیں: انہیں بند کریں اور دوبارہ ان ماؤنٹ کریں۔
- **Clear cache** ڈاؤن لوڈ شدہ کاپیاں حذف کرتا ہے۔ کھولے جانے پر یہ دوبارہ ڈاؤن لوڈ ہو جاتی ہیں۔

کیش اور انڈیکس اسنیپ شاٹ `$XDG_CACHE_HOME/argvus/connect` میں رکھے جاتے ہیں (ڈیفالٹ `~/.cache/argvus/connect`)۔ کیش میں زیادہ سے زیادہ `cache.limit_mib` MiB فائل بلاکس رکھے جاتے ہیں۔

## کنفیگریشن

کنفیگریشن فائل `$XDG_CONFIG_HOME/argvus/connect/config.toml` ہے (ڈیفالٹ `~/.config/argvus/connect/config.toml`)۔ یہ نجی ہے (موڈ 0600)، کیونکہ اس میں آپ کا OAuth کلائنٹ ہے۔ اسے پس منظر کی سروس لکھتی ہے؛ ونڈو، ٹرمینل انٹرفیس اور کمانڈ لائن سروس کے ذریعے کنفیگریشن بدلتے ہیں۔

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

| کلید | ڈیفالٹ | مطلب |
|---|---|---|
| `google.client_id`، `google.client_secret` | خالی | آپ کا OAuth کلائنٹ (Desktop app)۔ |
| `mount.path` | `~/Google Drive` | ماؤنٹ پوائنٹ۔ مطلق راستہ ہونا چاہیے۔ |
| `mount.automount` | `true` | جب سروس سائن ان شدہ اکاؤنٹ کے ساتھ شروع ہو تو ڈرائیو ماؤنٹ کرتا ہے۔ |
| `cache.limit_mib` | `2048` | ڈاؤن لوڈ شدہ فائل بلاکس کے لیے ڈسک کی جگہ، MiB میں۔ کم از کم 64۔ |
| `sync.poll_interval_seconds` | `60` | دور دراز کی تبدیلیوں کی جانچ کے درمیان سیکنڈ۔ کم از کم 15۔ |

ریفریش ٹوکن اس فائل میں نہیں ہے۔ یہ Secret Service کی کی رنگ میں محفوظ ہوتا ہے، جیسے GNOME Keyring۔

## مسئلہ حل کرنا

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied)۔ براؤزر میں منتخب کیا گیا Google اکاؤنٹ ٹیسٹ صارف نہیں ہے۔ اسے **Audience** > **Test users** میں شامل کریں، یا ایپ شائع کریں، پھر `argvus-connect login` دوبارہ چلائیں۔
- **ہر ہفتے سائن آؤٹ۔** ایپ **Testing** حالت میں ہے، اور Google سائن ان 7 دن بعد ختم کر دیتا ہے۔ `argvus-connect login` سے دوبارہ سائن ان کریں، یا ایپ شائع کریں (**Audience** > **Publish app**)۔
- **"Google hasn't verified this app" کا انتباہ۔** اپنی بنائی ہوئی ایپ کے لیے یہ متوقع ہے، In production میں بھی۔ **Advanced** منتخب کریں، پھر ذاتی استعمال کے لیے آگے بڑھیں۔
- **"No keyring service is running" (کوئی کی رنگ سروس نہیں چل رہی)۔** `gnome-keyring` یا کوئی اور Secret Service فراہم کنندہ انسٹال اور شروع کریں، پھر دوبارہ سائن ان کریں۔ اگر کی رنگ مقفل ہو ("کی رنگ مقفل ہے")، تو اسے کھولیں اور دوبارہ کوشش کریں۔
- **"Files … are still open" (فائلیں ابھی کھلی ہیں)، یا ان ماؤنٹ کے وقت "Device or resource busy"۔** کوئی پروگرام فولڈر کی ایک فائل استعمال کر رہا ہے۔ اسے بند کر کے دوبارہ ان ماؤنٹ کریں۔
- **ماؤنٹ کے وقت "is not empty"۔** ماؤنٹ پوائنٹ میں پہلے سے فائلیں ہیں۔ اس فولڈر کو منتقل یا خالی کریں، یا `mount.path` کو کسی اور ڈائریکٹری پر سیٹ کریں۔
- **"Google Drive cannot be reached" (Google Drive تک رسائی نہیں)۔** نیٹ ورک کنکشن چیک کریں، پھر `argvus-connect sync` چلائیں۔
- **"The cache cannot be used" (کیش استعمال نہیں ہو سکتا)۔** `argvus-connect clear-cache` چلائیں۔ مسئلہ برقرار رہے تو `$XDG_CACHE_HOME/argvus/connect` میں خالی ڈسک جگہ چیک کریں۔
- **سروس کے لاگز۔** `journalctl --user -u argvus-connect.service` چلائیں۔
