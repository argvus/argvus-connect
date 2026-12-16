---
title: ARGVUS Connect
description: লিনাক্স ডেস্কটপে Google Drive, FUSE-এর মাধ্যমে শুধু-পঠনযোগ্য ফোল্ডার হিসেবে মাউন্ট করা।
---

# ARGVUS Connect

ARGVUS Connect আপনার Google Drive-কে লিনাক্স ডেস্কটপে একটি ফোল্ডার হিসেবে দেখায়। ফোল্ডারটি FUSE3 দিয়ে মাউন্ট করা হয় এবং এটি শুধু-পঠনযোগ্য: আপনি এর ফাইল খুলতে, পড়তে ও কপি করতে পারবেন, কিন্তু এতে লিখতে গেলে `Read-only file system` ত্রুটি আসবে। এই সংস্করণে ফাইল আপলোড এবং দুই-দিকের সিঙ্ক্রোনাইজেশন নেই।

ARGVUS Connect একটি স্বতন্ত্র ও ঐচ্ছিক প্রকল্প। এর জন্য ARGVUS ডেস্কটপ লাগে না, তবে এর সঙ্গে ভালোভাবে কাজ করে: `argvus` ইনস্টল থাকলে `argvus connect` এটি চালু করে এবং এটি ARGVUS-এর থিম ও ভাষা অনুসরণ করে।

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## সীমাবদ্ধতা

- ফোল্ডারটি শুধু-পঠনযোগ্য। আপলোড, সম্পাদনা, মোছা এবং নতুন ফোল্ডার তৈরি সমর্থিত নয়।
- Google Photos সমর্থিত নয়। ৩১ মার্চ ২০২৫ থেকে Google Photos Library API কেবল অ্যাপটি নিজে তৈরি করা মিডিয়ায় প্রবেশাধিকার দেয়, তাই পুরো ফটো লাইব্রেরি মাউন্ট করা যায় না।
- Google Docs, Sheets ও Slides ফাইল হিসেবে দেখা যায় যেগুলো ব্রাউজারে খোলে (নিচের ফোল্ডার অংশ দেখুন)।

## প্যাকেজ

| প্যাকেজ | প্রয়োজনীয় | যা দেয় |
|---|---|---|
| `argvus-connect` | হ্যাঁ | `argvus-connect` কমান্ড, উইন্ডো, টার্মিনাল ইন্টারফেস, ব্যাকগ্রাউন্ড সার্ভিস এবং ডেস্কটপ এন্ট্রি। নির্ভর করে `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` ও `glibc`-এর ওপর। ARGVUS ডেস্কটপ লাগে না। |
| `argvus` | ঐচ্ছিক | `argvus connect` কমান্ড, এবং ARGVUS-এর থিম ও ভাষা। |
| `gnome-keyring` | ঐচ্ছিক, সুপারিশকৃত | Google সাইন-ইন সংরক্ষণ করে। যেকোনো Secret Service প্রদানকারী চলে। |

```bash
sudo pacman -S argvus-connect
```

`argvus-connect` ইনস্টল না থাকলে `argvus connect` থেমে যায় এবং ইনস্টলের কমান্ড দেখায়।

## Google ক্লায়েন্ট সেটআপ

ARGVUS Connect-এর সঙ্গে কোনো Google ক্লায়েন্ট আসে না। প্রতিটি ব্যবহারকারী নিজের Google Cloud প্রকল্পে একটি OAuth ক্লায়েন্ট তৈরি করেন।

