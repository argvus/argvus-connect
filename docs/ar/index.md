---
title: ARGVUS Connect
description: ‏Google Drive على سطح مكتب Linux، مُركّب كمجلد للقراءة فقط عبر FUSE.
---

# ARGVUS Connect

يعرض ARGVUS Connect ملفات Google Drive الخاصة بك كمجلد على سطح مكتب Linux. يُركَّب المجلد عبر FUSE3 وهو للقراءة فقط: يمكنك فتح الملفات وقراءتها ونسخها منه، لكن الكتابة فيه تفشل مع `Read-only file system`. لا يشمل هذا الإصدار رفع الملفات ولا المزامنة في الاتجاهين.

ARGVUS Connect مشروع مستقل واختياري. لا يحتاج إلى سطح مكتب ARGVUS، لكنه يعمل معه: عند تثبيت `argvus` يبدأه الأمر `argvus connect`، ويتبع السمة واللغة الخاصتين بـ ARGVUS.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## القيود

- المجلد للقراءة فقط. الرفع والتعديل والحذف وإنشاء المجلدات الجديدة غير مدعومة.
- Google Photos غير مدعومة. منذ 31 مارس 2025 تتيح واجهة Google Photos Library API الوصول فقط إلى الوسائط التي أنشأها التطبيق نفسه، لذلك لا يمكن تركيب مكتبة صور كاملة.
- تظهر مستندات Google وجداولها وعروضها التقديمية كملفات روابط تُفتح في المتصفح (راجع قسم المجلد أدناه).

## الحزم

| الحزمة | مطلوبة | توفر |
|---|---|---|
| `argvus-connect` | نعم | الأمر `argvus-connect` والنافذة والواجهة النصية والخدمة الخلفية وإدخال سطح المكتب. تعتمد على `dbus` و`fuse3` و`gtk4` و`glib2` و`hicolor-icon-theme` و`xdg-utils` و`gcc-libs` و`glibc`. لا تحتاج إلى سطح مكتب ARGVUS. |
| `argvus` | اختيارية | الأمر `argvus connect`، وسمة ARGVUS ولغته. |
| `gnome-keyring` | اختيارية، موصى بها | تحفظ تسجيل الدخول إلى Google. يعمل أي مزود Secret Service. |

```bash
sudo pacman -S argvus-connect
```

عندما لا يكون `argvus-connect` مثبتاً، يتوقف الأمر `argvus connect` ويعرض أمر التثبيت.

## إعداد عميل Google

لا يتضمن ARGVUS Connect عميل Google. يُنشئ كل مستخدم عميل OAuth في مشروع Google Cloud خاص به، ضمن **Google Auth Platform**. قد تستغرق التغييرات في Google Auth Platform بضع دقائق حتى تُطبَّق.

