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

لا يتضمن ARGVUS Connect عميل Google. يُنشئ كل مستخدم عميل OAuth في مشروع Google Cloud خاص به.

1. في وحدة تحكم Google Cloud، أنشئ مشروعاً.
2. فعّل **Google Drive API** لهذا المشروع.
3. اضبط **شاشة الموافقة على OAuth**: اختر **External** (خارجي) وأضف النطاق `https://www.googleapis.com/auth/drive.readonly`.
4. طالما أن التطبيق في حالة **Testing** (قيد الاختبار)، أضف حساب Google الخاص بك كـ **test user** (مستخدم اختبار). تنتهي صلاحية رموز التحديث للتطبيقات قيد الاختبار بعد 7 أيام، لذلك يجب تسجيل الدخول مرة كل أسبوع، ما لم تنشر التطبيق (**In production**، قيد الإنتاج).
5. نطاق `drive.readonly` مقيّد، لذلك يعرض التطبيق غير الموثّق من Google تحذير "Google hasn't verified this app". للاستخدام الشخصي يمكنك المتابعة متجاوزاً التحذير.
6. أنشئ معرّف عميل OAuth من نوع **Desktop app** (تطبيق سطح المكتب).
7. نزّل ملف JSON الخاص به ومرّره إلى ARGVUS Connect بإحدى الطرق التالية:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

في النافذة، استخدم **Set up Google client** (إعداد عميل Google) ثم **Import client file** (استيراد ملف العميل)، أو الصق معرّف العميل وسره. تغيير العميل يسجّل خروجك، لأن تسجيل الدخول يتبع العميل الذي أصدره.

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
| `argvus-connect --gui` | يفتح نافذة GTK. |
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

- **تسجيل خروج كل أسبوع.** التطبيق في حالة **Testing** (قيد الاختبار)، وتنتهي صلاحية الرموز بعد 7 أيام. سجّل الدخول من جديد باستخدام `argvus-connect login`، أو انشر التطبيق (**In production**) في وحدة تحكم Google Cloud.
- **تحذير "Google hasn't verified this app".** متوقع لتطبيق أنشأته بنفسك. تابع للاستخدام الشخصي.
- **"No keyring service is running" (لا توجد خدمة مخزن مفاتيح قيد التشغيل).** ثبّت وشغّل `gnome-keyring` أو مزود Secret Service آخر، ثم سجّل الدخول مرة أخرى. إذا كان مخزن المفاتيح مقفلاً ("سلسلة المفاتيح مقفلة")، افتحه وحاول مجدداً.
- **"Files … are still open" (ما زالت الملفات مفتوحة)، أو "Device or resource busy" عند إلغاء التركيب.** يستخدم برنامج ما ملفاً في المجلد. أغلقه ثم ألغِ التركيب مجدداً.
- **"is not empty" عند التركيب.** تحتوي نقطة التركيب على ملفات. انقل هذا المجلد أو أفرغه، أو اضبط `mount.path` على دليل آخر.
- **"Google Drive cannot be reached" (تعذّر الوصول إلى Google Drive).** تحقق من اتصال الشبكة، ثم شغّل `argvus-connect sync`.
- **"The cache cannot be used" (لا يمكن استخدام الذاكرة المؤقتة).** شغّل `argvus-connect clear-cache`. إذا استمرت المشكلة، تحقق من المساحة الحرة في `$XDG_CACHE_HOME/argvus/connect`.
- **سجلات الخدمة.** شغّل `journalctl --user -u argvus-connect.service`.