1. Google Cloud কনসোলে একটি প্রকল্প তৈরি করুন।
2. সেই প্রকল্পে **Google Drive API** চালু করুন।
3. **OAuth consent screen** কনফিগার করুন: **External** বেছে নিন এবং স্কোপ `https://www.googleapis.com/auth/drive.readonly` যোগ করুন।
4. অ্যাপ **Testing** অবস্থায় থাকলে নিজের Google অ্যাকাউন্টকে **test user** হিসেবে যোগ করুন। Testing-এ থাকা অ্যাপের রিফ্রেশ টোকেন Google ৭ দিন পর মেয়াদোত্তীর্ণ করে, তাই অ্যাপটি প্রকাশ (**In production**) না করলে প্রতি সপ্তাহে আবার সাইন ইন করতে হবে।
5. `drive.readonly` একটি সীমিত স্কোপ, তাই Google যাচাই না করা অ্যাপ দেখায় "Google hasn't verified this app" সতর্কতা। নিজের ব্যবহারের জন্য আপনি এটি উপেক্ষা করে এগোতে পারেন।
6. **Desktop app** ধরনের একটি OAuth ক্লায়েন্ট ID তৈরি করুন।
7. এর JSON ফাইল ডাউনলোড করুন এবং নিচের যেকোনো উপায়ে ARGVUS Connect-কে দিন:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

উইন্ডোতে **Set up Google client** এবং তারপর **Import client file** ব্যবহার করুন, অথবা ক্লায়েন্ট ID ও সিক্রেট পেস্ট করুন। ক্লায়েন্ট বদলালে আপনি সাইন আউট হয়ে যাবেন, কারণ একটি সাইন-ইন সেই ক্লায়েন্টের সঙ্গে যুক্ত যে এটি জারি করেছিল।

## সাইন ইন ও মাউন্ট

```bash
argvus-connect login
```

কমান্ডটি সাইন-ইনের ঠিকানা দেখায় এবং ডিসপ্লে থাকলে ব্রাউজারে খোলে। সাইন-ইন `127.0.0.1`-এ চালানো একটি পৃষ্ঠায় শেষ হয়। কমান্ডটি ফলাফলের জন্য অপেক্ষা করে। শেষ না হওয়া সাইন-ইন পাঁচ মিনিট পরে নিজে থেকেই বন্ধ হয়।

সফল সাইন-ইনের পর `mount.automount` সক্রিয় থাকলে Google Drive `~/Google Drive`-এ মাউন্ট হয়, যা ডিফল্ট। আপনি নিজেও মাউন্ট ও আনমাউন্ট করতে পারেন:

```bash
argvus-connect mount
argvus-connect unmount
```

## ফোল্ডার

- ডিফল্ট মাউন্ট পয়েন্ট `~/Google Drive`। অন্য একটি অ্যাবসোলুট পাথ ব্যবহার করতে কনফিগারেশনে `mount.path` সেট করুন। ফোল্ডারটি না থাকলে তৈরি হয়। খালি না থাকা ডিরেক্টরি প্রত্যাখ্যান করা হয়, কারণ তার ভেতরের ফাইল আড়ালে চলে যেত।
- ফোল্ডারে লিখতে গেলে `Read-only file system` ত্রুটি আসে।
- Google Docs, Sheets, Slides ও অন্যান্য নেটিভ Google ফাইল `.desktop` লিংক ফাইল হিসেবে দেখা যায়, যেমন `Plan.desktop`। একটি খুললে নথিটি ব্রাউজারে খোলে। ওয়েব লিংক নেই এমন নেটিভ ফাইল এবং ট্র্যাশের ফাইল দেখানো হয় না।
- ফাইলের নামে `/` `／` (পূর্ণ-প্রস্থ স্ল্যাশ) হিসেবে দেখানো হয়। একই ফোল্ডারের দুটি এন্ট্রির নাম এক হলে দ্বিতীয়টি একটি সংখ্যা পায়: `report (2).pdf`, অথবা ফোল্ডার বা এক্সটেনশনহীন নামের ক্ষেত্রে `Photos (2)`। পুনরায় চালু হওয়ার পরও সংখ্যাগুলো একই থাকে।
- Google Drive-এর পরিবর্তন ডিফল্টভাবে প্রতি ৬০ সেকেন্ডে পরীক্ষা করা হয়। উইন্ডো বা টার্মিনাল ইন্টারফেসের **Check for changes**, অথবা `argvus-connect sync` এখনই পরীক্ষা করে।

## ইন্টারফেস