1. افتح [وحدة تحكم Google Cloud](https://console.cloud.google.com/) وأنشئ مشروعاً، أو اختر مشروعاً موجوداً من منتقي المشاريع في أعلى الصفحة.
2. فعّل Google Drive API: انتقل إلى **APIs & Services** > **Library**، وابحث عن **Google Drive API**، ثم اختر **Enable**.
3. افتح **Google Auth Platform**. إذا لم يكن للمشروع إعداد بعد، فاختر **Get started** واملأ:
   - **App information**: اسماً للتطبيق (مثلاً "ARGVUS Connect") وبريد الدعم الإلكتروني الخاص بك؛
   - **Audience**: **External**؛
   - **Contact information**: بريدك الإلكتروني.

   اقبل سياسة بيانات المستخدم، واختر **Create**.
4. انتقل إلى **Data Access** > **Add or remove scopes**، وأضف `https://www.googleapis.com/auth/drive.readonly` (يظهر في القائمة باسم Google Drive API، `.../auth/drive.readonly`)، ثم اختر **Update** و**Save**. هذا نطاق مقيّد، لأن ARGVUS Connect يقرأ الملفات فقط.
5. اختر طريقة نشر التطبيق في **Audience**. هناك خياران:
   - **Testing** (الافتراضي): ضمن **Test users**، اختر **Add users** وأضف حساب Google الدقيق الذي ستسجل الدخول به. لا يستطيع تسجيل الدخول إلا الحسابات المدرجة. تنتهي صلاحية تسجيل دخول التطبيقات في وضع Testing بعد 7 أيام، لذلك يجب أن تسجل الدخول من جديد كل أسبوع.
   - **In production**: اختر **Publish app**. لا حاجة إلى مستخدمي اختبار، ولا ينتهي تسجيل الدخول كل أسبوع. لأن Google لم تتحقق من التطبيق، يعرض المتصفح الرسالة "Google hasn't verified this app": اختر **Advanced**، ثم انتقل إلى التطبيق ووافق على الوصول. التحقق غير لازم للاستخدام الشخصي.
6. انتقل إلى **Clients** > **Create client**، واجعل **Application type** هو **Desktop app**، وأدخل أي اسم، ثم اختر **Create**. نزّل ملف JSON الخاص بالعميل، من زر التنزيل في المربع أو لاحقاً من قائمة العملاء.
7. أعطِ العميل لـ ARGVUS Connect بإحدى الطرق التالية:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

في النافذة، استخدم **ضبط عميل Google** ثم **استيراد ملف العميل**، أو الصق معرّف العميل وسره. تغيير العميل يسجّل خروجك، لأن تسجيل الدخول يتبع العميل الذي أصدره. ثم سجّل الدخول بالأمر `argvus-connect login` كما هو موضح في القسم التالي.

## تسجيل الدخول والتركيب

```bash
argvus-connect login
```

يعرض الأمر عنوان تسجيل الدخول ويفتحه في المتصفح عند توفر شاشة. يكتمل تسجيل الدخول في صفحة تعمل على `127.0.0.1`. ينتظر الأمر النتيجة. يتوقف تسجيل الدخول غير المكتمل تلقائياً بعد خمس دقائق.

بعد نجاح تسجيل الدخول يُركَّب Google Drive في `~/Google Drive` إذا كان `mount.automount` مفعّلاً، وهو الإعداد الافتراضي. يمكنك أيضاً التركيب وإلغاء التركيب يدوياً:

```bash
argvus-connect mount
argvus-connect unmount
```

## المجلد

- نقطة التركيب الافتراضية هي `~/Google Drive`. اضبط `mount.path` في الإعدادات لاستخدام مسار مطلق آخر. يُنشأ المجلد إذا لم يكن موجوداً. يُرفض الدليل غير الفارغ، لأن الملفات الموجودة داخله ستصبح مخفية.
- الكتابة في المجلد تفشل مع `Read-only file system`.
- تظهر مستندات Google وجداولها وعروضها وغيرها من الملفات الأصلية كملفات روابط `.desktop`، مثل `Plan.desktop`. عند فتح أحدها يُفتح المستند في المتصفح. لا تُعرض الملفات الأصلية التي ليس لها رابط ويب، ولا الملفات المحذوفة.
- يظهر الرمز `/` في اسم الملف كـ `／` (شرطة مائلة بعرض كامل). عندما يحمل مدخلان في المجلد نفس الاسم، يحصل الثاني على رقم: `تقرير (2).pdf`، أو `Photos (2)` لمجلد أو لاسم بلا امتداد. تبقى الأرقام ثابتة بين عمليات إعادة التشغيل.
- تُفحص التغييرات في Google Drive كل 60 ثانية افتراضياً. **Check for changes** (التحقق من التغييرات) في النافذة أو الواجهة النصية، أو `argvus-connect sync`، يفحص الآن.

## الواجهات

| الأمر | النتيجة |
|---|---|
| `argvus-connect` | يفتح نافذة GTK عند توفر شاشة. وإلا يفتح الواجهة النصية. |
| `argvus-connect --gui` | يفتح نافذة GTK. تُفتح النافذة بحجم `1380 × 840`، وهو حجم مركز التحكم في ARGVUS؛ وفي ARGVUS تكون عائمة ومتمركزة على الشاشة. |
| `argvus-connect --tui` | يفتح الواجهة النصية. وعند بدئه خارج الطرفية يفتح طرفية عبر `argvus tui-terminal` عندما يكون ARGVUS مثبتاً. |
| `argvus-connect status [--json]` | يعرض الحساب والتركيب والتحديثات والذاكرة المؤقتة. يطبع `--json` الحالة بصيغة JSON. |
| `argvus-connect configure` | يضبط عميل Google (`--client-id` مع `--client-secret`، أو `--credentials-file`). |
| `argvus-connect login` | يسجل الدخول إلى Google Drive وينتظر النتيجة. |
| `argvus-connect logout` | يسجل الخروج. |
| `argvus-connect mount`، `unmount` | يركّب المجلد أو يلغي تركيبه. |
| `argvus-connect sync` | يتحقق الآن من التغييرات في Google Drive. |
| `argvus-connect clear-cache` | يزيل كتل الملفات المنزّلة. |

لا يمكن الجمع بين `--gui` و`--tui`. الأوامر نفسها متاحة تحت `argvus connect` بالوسائط نفسها، مثل `argvus connect --tui` أو `argvus connect sync`.

تعرض النافذة والواجهة النصية الحالة نفسها وتقدمان الإجراءات نفسها.

## البدء مع الجلسة

تقدم النافذة والواجهة النصية الخيار **Start with the session** (البدء مع الجلسة)، الذي يفعّل وحدة systemd للمستخدم `argvus-connect.service`. مع تفعيلها يُركَّب المجلد عند تسجيل الدخول. يعطّل الخيار **Do not start with the session** (عدم البدء مع الجلسة) الوحدة. وبدونها تبدأ الخدمة الخلفية عندما تحتاج إليها واجهة أو أمر.

## تسجيل الخروج وإلغاء التركيب والذاكرة المؤقتة

- **Sign out** (تسجيل الخروج) يلغي تركيب المجلد، ويحذف تسجيل الدخول المحفوظ من مخزن المفاتيح، ويمسح الذاكرة المؤقتة ولقطة الفهرس. لا يطلب ARGVUS Connect من Google إلغاء التفويض.
- **Unmount** (إلغاء التركيب) يزيل المجلد من مدير الملفات. تبقى الملفات في Google Drive. إذا كان ملف في المجلد مفتوحاً، يُفصل المجلد فوراً ويستمر الملف المفتوح في القراءة حتى يُغلق. إذا بقي المجلد في مكانه، يعلن إلغاء التركيب أن هناك ملفات مفتوحة: أغلقها ثم ألغِ التركيب مرة أخرى.
- **Clear cache** (مسح الذاكرة المؤقتة) يحذف النسخ المنزّلة. تُنزّل من جديد عند فتحها.

تُخزَّن الذاكرة المؤقتة ولقطة الفهرس تحت `$XDG_CACHE_HOME/argvus/connect` (الافتراضي `~/.cache/argvus/connect`). تحتفظ الذاكرة المؤقتة بما يصل إلى `cache.limit_mib` ميبيبايت من كتل الملفات.

## الإعدادات

ملف الإعدادات هو `$XDG_CONFIG_HOME/argvus/connect/config.toml` (الافتراضي `~/.config/argvus/connect/config.toml`). وهو خاص (الوضع 0600) لأنه يحتوي على عميل OAuth الخاص بك. تكتبه الخدمة الخلفية؛ وتغيّر النافذة والواجهة النصية وسطر الأوامر الإعدادات عبر الخدمة.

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

| المفتاح | الافتراضي | المعنى |
|---|---|---|
| `google.client_id`، `google.client_secret` | فارغ | عميل OAuth الخاص بك (Desktop app). |
| `mount.path` | `~/Google Drive` | نقطة التركيب. يجب أن تكون مساراً مطلقاً. |
| `mount.automount` | `true` | يركّب المحرك عندما تبدأ الخدمة مع حساب مسجّل الدخول. |
| `cache.limit_mib` | `2048` | المساحة على القرص لكتل الملفات المنزّلة، بالميبيبايت. الحد الأدنى 64. |
| `sync.poll_interval_seconds` | `60` | الثواني بين فحوصات التغييرات البعيدة. الحد الأدنى 15. |

رمز التحديث ليس في هذا الملف. يُخزَّن في مخزن المفاتيح Secret Service، مثل GNOME Keyring.

## استكشاف الأخطاء وإصلاحها

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). حساب Google الذي اخترته في المتصفح ليس من مستخدمي الاختبار. أضفه ضمن **Audience** > **Test users**، أو انشر التطبيق، ثم شغّل `argvus-connect login` مرة أخرى.
- **تسجيل خروج كل أسبوع.** التطبيق في حالة **Testing**، وتنتهي صلاحية تسجيل الدخول بعد 7 أيام. سجّل الدخول من جديد باستخدام `argvus-connect login`، أو انشر التطبيق (**Audience** > **Publish app**).
- **"Google hasn't verified this app".** متوقع لتطبيق أنشأته بنفسك، وكذلك في وضع الإنتاج. اختر **Advanced**، ثم تابع للاستخدام الشخصي.
- **"No keyring service is running" (لا توجد خدمة مخزن مفاتيح قيد التشغيل).** ثبّت وشغّل `gnome-keyring` أو مزود Secret Service آخر، ثم سجّل الدخول مرة أخرى. إذا كان مخزن المفاتيح مقفلاً ("سلسلة المفاتيح مقفلة")، افتحه وحاول مجدداً.
- **"Files … are still open" (ما زالت الملفات مفتوحة)، أو "Device or resource busy" عند إلغاء التركيب.** يستخدم برنامج ما ملفاً في المجلد. أغلقه ثم ألغِ التركيب مجدداً.
- **"is not empty" عند التركيب.** تحتوي نقطة التركيب على ملفات. انقل هذا المجلد أو أفرغه، أو اضبط `mount.path` على دليل آخر.
- **"Google Drive cannot be reached" (تعذّر الوصول إلى Google Drive).** تحقق من اتصال الشبكة، ثم شغّل `argvus-connect sync`.
- **"The cache cannot be used" (لا يمكن استخدام الذاكرة المؤقتة).** شغّل `argvus-connect clear-cache`. إذا استمرت المشكلة، تحقق من المساحة الحرة في `$XDG_CACHE_HOME/argvus/connect`.
- **سجلات الخدمة.** شغّل `journalctl --user -u argvus-connect.service`.