| কমান্ড | ফলাফল |
|---|---|
| `argvus-connect` | ডিসপ্লে থাকলে GTK উইন্ডো খোলে। নতুবা টার্মিনাল ইন্টারফেস খোলে। |
| `argvus-connect --gui` | GTK উইন্ডো খোলে। |
| `argvus-connect --tui` | টার্মিনাল ইন্টারফেস খোলে। টার্মিনালের বাইরে শুরু হলে ARGVUS ইনস্টল থাকলে `argvus tui-terminal`-এর মাধ্যমে একটি টার্মিনাল খোলে। |
| `argvus-connect status [--json]` | অ্যাকাউন্ট, মাউন্ট, আপডেট ও ক্যাশ দেখায়। `--json` অবস্থাকে JSON হিসেবে ছাপায়। |
| `argvus-connect configure` | Google ক্লায়েন্ট সেট করে (`--client-id` সহ `--client-secret`, অথবা `--credentials-file`)। |
| `argvus-connect login` | Google Drive-এ সাইন ইন করে এবং ফলাফলের জন্য অপেক্ষা করে। |
| `argvus-connect logout` | সাইন আউট করে। |
| `argvus-connect mount`, `unmount` | ফোল্ডার মাউন্ট বা আনমাউন্ট করে। |
| `argvus-connect sync` | Google Drive-এর পরিবর্তন এখনই পরীক্ষা করে। |
| `argvus-connect clear-cache` | ডাউনলোড করা ফাইল-ব্লক মুছে দেয়। |

`--gui` ও `--tui` একসঙ্গে ব্যবহার করা যায় না। একই কমান্ড একই আর্গুমেন্ট নিয়ে `argvus connect` হিসেবেও পাওয়া যায়, যেমন `argvus connect --tui` বা `argvus connect sync`।

উইন্ডো ও টার্মিনাল ইন্টারফেস একই অবস্থা দেখায় এবং একই অ্যাকশন দেয়।

## সেশনের সাথে শুরু

উইন্ডো ও টার্মিনাল ইন্টারফেস **Start with the session** অফার করে, যা systemd ইউজার ইউনিট `argvus-connect.service` সক্রিয় করে। এটি সক্রিয় থাকলে লগইনের সময় ফোল্ডার মাউন্ট হয়। **Do not start with the session** ইউনিটটি নিষ্ক্রিয় করে। এটি ছাড়া কোনো ইন্টারফেস বা কমান্ডের প্রয়োজন হলে ব্যাকগ্রাউন্ড সার্ভিস চালু হয়।

## সাইন আউট, আনমাউন্ট ও ক্যাশ

- **Sign out** ফোল্ডার আনমাউন্ট করে, কিচেইন থেকে সংরক্ষিত সাইন-ইন মুছে দেয় এবং ক্যাশ ও ইনডেক্স স্ন্যাপশট মুছে ফেলে। ARGVUS Connect অনুমোদন প্রত্যাহার করার জন্য Google-কে অনুরোধ করে না।
- **Unmount** ফাইল ম্যানেজার থেকে ফোল্ডারটি সরায়। ফাইলগুলো Google Drive-এই থাকে। ফোল্ডারের কোনো ফাইল খোলা থাকলে ফোল্ডারটি সঙ্গে সঙ্গে বিচ্ছিন্ন হয় এবং খোলা ফাইলটি বন্ধ হওয়া পর্যন্ত পড়া চলতে থাকে। ফোল্ডারটি যদি জায়গায় থাকে, আনমাউন্ট জানায় যে ফাইল এখনও খোলা: সেগুলো বন্ধ করে আবার আনমাউন্ট করুন।
- **Clear cache** ডাউনলোড করা কপিগুলো মুছে দেয়। খোলার সময় সেগুলো আবার ডাউনলোড হয়।

ক্যাশ ও ইনডেক্স স্ন্যাপশট `$XDG_CACHE_HOME/argvus/connect`-এ থাকে (ডিফল্ট `~/.cache/argvus/connect`)। ক্যাশ সর্বোচ্চ `cache.limit_mib` MiB ফাইল-ব্লক রাখে।

## কনফিগারেশন

কনফিগারেশন ফাইল `$XDG_CONFIG_HOME/argvus/connect/config.toml` (ডিফল্ট `~/.config/argvus/connect/config.toml`)। এটি ব্যক্তিগত (মোড 0600), কারণ এতে আপনার OAuth ক্লায়েন্ট থাকে। ব্যাকগ্রাউন্ড সার্ভিস এটি লেখে; উইন্ডো, টার্মিনাল ইন্টারফেস ও কমান্ড লাইন সার্ভিসের মাধ্যমে কনফিগারেশন বদলায়।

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

| কী | ডিফল্ট | অর্থ |
|---|---|---|
| `google.client_id`, `google.client_secret` | ফাঁকা | আপনার OAuth ক্লায়েন্ট (Desktop app)। |
| `mount.path` | `~/Google Drive` | মাউন্ট পয়েন্ট। অবশ্যই অ্যাবসোলুট পাথ হতে হবে। |
| `mount.automount` | `true` | একটি সাইন-ইন করা অ্যাকাউন্ট নিয়ে সার্ভিস চালু হলে ড্রাইভ মাউন্ট করে। |
| `cache.limit_mib` | `2048` | ডাউনলোড করা ফাইল-ব্লকের জন্য ডিস্ক স্থান, MiB-তে। ন্যূনতম ৬৪। |
| `sync.poll_interval_seconds` | `60` | দূরবর্তী পরিবর্তনের দুটি পরীক্ষার মধ্যে সেকেন্ড। ন্যূনতম ১৫। |

রিফ্রেশ টোকেন এই ফাইলে নেই। এটি Secret Service কিচেইনে সংরক্ষিত থাকে, যেমন GNOME Keyring।

## সমস্যা সমাধান

- **প্রতি সপ্তাহে সাইন আউট।** অ্যাপটি **Testing** অবস্থায় আছে, এবং Google ৭ দিন পর টোকেন মেয়াদোত্তীর্ণ করে। `argvus-connect login` দিয়ে আবার সাইন ইন করুন, অথবা Google Cloud কনসোলে অ্যাপটি প্রকাশ (**In production**) করুন।
- **"Google hasn't verified this app" সতর্কতা।** নিজের তৈরি অ্যাপের ক্ষেত্রে এটি প্রত্যাশিত। নিজের ব্যবহারের জন্য এগিয়ে যান।
- **"No keyring service is running" (কোনো কীরিং সেবা চলছে না)।** `gnome-keyring` বা অন্য কোনো Secret Service প্রদানকারী ইনস্টল ও চালু করুন, তারপর আবার সাইন ইন করুন। কীরিং লক থাকলে ("কীরিং লক করা আছে") এটি আনলক করে আবার চেষ্টা করুন।
- **"Files … are still open" (ফাইল এখনও খোলা), অথবা আনমাউন্টের সময় "Device or resource busy"।** কোনো প্রোগ্রাম ফোল্ডারের একটি ফাইল ব্যবহার করছে। সেটি বন্ধ করে আবার আনমাউন্ট করুন।
- **মাউন্টের সময় "is not empty"।** মাউন্ট পয়েন্টে ইতোমধ্যে ফাইল আছে। ফোল্ডারটি সরান বা খালি করুন, অথবা `mount.path` অন্য ডিরেক্টরিতে সেট করুন।
- **"Google Drive cannot be reached" (Google Drive-এ পৌঁছানো যাচ্ছে না)।** নেটওয়ার্ক সংযোগ যাচাই করে `argvus-connect sync` চালান।
- **"The cache cannot be used" (ক্যাশ ব্যবহার করা যাচ্ছে না)।** `argvus-connect clear-cache` চালান। সমস্যা থাকলে `$XDG_CACHE_HOME/argvus/connect`-এর খালি জায়গা দেখুন।
- **সার্ভিসের লগ।** `journalctl --user -u argvus-connect.service` চালান।
