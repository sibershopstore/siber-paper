//! Localized strings for the built-in PDF templates (Stage 2 of #56).
//!
//! Each row is `(english, arabic, persian, sorani, kurmanji)` and the
//! English source string itself is the lookup key, so a template call site
//! reads `s.t("INVOICE")` and an untranslated locale falls back to that
//! exact English text. Only ar/fa/ckb/kmr are translated so far; every
//! other locale (including English) renders the original template
//! unchanged. Proper nouns, e-mail addresses, identifiers, amounts and
//! technology names are intentionally not in the table and stay as-is in
//! every language.

/// String table for one template generation, chosen by UI locale.
pub(crate) struct TemplateStrings {
    /// Column index into [`TEMPLATE_STRINGS`]: 0 en, 1 ar, 2 fa, 3 ckb, 4 kmr.
    column: usize,
}

impl TemplateStrings {
    /// Pick the table column for a UI locale code (`ar`, `fa-IR`, `ckb`,
    /// `kmr`, ...). Unknown or untranslated locales use English, so the
    /// template is never half-translated.
    pub(crate) fn for_locale(locale: &str) -> Self {
        let base = locale
            .split(['-', '_'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let column = match base.as_str() {
            "ar" => 1,
            "fa" => 2,
            "ckb" => 3,
            "kmr" => 4,
            _ => 0,
        };
        Self { column }
    }

    /// True when a translated (non-English) column is active, so the
    /// canvas routes non-ASCII runs through the embedded-OS-font path.
    pub(crate) fn is_localized(&self) -> bool {
        self.column != 0
    }

    /// True for right-to-left locales (ar/fa/ckb), whose template layout
    /// mirrors horizontally. Kurmanji (column 4) is Latin-script LTR.
    pub(crate) fn is_rtl(&self) -> bool {
        matches!(self.column, 1..=3)
    }

    /// Translate one template string, falling back to the English source.
    pub(crate) fn t(&self, english: &'static str) -> &'static str {
        if self.column == 0 {
            return english;
        }
        match TEMPLATE_STRINGS.binary_search_by(|row| row.0.cmp(english)) {
            Ok(i) => {
                let row = &TEMPLATE_STRINGS[i];
                [row.0, row.1, row.2, row.3, row.4][self.column]
            }
            Err(_) => english,
        }
    }
}

/// `(en, ar, fa, ckb, kmr)` rows sorted by the English key for binary
/// search. Every row carries all five languages; the parity test below
/// keeps it that way.
pub(crate) static TEMPLATE_STRINGS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "\"Confidential Information\" means any non-public business, technical, financial, or customer information disclosed by one party (\"Disclosing Party\") to the other (\"Receiving Party\"), whether orally or in writing, that is marked confidential or would reasonably be understood to be confidential.",
        "«المعلومات السرية» تعني أي معلومات تجارية أو تقنية أو مالية أو خاصة بالعملاء غير علنية يفصح عنها طرف («الطرف المفصح») للآخر («الطرف المتلقي») شفهياً أو كتابياً، وموسومة بأنها سرية أو يُفهم بشكل معقول أنها سرية.",
        "«اطلاعات محرمانه» یعنی هر اطلاعات تجاری، فنی، مالی یا مشتری غیرعمومی که یک طرف («طرف افشاکننده») به طرف دیگر («طرف دریافت‌کننده») شفاهی یا کتبی افشا می‌کند و محرمانه علامت‌گذاری شده یا به‌طور معقول محرمانه فهمیده می‌شود.",
        "«زانیاریی نهێنی» واتە هەر زانیارییەکی بازرگانی، تەکنیکی، دارایی یان تایبەت بە کڕیار کە گشتی نییە و لایەنێک («لایەنی ئاشکراکەر») بۆ ئەوی تر («لایەنی وەرگر») بە زارەکی یان نووسراو ئاشکرای دەکات، و وەک نهێنی نیشانەکراوە یان بە شێوەیەکی گونجاو وەک نهێنی تێدەگەیشترێت.",
        "«Agahiyên Veşartî» tê wateya her agahiya bazirganî, teknîkî, darayî an ya mişterî ya ne-gişteyî ku aliyek («Aliyê Eşkerekar») ji aliyê din re («Aliyê Wergir») bi devkî an nivîskî eşkere dike, ku wek veşartî hatiye nîşankirin an bi awayekî maqûl wek veşartî tê fêmkirin.",
    ),
    ("(a)", "(أ)", "(الف)", "(ئا)", "(a)"),
    ("(b)", "(ب)", "(ب)", "(ب)", "(b)"),
    (
        "+1 (415) 555-0194  •  San Francisco, CA",
        "+1 (415) 555-0194  •  سان فرانسيسكو، كاليفورنيا",
        "+1 (415) 555-0194  •  سان‌فرانسیسکو، کالیفرنیا",
        "+1 (415) 555-0194  •  سان فرانسیسکۆ، کالیفۆرنیا",
        "+1 (415) 555-0194  •  San Francisco, Kalîforniya",
    ),
    (
        "01  Discovery & Process Mapping",
        "01  الاكتشاف ورسم العملية",
        "01  شناخت و نگاشت فرایند",
        "01  دۆزینەوە و نەخشەکێشانی پرۆسە",
        "01  Vedîtin û nexşekirina pêvajoyê",
    ),
    (
        "02  Brand Templates & Desktop Setup",
        "02  قوالب الهوية وإعداد سطح المكتب",
        "02  قالب‌های هویت و راه‌اندازی دسکتاپ",
        "02  قاڵبەکانی ناسنامە و ڕێکخستنی دەسکتۆپ",
        "02  Şablonên nasnameyê û sazkirina sermaseyê",
    ),
    (
        "03  Training, QA & Handover Pack",
        "03  التدريب وضمان الجودة وحزمة التسليم",
        "03  آموزش، تضمین کیفیت و بسته تحویل",
        "03  ڕاهێنان، دڵنیایی کوالێتی و پاکێجی ڕادەستکردن",
        "03  Perwerde, QA û pakêta radestkirinê",
    ),
    (
        "1. Confidential Information",
        "1. المعلومات السرية",
        "1. اطلاعات محرمانه",
        "1. زانیاریی نهێنی",
        "1. Agahiyên Veşartî",
    ),
    (
        "2. Obligations of Confidentiality",
        "2. التزامات السرية",
        "2. تعهدات محرمانگی",
        "2. پابەندبوونەکانی نهێنیپارێزی",
        "2. Berpirsiyariyên Veşartiyê",
    ),
    (
        "2023 - Present",
        "2023 - حتى الآن",
        "2023 - تاکنون",
        "2023 - ئێستا",
        "2023 - Niha",
    ),
    (
        "3. Exclusions",
        "3. الاستثناءات",
        "3. استثناها",
        "3. دەرهاوێشتەکان",
        "3. Îstîsna",
    ),
    (
        "4. Term & Return of Materials",
        "4. المدة وإعادة المواد",
        "4. مدت و بازگرداندن مواد",
        "4. ماوە و گەڕاندنەوەی ماددەکان",
        "4. Dem û Vegerandina Materyalan",
    ),
    (
        "5. Governing Law",
        "5. القانون الحاكم",
        "5. قانون حاکم",
        "5. یاسای دەسەڵاتدار",
        "5. Qanûna Serdest",
    ),
    ("8 hrs", "8 ساعات", "8 ساعت", "8 کاتژمێر", "8 saet"),
    (
        "ACCEPTED BY (CLIENT)",
        "قَبِله (العميل)",
        "پذیرفته‌شده توسط (مشتری)",
        "پەسەندکراوە لەلایەن (کڕیار)",
        "JI ALIYÊ (MIŞTERÎ) VE HATIYE PEJIRANDIN",
    ),
    (
        "ACTION ITEMS",
        "بنود العمل",
        "اقدام‌ها",
        "بڕگەکانی کار",
        "XALÊN ÇALAKIYÊ",
    ),
    (
        "AGENDA & DISCUSSION",
        "جدول الأعمال والنقاش",
        "دستور جلسه و بحث",
        "بەرنامە و گفتوگۆ",
        "ROJEV Û GOTÛBÊJ",
    ),
    ("AMOUNT", "المبلغ", "مبلغ", "بڕی پارە", "MIQDAR"),
    (
        "ANNUAL COMMUNITY EVENT",
        "فعالية مجتمع سنوية",
        "رویداد سالانه جامعه",
        "بۆنەی ساڵانەی کۆمەڵگا",
        "BÛYERA CIVAKÊ YA SALANE",
    ),
    (
        "APPROVED BY (PROVIDER)",
        "اعتمده (المزوّد)",
        "تأییدشده توسط (ارائه‌دهنده)",
        "پەسەندکراوە لەلایەن (دابینکەر)",
        "JI ALIYÊ (PÊŞKÊŞKAR) VE HATIYE PEJIRANDIN",
    ),
    ("ATTENDEES", "الحضور", "حاضران", "ئامادەبووان", "BEŞDAR"),
    (
        "Acme Cloud Systems  •  San Francisco",
        "Acme Cloud Systems  •  سان فرانسيسكو",
        "Acme Cloud Systems  •  سان‌فرانسیسکو",
        "Acme Cloud Systems  •  سان فرانسیسکۆ",
        "Acme Cloud Systems  •  San Francisco",
    ),
    (
        "Agreed to preload page dimensions upfront and render pages in background priority order for instant jumps.",
        "اتفقنا على تحميل أبعاد الصفحات مسبقاً وتصييرها في الخلفية بترتيب الأولوية لقمزات فورية.",
        "توافق کردیم ابعاد صفحه‌ها از پیش بارگذاری و صفحه‌ها در پس‌زمینه با ترتیب اولویت رندر شوند تا پرش فوری ممکن شود.",
        "ڕێککەوتین لەسەر پێشبارکردنی ڕەهەندەکانی پەڕە و ڕێندەرکردنی پەڕەکان لە پشتەوە بە ڕیزبەندیی پێشینە بۆ بازدانی دەستبەجێ.",
        "Li hev kir ku pîvanên rûpelan pêşwext bên barkirin û rûpel di paşxaneyê de bi rêza pêşîniyê bên renderkirin ji bo bazdanên tavilê.",
    ),
    (
        "Architected low-latency Rust ingestion pipelines processing 55k requests/sec with zero downtime migrations.",
        "صممت خطوط استيعاب Rust منخفضة التأخير تعالج 55 ألف طلب/ثانية مع ترحيلات بلا توقف.",
        "خطوط دریافت Rust با تأخیر کم طراحی کردم که 55 هزار درخواست در ثانیه را با مهاجرت بدون توقف پردازش می‌کنند.",
        "هێڵی وەرگرتنی Rustی کەم-دواکەوتووم دیزاین کرد کە 55 هەزار داواکاری/چرکە چارەسەر دەکات بە گواستنەوەی بێ وەستان.",
        "Boriyên wergirtina Rust ên kêm-dereng sêwirand ku 55 hezar daxwaz/çirke bi koçberiya bê rawestan pêvajoyê dikin.",
    ),
    (
        "At Acme Cloud Systems, I led the migration of our core ingestion service to Rust, improving reliability while substantially lowering infrastructure cost. Beyond backend systems, I maintain local-first desktop software built in pure Rust and WebAssembly, giving me a full-stack view from low-level file formats up to polished interfaces.",
        "في Acme Cloud Systems قُدت ترحيل خدمة الاستيعاب الأساسية إلى Rust، فحسّنت الموثوقية وخفضت كلفة البنية التحتية كثيراً. وإلى جانب أنظمة الخلفية أُشرف على برمجيات سطح مكتب محلية أولاً مبنية بـRust نقي وWebAssembly، ما يمنحني رؤية متكاملة من صيغ الملفات المنخفضة حتى الواجهات المصقولة.",
        "در Acme Cloud Systems مهاجرت خدمت دریافت اصلی ما به Rust را رهبری کردم و ضمن بهبود اطمینان، هزینه زیرساخت را به‌طور چشمگیر کاهش دادم. فراتر از سامانه‌های پشتیبان، نرم‌افزار دسکتاپ محلی‌محوری را که با Rust خالص و WebAssembly ساخته شده نگهداری می‌کنم و این دیدی فول‌استک از قالب‌های فایل سطح پایین تا رابط‌های پرداخت‌شده به من می‌دهد.",
        "لە Acme Cloud Systems سەرکردایەتیی گواستنەوەی خزمەتگوزاریی وەرگرتنی سەرەکیمانم کرد بۆ Rust، متمانەم باشتر کرد و تێچووی ژێرخانم بە شێوەیەکی بەرچاو کەم کردەوە. جگە لە سیستەمەکانی پشتەوە، سەرپەرشتیی نەرمەکاڵای دەسکتۆپی ناوخۆیی-یەکەم دەکەم کە بە Rustی پاک و WebAssembly دروستکراوە، ئەمەش بینینێکی تەواوم پێدەدات لە فۆرماتی فایلی ئاست نزمەوە تا ڕووکاری بریقەدار.",
        "Li Acme Cloud Systems min koçberiya xizmeta wergirtina sereke ya me bo Rust rêberî kir, pêbawerî baştir kir û lêçûna binesaziyê bi girîngî kêm kir. Ji bilî sîstemên paşxaneyê, ez nermalaya sermaseyê ya herêmî-pêşîn a bi Rust a paqij û WebAssembly hatiye avakirin diparêzim, ev jî dîtineke tevahî ji formatên pelê yên asta nizm heta rûberên biriqî dide min.",
    ),
    (
        "Attn: Accounts Payable",
        "عناية: قسم الحسابات الدائنة",
        "توجه: حساب‌های پرداختنی",
        "بۆ ئاگاداری: بەشی حیسابەکان",
        "Bala xwe bidin: Hesabên Dayînê",
    ),
    (
        "Audit current PDF creation, editing, and sign-off steps across teams.",
        "تدقيق خطوات إنشاء PDF وتحريره واعتماده الحالية عبر الفرق.",
        "ممیزی گام‌های کنونی ایجاد، ویرایش و تأیید PDF در تیم‌ها.",
        "پشکنینی هەنگاوەکانی ئێستای دروستکردن، دەستکاریکردن و پەسەندکردنی PDF لە تیمەکاندا.",
        "Kontrolkirina gavên niha yên afirandin, sererastkirin û pejirandina PDFê li ser tîman.",
    ),
    (
        "Automated test coverage and release checks",
        "تغطية اختبارات آلية وفحوص إصدار",
        "پوشش آزمون خودکار و بررسی‌های انتشار",
        "داپۆشینی تاقیکردنەوەی خۆکار و پشکنینی بڵاوکردنەوە",
        "Vegirtina ceribandina otomatîk û kontrolên weşanê",
    ),
    (
        "B.S. Computer Science",
        "بكالوريوس علوم الحاسوب",
        "کارشناسی علوم کامپیوتر",
        "بەکالۆریۆسی زانستی کۆمپیوتەر",
        "Lîsansa Zanista Komputerê",
    ),
    (
        "BILL FROM",
        "الفاتورة من",
        "صورت‌حساب از",
        "پسوڵە لەلایەن",
        "FATÛRE JI",
    ),
    (
        "BILL TO",
        "الفاتورة إلى",
        "صورت‌حساب برای",
        "پسوڵە بۆ",
        "FATÛRE BO",
    ),
    (
        "Bank Transfer: Meridian National Bank",
        "تحويل مصرفي: بنك ميريديان الوطني",
        "انتقال بانکی: بانک ملی مریدین",
        "گواستنەوەی بانکی: بانکی نیشتمانیی میریدیان",
        "Veguheztina bankê: Banka Neteweyî ya Meridian",
    ),
    (
        "Bring your laptop and build working desktop tools from scratch.",
        "أحضر حاسوبك المحمول وابنِ أدوات سطح مكتب عاملة من الصفر.",
        "لپ‌تاپ خود را بیاورید و ابزارهای دسکتاپ کاربردی را از صفر بسازید.",
        "لاپتۆپەکەت بهێنە و ئامرازی دەسکتۆپی کارا لە سفرەوە دروست بکە.",
        "Laptopa xwe bîne û amûrên sermaseyê yên dixebitin ji sifirê ava bike.",
    ),
    ("Build", "البناء", "ساخت", "دروستکردن", "Avakirin"),
    (
        "Build 8 reusable vector templates aligned with company branding.",
        "بناء 8 قوالب متجهة قابلة لإعادة الاستخدام متوافقة مع هوية الشركة.",
        "ساخت 8 قالب برداری قابل استفاده مجدد هماهنگ با هویت شرکت.",
        "دروستکردنی 8 قاڵبی ڤێکتەری دووبارە بەکارهێنراو کە لەگەڵ ناسنامەی کۆمپانیا دەگونجێن.",
        "Avakirina 8 şablonên vektorî yên ji nû ve têne bikaranîn li gorî nasnameya şirketê.",
    ),
    (
        "Built a local-first document workspace adopted by 40k+ monthly active desktop users.",
        "بنيت مساحة عمل مستندات محلية أولاً تبناها أكثر من 40 ألف مستخدم سطح مكتب نشط شهرياً.",
        "فضای کاری اسناد محلی‌محور ساختم که بیش از 40 هزار کاربر فعال ماهانه دسکتاپ آن را پذیرفتند.",
        "شوێنی کاری بەڵگەنامەی ناوخۆیی-یەکەمم دروست کرد کە زیاتر لە 40 هەزار بەکارهێنەری چالاکی مانگانەی دەسکتۆپ بەکاریان هێنا.",
        "Cihê xebata belgeyan ê herêmî-pêşîn ava kir ku zêdetirî 40 hezar bikarhênerên sermaseyê yên mehane çalak pejirand.",
    ),
    (
        "CERTIFICATE OF ACHIEVEMENT",
        "شهادة إنجاز",
        "گواهی دستاورد",
        "بڕوانامەی دەستکەوت",
        "SERTÎFÎKAYA SERKEFTINÊ",
    ),
    (
        "CI/CD & Linux",
        "CI/CD ولينكس",
        "CI/CD و لینوکس",
        "CI/CD و لینوکس",
        "CI/CD û Linux",
    ),
    ("COMMUNITY", "المجتمع", "جامعه", "کۆمەڵگا", "CIVAK"),
    ("CONTACT", "التواصل", "تماس", "پەیوەندی", "TÊKILÎ"),
    (
        "CORE SKILLS",
        "المهارات الأساسية",
        "مهارت‌های اصلی",
        "توانا سەرەکییەکان",
        "JÊHATIYÊN SEREKE",
    ),
    (
        "Certificate of Achievement",
        "شهادة إنجاز",
        "گواهی دستاورد",
        "بڕوانامەی دەستکەوت",
        "Sertîfîkaya Serkeftinê",
    ),
    (
        "Community Lightning Talks & Closing",
        "محاضرات مجتمع خاطفة وختام",
        "سخنرانی‌های کوتاه جامعه و اختتامیه",
        "وتارە خێراکانی کۆمەڵگا و کۆتایی",
        "Axaftinên bilez ên civakê û girtin",
    ),
    (
        "Confidential Template  •  Review with legal counsel before signing",
        "قالب سري  •  راجعه مع مستشار قانوني قبل التوقيع",
        "قالب محرمانه  •  پیش از امضا با مشاور حقوقی بازبینی کنید",
        "قاڵبی نهێنی  •  پێش واژۆکردن لەگەڵ ڕاوێژکاری یاسایی پێداچوونەوەی بکە",
        "Şablona veşartî  •  Berî îmzekirinê bi şêwirmendê qanûnî re nirxîne",
    ),
    (
        "Continuous Multi-Page Scrolling",
        "تمرير متعدد الصفحات متواصل",
        "پیمایش پیوسته چندصفحه‌ای",
        "خلیسکانی بەردەوامی فرەپەڕە",
        "Gerandina Berdewam a Pir-Rûpel",
    ),
    (
        "Core Architecture & Systems Audit",
        "تدقيق البنية الأساسية والأنظمة",
        "ممیزی معماری اصلی و سامانه‌ها",
        "پشکنینی بیناسازیی سەرەکی و سیستەمەکان",
        "Kontrola mîmariyê û sîsteman",
    ),
    (
        "Core Platform Engineering",
        "هندسة المنصة الأساسية",
        "مهندسی سکوی اصلی",
        "ئەندازیاریی پلاتفۆرمی سەرەکی",
        "Endezyariya Platforma Sereke",
    ),
    (
        "Cover Letter",
        "خطاب تغطية",
        "نامه پوششی",
        "نامەی پێشکەشکردن",
        "Nameya Pêşkêşkirinê",
    ),
    (
        "Credits / Discount",
        "ائتمانات / خصم",
        "اعتبار / تخفیف",
        "قەرز / داشکاندن",
        "Kredî / Erzanî",
    ),
    (
        "Cut median service memory usage by 64% and reduced CI release cycle times from 28 to 6 minutes.",
        "خفضت وسيط استهلاك ذاكرة الخدمات بنسبة 64% وقللت زمن دورة إصدار CI من 28 إلى 6 دقائق.",
        "مصرف میانه حافظه خدمات را 64٪ کاهش دادم و زمان چرخه انتشار CI را از 28 به 6 دقیقه رساندم.",
        "بەکارهێنانی ناوەندیی بیرگەی خزمەتگوزارییەکانم بە ڕێژەی 64٪ کەم کردەوە و کاتی خولی بڵاوکردنەوەی CIم لە 28 بۆ 6 خولەک کەم کردەوە.",
        "Bikaranîna bîra navîn a xizmetan bi 64% kêm kir û dema çerxa weşana CI ji 28 deqeyan daxist 6 deqeyan.",
    ),
    ("DATE", "التاريخ", "تاریخ", "بەروار", "DÎROK"),
    (
        "DEC 24, 2026  •  10:00",
        "24/12/2026  •  10:00",
        "24/12/2026  •  10:00",
        "24/12/2026  •  10:00",
        "24/12/2026  •  10:00",
    ),
    ("DESCRIPTION", "الوصف", "شرح", "وەسف", "DANASÎN"),
    ("DUE", "الاستحقاق", "سررسید", "کاتی دیاریکراو", "DEM"),
    (
        "DUE IN 30 DAYS",
        "تستحق خلال 30 يوماً",
        "سررسید تا 30 روز",
        "لە 30 ڕۆژدا دەدرێت",
        "Di 30 rojan de",
    ),
    ("Date", "التاريخ", "تاریخ", "بەروار", "Dîrok"),
    (
        "Dear Hiring Manager,",
        "عزيزي مدير التوظيف،",
        "مدیر استخدام گرامی،",
        "بەڕێوەبەری دامەزراندنی بەڕێز،",
        "Rêvebirê Karkirinê yê hêja,",
    ),
    (
        "Dec 24",
        "24 كانون الأول",
        "24 دسامبر",
        "24ی کانوونی یەکەم",
        "24ê Kanûna Pêşîn",
    ),
    (
        "Dec 26",
        "26 كانون الأول",
        "26 دسامبر",
        "26ی کانوونی یەکەم",
        "26ê Kanûna Pêşîn",
    ),
    (
        "Dec 28",
        "28 كانون الأول",
        "28 دسامبر",
        "28ی کانوونی یەکەم",
        "28ê Kanûna Pêşîn",
    ),
    (
        "Dec 29",
        "29 كانون الأول",
        "29 دسامبر",
        "29ی کانوونی یەکەم",
        "29ê Kanûna Pêşîn",
    ),
    (
        "December 24, 2026",
        "24 كانون الأول 2026",
        "24 دسامبر 2026",
        "24/12/2026",
        "24/12/2026",
    ),
    (
        "Default PDF App Integration",
        "تكامل تطبيق PDF الافتراضي",
        "یکپارچه‌سازی برنامه پیش‌فرض PDF",
        "تێکەڵکردنی بەرنامەی بنەڕەتیی PDF",
        "Yekkirina Sepana PDF ya Xwerû",
    ),
    (
        "Deploy offline desktop app, default handler rules, and quick guides.",
        "نشر تطبيق سطح مكتب دون اتصال وقواعد المعالج الافتراضي وأدلة سريعة.",
        "استقرار برنامه دسکتاپ آفلاین، قواعد گرداننده پیش‌فرض و راهنماهای سریع.",
        "بڵاوکردنەوەی بەرنامەی دەسکتۆپ بەبێ ئینتەرنێت، یاساکانی مامەڵەکەری بنەڕەتی و ڕێبەرە خێراکان.",
        "Belavkirina sepana sermaseyê ya bêînternet, qaîdeyên rêvebirê xwerû û rêberên bilez.",
    ),
    (
        "Design & Software Engineering",
        "التصميم وهندسة البرمجيات",
        "طراحی و مهندسی نرم‌افزار",
        "دیزاین و ئەندازیاریی نەرمەکاڵا",
        "Sêwirandin û Endezyariya Nermalayê",
    ),
    (
        "Designed SQLite sync and conflict-resolution logic with full automated regression coverage.",
        "صممت منطق مزامنة SQLite وحل التعارضات مع تغطية انحدار آلية كاملة.",
        "منطق همگام‌سازی SQLite و حل تعارض را با پوشش کامل آزمون بازگشت خودکار طراحی کردم.",
        "لۆژیکی هاوکاتکردنی SQLite و چارەسەرکردنی ناکۆکیم دیزاین کرد بە داپۆشینی تەواوی تاقیکردنەوەی گەڕانەوەی خۆکار.",
        "Mantiqa hevdemkirina SQLite û çareserkirina nakokiyan bi vegirtina ceribandina paşketina otomatîk a tevahî sêwirand.",
    ),
    (
        "Desktop UI Redesign & Component Kit",
        "إعادة تصميم واجهة سطح المكتب وحزمة المكونات",
        "بازطراحی رابط دسکتاپ و بسته مؤلفه‌ها",
        "دووبارە دیزاینکردنەوەی ڕووکاری دەسکتۆپ و پاکێجی پێکهاتەکان",
        "Rûbera sermaseyê û pêkhate",
    ),
    ("Discovery", "الاكتشاف", "شناخت", "دۆزینەوە", "Vedîtin"),
    (
        "Distributed APIs",
        "واجهات برمجة موزعة",
        "APIهای توزیع‌شده",
        "APIی دابەشکراو",
        "APIyên Belavkirî",
    ),
    ("Docs", "التوثيق", "مستندات", "بەڵگەنامە", "Belge"),
    (
        "Documentation & Team Handoff",
        "التوثيق وتسليم الفريق",
        "مستندسازی و تحویل به تیم",
        "بەڵگەنامە و ڕادەستکردن بە تیم",
        "Belgekirin û radestkirina tîmê",
    ),
    (
        "Doors open 9:30 AM",
        "تفتح الأبواب 9:30 صباحاً",
        "درها ساعت 9:30 صبح باز می‌شوند",
        "دەرگاکان کاتژمێر 9:30ی بەیانی دەکرێنەوە",
        "Derî saet 9:30 vedibin",
    ),
    (
        "Draft concise release notes for GitHub v1.1.4",
        "صياغة ملاحظات إصدار موجزة لـ GitHub v1.1.4",
        "نوشتن یادداشت انتشار مختصر برای GitHub v1.1.4",
        "نووسینی تێبینیی بڵاوکردنەوەی کورت بۆ GitHub v1.1.4",
        "Nivîsandina têbîniyên weşanê yên kurt ji bo GitHub v1.1.4",
    ),
    (
        "Due Date",
        "تاريخ الاستحقاق",
        "تاریخ سررسید",
        "بەرواری دانەوە",
        "Dayîn",
    ),
    ("EDUCATION", "التعليم", "تحصیلات", "خوێندن", "XWENDIN"),
    ("ESTIMATE", "التقدير", "برآورد", "خەمڵاندن", "TEXMÎN"),
    (
        "EXECUTIVE SUMMARY",
        "الملخص التنفيذي",
        "خلاصه اجرایی",
        "پوختەی جێبەجێکردن",
        "KURTEYA RÊVEBERIYÊ",
    ),
    ("EXPERIENCE", "الخبرة", "تجربه", "ئەزموون", "TECRÛBE"),
    (
        "Edit every detail directly in Siber Paper",
        "حرّر كل تفصيل مباشرة في Siber Paper",
        "هر جزئیات را مستقیم در Siber Paper ویرایش کنید",
        "هەموو وردەکارییەک ڕاستەوخۆ لە Siber Paper دەستکاری بکە",
        "Her hûrguliyê rasterast di Siber Paper de sererast bike",
    ),
    (
        "Editor & Signing Rollout",
        "إطلاق المحرر والتوقيع",
        "راه‌اندازی ویرایشگر و امضا",
        "بڵاوکردنەوەی دەستکاریکەر و واژۆ",
        "Belavkirina Edîtor û Îmzekirinê",
    ),
    (
        "Editor Alignment & Font Preservation",
        "محاذاة المحرر والحفاظ على الخط",
        "تراز ویرایشگر و حفظ فونت",
        "ڕێکخستنی دەستکاریکەر و پاراستنی فۆنت",
        "Rêkxistina Edîtor û Parastina Fontê",
    ),
    (
        "Effective Date: December 24, 2026",
        "تاريخ النفاذ: 24 كانون الأول 2026",
        "تاریخ اجرا: 24 دسامبر 2026",
        "بەرواری کاراکردن: 24ی کانوونی یەکەمی 2026",
        "Dîroka derbasbûnê: 24ê Kanûna Pêşîn 2026",
    ),
    (
        "English  •  Native",
        "الإنجليزية  •  لغة أم",
        "انگلیسی  •  زبان مادری",
        "ئینگلیزی  •  زمانی دایک",
        "Îngilîzî  •  Zimanê dayikê",
    ),
    (
        "Event Flyer - Tech Summit",
        "منشور فعالية - قمة التقنية",
        "تراکت رویداد - اجلاس فناوری",
        "بڵاوکراوەی بۆنە - لوتکەی تەکنەلۆژیا",
        "Belavoka Bûyerê - Civîna Teknolojiyê",
    ),
    ("FACILITATOR", "الميسّر", "تسهیل‌گر", "بەڕێوەبەر", "RÊVEBER"),
    (
        "FREE ADMISSION",
        "الدخول مجاناً",
        "ورود رایگان",
        "چوونەژوورەوە خۆڕاییە",
        "KETINA BELAŞ",
    ),
    (
        "Free Resources",
        "موارد مجانية",
        "منابع رایگان",
        "سەرچاوەی خۆڕایی",
        "Çavkaniyên belaş",
    ),
    (
        "Get sample code, slide decks, and workshop templates to keep.",
        "احصل على كود عينة وشرائح وقوالب ورش تحتفظ بها.",
        "کد نمونه، اسلایدها و قالب‌های کارگاه را برای نگه داشتن بگیرید.",
        "کۆدی نموونە، سلاید و قاڵبی وۆرکشۆپ وەربگرە بۆ هێشتنەوە.",
        "Koda nimûne, slaytan û şablonên atolyeyê bigire û bihêle.",
    ),
    (
        "HIGHLIGHTS I WOULD BRING TO MERIDIAN",
        "أبرز ما سأقدمه إلى Meridian",
        "نکته‌های برجسته‌ای که به Meridian می‌آورم",
        "گرنگترینەکان کە دەیانھێنم بۆ Meridian",
        "Xalên sereke yên ku ez ê bînim Meridian",
    ),
    (
        "Hands-On Labs",
        "مختبرات عملية",
        "آزمایشگاه‌های عملی",
        "تاقیگەی پراکتیکی",
        "Laboratuwarên pratîk",
    ),
    (
        "Harbor Digital Tools  •  Remote",
        "Harbor Digital Tools  •  عن بُعد",
        "Harbor Digital Tools  •  دورکاری",
        "Harbor Digital Tools  •  لە دوورەوە",
        "Harbor Digital Tools  •  Ji dûr ve",
    ),
    (
        "Hiring Manager",
        "مدير التوظيف",
        "مدیر استخدام",
        "بەڕێوەبەری دامەزراندن",
        "Rêvebirê Karkirinê",
    ),
    (
        "Honor & Excellence",
        "تكريم وتميّز",
        "افتخار و برتری",
        "ڕێز و نایابی",
        "Rûmet û Serdestî",
    ),
    (
        "I am writing to express my strong interest in the Senior Rust Engineer position at Meridian Software. Over the past six years, I have designed fast, resilient systems and desktop tools with an emphasis on small binary footprints, predictable performance, and thoughtful user experience.",
        "أكتب للتعبير عن اهتمامي القوي بوظيفة مهندس Rust أول في Meridian Software. على مدى السنوات الست الماضية صممت أنظمة وأدوات سطح مكتب سريعة ومرنة مع تركيز على بصمات ثنائية صغيرة وأداء متوقع وتجربة مستخدم مدروسة.",
        "می‌نویسم تا علاقه شدید خود را به موقعیت مهندس ارشد Rust در Meridian Software ابراز کنم. در شش سال گذشته سامانه‌ها و ابزارهای دسکتاپ سریع و پایداری طراحی کرده‌ام با تأکید بر حجم دودویی کوچک، کارایی قابل پیش‌بینی و تجربه کاربری سنجیده.",
        "دەنووسم بۆ دەربڕینی ئارەزووی بەهێزم بۆ پۆستی ئەندازیاری باڵای Rust لە Meridian Software. لە شەش ساڵی ڕابردوودا سیستەم و ئامرازی دەسکتۆپی خێرا و خۆڕاگرم دیزاین کردووە بە سەرنجدان بە قەبارەی باینەریی بچووک، کارایی پێشبینیکراو و ئەزموونی بەکارهێنەری بیرلێکراوە.",
        "Dinivîsim da ku eleqeya xwe ya xurt ji bo pozîsyona Endezyarê Rust ê Bilind li Meridian Software diyar bikim. Di şeş salên borî de min sîstem û amûrên sermaseyê yên bilez û berxwedêr sêwirandine bi balkişandina ser mezinahiya binary ya biçûk, performansa pêşbînîkirî û ezmûna bikarhêner a bi baldarî.",
    ),
    (
        "I would welcome the opportunity to discuss how my background aligns with Meridian's upcoming roadmap. Thank you for your time and consideration.",
        "يسرّني مناقشة كيفية توافق خلفيتي مع خارطة طريق Meridian القادمة. شكراً لوقتكم واهتمامكم.",
        "خوشحال می‌شوم درباره چگونگی همسویی پیشینه‌ام با نقشه راه پیش روی Meridian گفت‌وگو کنیم. از وقت و توجه شما سپاسگزارم.",
        "خۆشحاڵ دەبم گفتوگۆ بکەین لەسەر ئەوەی پاشخانەکەم چۆن لەگەڵ نەخشەڕێی داهاتووی Meridian دەگونجێت. سوپاس بۆ کات و سەرنجتان.",
        "Ez ê kêfxweş bibim ku em gotûbêj bikin ka paşxaneya min çawa bi nexşerêya pêşerojê ya Meridian re li hev dike. Ji bo dem û bala we spas.",
    ),
    (
        "ID: PB-2026-0042",
        "المعرّف: PB-2026-0042",
        "شناسه: PB-2026-0042",
        "ناسنامە: PB-2026-0042",
        "Nasname: PB-2026-0042",
    ),
    (
        "IN WITNESS WHEREOF, the parties have executed this Agreement as of the Effective Date.",
        "وإشهاداً على ذلك، نفّذ الطرفان هذه الاتفاقية اعتباراً من تاريخ النفاذ.",
        "در تأیید این امر، طرف‌ها این توافق‌نامه را از تاریخ اجرا امضا کرده‌اند.",
        "وەک گەواهیدان لەسەر ئەمە، لایەنەکان ئەم ڕێککەوتنەیان لە بەرواری کاراکردنەوە جێبەجێ کردووە.",
        "Di piştrastkirina vê de, aliyan ev Peyman ji Dîroka Derbasbûnê ve îmze kirine.",
    ),
    (
        "INVESTMENT SUMMARY",
        "ملخص الاستثمار",
        "خلاصه سرمایه‌گذاری",
        "پوختەی وەبەرهێنان",
        "KURTEYA VEHÊNERANÊ",
    ),
    ("INVOICE", "فاتورة", "فاکتور", "پسوڵە", "FATÛRE"),
    (
        "In recognition of outstanding dedication, technical craftsmanship, and meaningful contribution to the Open Systems Engineering Program completed with distinction in December 2026.",
        "تقديراً للتفاني المتميز والحرفية التقنية والمساهمة ذات المعنى في برنامج هندسة الأنظمة المفتوحة المكتمل بامتياز في كانون الأول 2026.",
        "به پاس فداکاری برجسته، مهارت فنی و مشارکت معنادار در برنامه مهندسی سامانه‌های باز که در دسامبر 2026 با امتیاز به پایان رسید.",
        "وەک ڕێزلێنانێک بۆ خۆتەرخانکردنی نایاب، لێهاتوویی تەکنیکی و بەشداریی واتادار لە بەرنامەی ئەندازیاریی سیستەمە کراوەکاندا کە لە کانوونی یەکەمی 2026 بە نایابی تەواو بوو.",
        "Wek naskirina fedakariya berbiçav, hunermendiya teknîkî û beşdariya watedar di Bernameya Endezyariya Sîstemên Vekirî de ku di Kanûna Pêşîn 2026 de bi serdestî qediya.",
    ),
    (
        "In-person & Livestream",
        "حضوري وبث مباشر",
        "حضوری و پخش زنده",
        "ئامادەبوون و پەخشی ڕاستەوخۆ",
        "Bi amadebûn û weşana zindî",
    ),
    (
        "Includes lunch break",
        "يشمل استراحة غداء",
        "شامل استراحت ناهار",
        "پشووی نیوەڕۆ لەخۆدەگرێت",
        "Navbera firavînê tê de ye",
    ),
    (
        "Invoice #",
        "رقم الفاتورة",
        "شماره فاکتور",
        "ژمارەی پسوڵە",
        "Hejmar",
    ),
    (
        "Invoice INV-2026-001",
        "فاتورة INV-2026-001",
        "فاکتور INV-2026-001",
        "پسوڵە INV-2026-001",
        "Fatûre INV-2026-001",
    ),
    (
        "Issued",
        "تاريخ الإصدار",
        "تاریخ صدور",
        "بەرواری دەرچوون",
        "Derxistin",
    ),
    (
        "January 23, 2027",
        "23 كانون الثاني 2027",
        "23 ژانویه 2027",
        "23/01/2027",
        "23/01/2027",
    ),
    (
        "January 7, 2027 at 10:00 AM  •  v1.2 Kickoff & Feedback Review",
        "7 كانون الثاني 2027 الساعة 10:00 صباحاً  •  انطلاق v1.2 ومراجعة الملاحظات",
        "7 ژانویه 2027 ساعت 10:00 صبح  •  آغاز v1.2 و بازبینی بازخورد",
        "7ی کانوونی دووەمی 2027 کاتژمێر 10:00ی بەیانی  •  دەستپێکی v1.2 و پێداچوونەوەی تێبینییەکان",
        "7ê Çileya Paşîn 2027 saet 10:00  •  Destpêka v1.2 û nirxandina nerînan",
    ),
    (
        "KEY DECISIONS",
        "قرارات رئيسية",
        "تصمیم‌های کلیدی",
        "بڕیارە سەرەکییەکان",
        "BIRYARÊN SEREKE",
    ),
    ("LANGUAGES", "اللغات", "زبان‌ها", "زمانەکان", "ZIMAN"),
    ("LOCATION", "الموقع", "مکان", "شوێن", "CIH"),
    (
        "Localization",
        "التوطين",
        "بومی‌سازی",
        "ناوخۆیی‌سازی",
        "Herêmîkirin",
    ),
    (
        "Lunch & Open-Source Maintainer Booths",
        "غداء وأجنحة مشرفي المصادر المفتوحة",
        "ناهار و غرفه‌های نگهدارندگان متن‌باز",
        "نیوەڕۆ و کوشکەکانی سەرپەرشتیارانی سەرچاوەکراوە",
        "Firavîn û standên rêvebirên çavkaniya vekirî",
    ),
    (
        "MUTUAL NON-DISCLOSURE AGREEMENT",
        "اتفاقية عدم إفصاح متبادلة",
        "توافق‌نامه عدم افشای متقابل",
        "ڕێککەوتنی ئاشکرانەکردنی دوولایەنە",
        "PEYMANA NE-EŞKEREKIRINA HEVBEŞ",
    ),
    (
        "Main Auditorium",
        "القاعة الرئيسية",
        "تالار اصلی",
        "هۆڵی سەرەکی",
        "Salona Sereke",
    ),
    (
        "Meet Maintainers",
        "قابل المشرفين",
        "با نگهدارندگان دیدار کنید",
        "سەرپەرشتیاران ببینە",
        "Bi rêvebiran re hevdîtin",
    ),
    (
        "Meeting Notes",
        "ملاحظات الاجتماع",
        "یادداشت‌های جلسه",
        "تێبینییەکانی کۆبوونەوە",
        "Têbîniyên Civînê",
    ),
    (
        "Mentored 5 engineers across backend API design, profiling, and security hardening reviews.",
        "أشرفت على 5 مهندسين في تصميم واجهات الخلفية وقياس الأداء ومراجعات التحصين الأمني.",
        "5 مهندس را در طراحی API پشتیبان، سنجش کارایی و بازبینی‌های سخت‌سازی امنیتی راهنمایی کردم.",
        "ڕێنمایی 5 ئەندازیارم کرد لە دیزاینی APIی پشتەوە، پێوانی کارایی و پێداچوونەوەی بەهێزکردنی ئاسایش.",
        "Rêberiya 5 endezyaran kir di sêwirandina APIya paşxaneyê, pîvana performansê û nirxandinên hişkkirina ewlehiyê de.",
    ),
    (
        "Mutual Non-Disclosure Agreement",
        "اتفاقية عدم إفصاح متبادلة",
        "توافق‌نامه عدم افشای متقابل",
        "ڕێککەوتنی ئاشکرانەکردنی دوولایەنە",
        "Peymana Ne-Eşkerekirina Hevbeş",
    ),
    (
        "NEXT MEETING:",
        "الاجتماع التالي:",
        "جلسه بعدی:",
        "کۆبوونەوەی داهاتوو:",
        "CIVÎNA DIN:",
    ),
    (
        "Name, Title & Date",
        "الاسم والمنصب والتاريخ",
        "نام، سمت و تاریخ",
        "ناو، پۆست و بەروار",
        "Nav, Peywir û Dîrok",
    ),
    ("OFFICIAL", "رسمي", "رسمی", "فەرمی", "FERMÎ"),
    ("OWNER", "المسؤول", "مسئول", "خاوەن", "XWEDÎ"),
    (
        "Obligations under Section 2 do not apply to information that becomes publicly available without breach, was rightfully known prior to disclosure, is independently developed without use of Confidential Information, or is required to be disclosed by law.",
        "لا تنطبق الالتزامات بموجب البند 2 على المعلومات التي تصبح علنية دون خرق، أو كانت معروفة بحق قبل الإفصاح، أو طُوّرت مستقلاً دون استخدام المعلومات السرية، أو يقتضي القانون الإفصاح عنها.",
        "تعهدات بخش 2 بر اطلاعاتی که بدون نقض عمومی می‌شود، پیش از افشا به‌حق دانسته شده، بدون استفاده از اطلاعات محرمانه به‌طور مستقل توسعه یافته، یا قانون افشای آن را لازم می‌کند، اعمال نمی‌شود.",
        "پابەندبوونەکانی بەشی 2 ناچنە سەر ئەو زانیارییانەی بەبێ پێشێلکردن دەبنە گشتی، پێش ئاشکراکردن بە ماف زانراون، بە سەربەخۆیی بەبێ بەکارهێنانی زانیاریی نهێنی پەرەیان پێدراوە، یان یاسا ئاشکراکردنیان دەخوازێت.",
        "Berpirsiyariyên Beşa 2 ji bo agahiyên ku bêyî binpêkirinê dibin gişteyî, berî eşkerekirinê bi maf dihatin zanîn, bêyî bikaranîna Agahiyên Veşartî bi serbixwe hatine pêşxistin, an qanûn eşkerekirina wan dixwaze, derbas nabin.",
    ),
    (
        "Offline Document Workflow Upgrade",
        "ترقية سير عمل المستندات دون اتصال",
        "ارتقای گردش‌کار اسناد آفلاین",
        "بەرزکردنەوەی ڕەوتی کاری بەڵگەنامە بەبێ ئینتەرنێت",
        "Nûkirina herika xebata belgeyan a bêînternet",
    ),
    (
        "Open-Source Systems, Pure Rust & Local-First Software",
        "أنظمة مفتوحة المصدر وRust نقي وبرمجيات محلية أولاً",
        "سامانه‌های متن‌باز، Rust خالص و نرم‌افزار محلی‌محور",
        "سیستەمی سەرچاوەکراوە، Rustی پاک و نەرمەکاڵای ناوخۆیی-یەکەم",
        "Sîstemên çavkaniya vekirî, Rust a paqij û nermalaya herêmî-pêşîn",
    ),
    (
        "Opening Keynote: Fast Local-First Apps",
        "كلمة الافتتاح: تطبيقات محلية أولاً سريعة",
        "سخنرانی افتتاحیه: برنامه‌های سریع محلی‌محور",
        "وتاری دەستپێک: بەرنامە خێراکانی ناوخۆیی-یەکەم",
        "Axaftina vekirinê: Sepanên bilez ên herêmî-pêşîn",
    ),
    ("PARTY A", "الطرف الأول", "طرف الف", "لایەنی یەکەم", "ALIYÊ A"),
    ("PARTY B", "الطرف الثاني", "طرف ب", "لایەنی دووەم", "ALIYÊ B"),
    (
        "PAYMENT INSTRUCTIONS",
        "تعليمات الدفع",
        "دستورالعمل پرداخت",
        "ڕێنماییەکانی پارەدان",
        "RÊBERIYA DAYÎNÊ",
    ),
    ("PHASE", "المرحلة", "مرحله", "قۆناغ", "QONAX"),
    ("PROFILE", "النبذة", "معرفی", "پڕۆفایل", "PROFÎL"),
    (
        "PROGRAM DIRECTOR",
        "مدير البرنامج",
        "مدیر برنامه",
        "بەڕێوەبەری بەرنامە",
        "RÊVEBIRÊ BERNAMÊ",
    ),
    ("PROJECT", "المشروع", "پروژه", "پڕۆژە", "PROJE"),
    (
        "PROJECT PROPOSAL",
        "مقترح مشروع",
        "پیشنهاد پروژه",
        "پێشنیاری پڕۆژە",
        "PÊŞNIYARA PROJEYÊ",
    ),
    (
        "PROUDLY PRESENTED TO",
        "تُقدَّم بفخر إلى",
        "با افتخار تقدیم می‌شود به",
        "بە شانازییەوە پێشکەش دەکرێت بە",
        "BI SERBILINDÎ TÊ PÊŞKÊŞKIRIN BO",
    ),
    (
        "Page 1 of 1",
        "صفحة 1 من 1",
        "صفحه 1 از 1",
        "پەڕە 1 لە 1",
        "Rûpel 1 ji 1",
    ),
    (
        "Panel: Shipping Tiny Cross-Platform Tools",
        "جلسة: إطلاق أدوات صغيرة متعددة المنصات",
        "نشست: انتشار ابزارهای کوچک چندسکویی",
        "پانێڵ: بڵاوکردنەوەی ئامرازی بچووکی فرەپلاتفۆرم",
        "Panel: Weşandina amûrên biçûk ên pirplatform",
    ),
    (
        "Partnered with design to ship accessible keyboard-first workflows and dark mode support.",
        "شاركت التصميم لإطلاق سير عمل ميسّر بلوحة المفاتيح أولاً ودعم الوضع الداكن.",
        "با تیم طراحی همکاری کردم تا گردش‌کارهای دسترس‌پذیر با اولویت صفحه‌کلید و پشتیبانی از حالت تیره منتشر شود.",
        "لەگەڵ دیزاین هاوبەشیم کرد بۆ بڵاوکردنەوەی ڕەوتی کاری دەستڕاگەیشتوو بە کیبۆرد-یەکەم و پشتگیریی دۆخی تاریک.",
        "Bi sêwiranê re hevkarî kir ji bo weşandina herikên xebatê yên gihîştî bi klavyeyê-pêşîn û piştgiriya moda tarî.",
    ),
    (
        "Performance Tuning & QA Sprint",
        "ضبط الأداء وجولة ضمان الجودة",
        "بهینه‌سازی کارایی و دوره تضمین کیفیت",
        "ڕێکخستنی کارایی و خولی دڵنیایی کوالێتی",
        "Performans û piştrastkirina kalîteyê",
    ),
    ("Platform", "المنصة", "سکو", "پلاتفۆرم", "Platforma"),
    (
        "Pragmatic engineer focused on fast, reliable, offline-capable software. Experienced leading small product teams from architecture through shipping cross-platform desktop and backend services.",
        "مهندس عملي يركز على برمجيات سريعة وموثوقة تعمل دون اتصال. خبرة في قيادة فرق منتجات صغيرة من البنية حتى إطلاق خدمات سطح مكتب وخلفية متعددة المنصات.",
        "مهندسی عمل‌گرا با تمرکز بر نرم‌افزار سریع، مطمئن و قابل استفاده آفلاین. تجربه رهبری تیم‌های کوچک محصول از معماری تا انتشار خدمات دسکتاپ و پشتیبان چندسکویی.",
        "ئەندازیارێکی پراکتیکی کە سەرنج دەداتە نەرمەکاڵای خێرا، متمانەپێکراو و کارا بەبێ ئینتەرنێت. ئەزموونی سەرکردایەتیی تیمە بچووکەکانی بەرهەم لە بیناسازییەوە تا بڵاوکردنەوەی خزمەتگوزاریی دەسکتۆپ و پشتەوەی فرەپلاتفۆرم.",
        "Endezyarekî pratîk ku balê dide nermalaya bilez, pêbawer û bêînternet dixebite. Tecrûbeya rêberiya tîmên hilberê yên biçûk ji mîmariyê heta weşandina xizmetên sermase û paşxaneyê yên pirplatform.",
    ),
    (
        "Prepared for: Meridian Operations Team   •   Prepared by: Northstar Studio",
        "أُعدّ لـ: فريق عمليات Meridian   •   أعدّه: Northstar Studio",
        "تهیه‌شده برای: تیم عملیات Meridian   •   تهیه‌کننده: Northstar Studio",
        "ئامادەکراوە بۆ: تیمی کارەکانی Meridian   •   ئامادەکراوە لەلایەن: Northstar Studio",
        "Ji bo tîma operasyonên Meridian hatiye amadekirin   •   Ji aliyê Northstar Studio ve hatiye amadekirin",
    ),
    (
        "Printed Name & Title",
        "الاسم المطبوع والمنصب",
        "نام چاپی و سمت",
        "ناوی چاپکراو و پۆست",
        "Navê çapkirî û peywir",
    ),
    (
        "Product, Eng, Design",
        "المنتج، الهندسة، التصميم",
        "محصول، مهندسی، طراحی",
        "بەرهەم، ئەندازیاری، دیزاین",
        "Hilber, Endezyarî, Sêwirandin",
    ),
    (
        "Project Proposal",
        "مقترح مشروع",
        "پیشنهاد پروژه",
        "پێشنیاری پڕۆژە",
        "Pêşniyara Projeyê",
    ),
    (
        "Q1 Product & Release Sync",
        "مزامنة المنتج والإصدار للربع الأول",
        "همگام‌سازی محصول و انتشار سه‌ماهه اول",
        "هاوکاتکردنی بەرهەم و بڵاوکردنەوەی چارەکی یەکەم",
        "Hevdemkirina Hilber û Weşanê ya Çaryeka 1",
    ),
    (
        "QA Lead",
        "قائد ضمان الجودة",
        "سرپرست تضمین کیفیت",
        "سەرپەرشتیاری دڵنیایی کوالێتی",
        "Rêberê QA",
    ),
    ("QTY", "الكمية", "تعداد", "بڕ", "HEJMAR"),
    ("RATE", "السعر", "نرخ", "نرخ", "BUHA"),
    (
        "RE: Application for Senior Rust Engineer",
        "الموضوع: طلب وظيفة مهندس Rust أول",
        "موضوع: درخواست مهندس ارشد Rust",
        "بابەت: داواکاری بۆ ئەندازیاری باڵای Rust",
        "Mijar: Serlêdana Endezyarê Rust ê Bilind",
    ),
    (
        "REF PROP-2026-14   |   VALID UNTIL JANUARY 31, 2027",
        "المرجع PROP-2026-14   |   صالح حتى 31 كانون الثاني 2027",
        "مرجع PROP-2026-14   |   معتبر تا 31 ژانویه 2027",
        "سەرچاوە PROP-2026-14   |   کارایە تا 31ی کانوونی دووەمی 2027",
        "Referans PROP-2026-14   |   Heta 31ê Çileya Paşîn 2027 derbasdar e",
    ),
    (
        "Reference INV-2026-001 on your payment.",
        "اذكر المرجع INV-2026-001 في دفعتك.",
        "در پرداخت خود به مرجع INV-2026-001 اشاره کنید.",
        "لە پارەدانەکەتدا ئاماژە بە سەرچاوەی INV-2026-001 بکە.",
        "Di dayîna xwe de referansa INV-2026-001 nîşan bide.",
    ),
    (
        "Reserve your seat today",
        "احجز مقعدك اليوم",
        "امروز صندلی خود را رزرو کنید",
        "ئەمڕۆ کورسییەکەت حجز بکە",
        "Îro cihê xwe veqetîne",
    ),
    (
        "Responsive dark/light layouts and icons",
        "تخطيطات متجاوبة داكنة/فاتحة وأيقونات",
        "چیدمان‌های واکنش‌گرای تیره/روشن و نمادها",
        "ڕێکخستنی وەڵامدەرەوەی تاریک/ڕووناک و ئایکۆنەکان",
        "Rêkxistinên bersivdar ên tarî/ronahî û îkon",
    ),
    (
        "Resume - Alex Rivera",
        "السيرة الذاتية - Alex Rivera",
        "رزومه - Alex Rivera",
        "ژیاننامە - Alex Rivera",
        "Jiyanname - Alex Rivera",
    ),
    (
        "Review, profiling, and roadmap deliverable",
        "مراجعة وقياس أداء وخارطة طريق",
        "بازبینی، سنجش کارایی و نقشه راه",
        "پێداچوونەوە، پێوانی کارایی و نەخشەڕێ",
        "Nirxandin, pîvana performansê û nexşerê",
    ),
    (
        "Reviewed centered thesis titles and confirmed alignment anchors should stay centered during in-place edits.",
        "راجعنا عناوين الأطروحات الموسّطة وأكدنا بقاء مراسي المحاذاة موسّطة أثناء التحرير في المكان.",
        "عنوان‌های پایان‌نامه وسط‌چین را بازبینی کردیم و تأیید کردیم لنگرهای تراز هنگام ویرایش درجا باید وسط بمانند.",
        "ناونیشانە ناوەندییەکانی تێزەکەمان پێداچوونەوە کرد و دڵنیامان کردەوە کە لەنگەرەکانی ڕێکخستن دەبێت لە کاتی دەستکاریکردنی شوێنیدا لە ناوەند بمێننەوە.",
        "Sernavên tezê yên navendî nirxand û piştrast kir ku lengerên rêkxistinê divê di sererastkirinên li cih de navendî bimînin.",
    ),
    ("Rollout", "الإطلاق", "راه‌اندازی", "بڵاوکردنەوە", "Belavkirin"),
    (
        "Room 4B / Remote",
        "غرفة 4B / عن بُعد",
        "اتاق 4B / دورکاری",
        "ژووری 4B / لە دوورەوە",
        "Odeya 4B / Ji dûr ve",
    ),
    (
        "Run full smoke test across Windows & Linux builds",
        "تشغيل اختبار دخان كامل على بناءات ويندوز ولينكس",
        "اجرای آزمون دود کامل روی ساخت‌های ویندوز و لینوکس",
        "ئەنجامدانی تاقیکردنەوەی دووکەڵی تەواو لەسەر دروستکراوەکانی ویندۆز و لینوکس",
        "Xebitandina ceribandina dûmanê ya tevahî li ser avahiyên Windows û Linux",
    ),
    (
        "Run live onboarding session with admin runbooks and verification tests.",
        "تشغيل جلسة تأهيل حية مع أدلة إدارة واختبارات تحقق.",
        "اجرای جلسه آشنایی زنده با راهنماهای مدیریت و آزمون‌های بررسی.",
        "ئەنجامدانی دانیشتنی ناساندنی زیندوو بە ڕێبەری بەڕێوەبردن و تاقیکردنەوەی پشتڕاستکردنەوە.",
        "Xebitandina rûniştina nasandinê ya zindî bi rêberên rêveberiyê û ceribandinên piştrastkirinê.",
    ),
    (
        "Runbooks, build guide, and Q&A session",
        "أدلة تشغيل ودليل بناء وجلسة أسئلة",
        "راهنماهای اجرا، راهنمای ساخت و جلسه پرسش و پاسخ",
        "ڕێبەری کارپێکردن، ڕێبەری دروستکردن و دانیشتنی پرسیار و وەڵام",
        "Rêberên xebitandinê, rêbera avakirinê û rûniştina pirs û bersivan",
    ),
    (
        "Rust & Systems",
        "Rust والأنظمة",
        "Rust و سامانه‌ها",
        "Rust و سیستەمەکان",
        "Rust û Sîstem",
    ),
    ("SCHEDULE", "الجدول", "برنامه", "خشتە", "BERNAME"),
    (
        "SCOPE & DELIVERABLES",
        "النطاق والمخرجات",
        "دامنه و تحویل‌دادنی‌ها",
        "مەودا و دەرهێنراوەکان",
        "QAD Û TESLÎM",
    ),
    (
        "SELECTED PROJECTS",
        "مشاريع مختارة",
        "پروژه‌های منتخب",
        "پڕۆژە هەڵبژێردراوەکان",
        "PROJEYÊN HILBIJARTÎ",
    ),
    (
        "SQL & Storage",
        "SQL والتخزين",
        "SQL و ذخیره‌سازی",
        "SQL و هەڵگرتن",
        "SQL û Embarkirin",
    ),
    (
        "San Francisco, CA",
        "سان فرانسيسكو، كاليفورنيا",
        "سان‌فرانسیسکو، کالیفرنیا",
        "سان فرانسیسکۆ، کالیفۆرنیا",
        "San Francisco, Kalîforniya",
    ),
    (
        "Saturday, Dec 26",
        "السبت، 26 كانون الأول",
        "شنبه، 26 دسامبر",
        "شەممە، 26ی کانوونی یەکەم",
        "Şemî, 26ê Kanûna Pêşîn",
    ),
    (
        "Senior Systems & Full-Stack Software Engineer",
        "مهندس أنظمة وبرمجيات متكامل أول",
        "مهندس ارشد سامانه‌ها و نرم‌افزار فول‌استک",
        "ئەندازیاری باڵای سیستەم و نەرمەکاڵای تەواو",
        "Endezyarê Sîstem û Nermalaya Tevahî yê Bilind",
    ),
    (
        "Senior Systems & Software Engineer",
        "مهندس أنظمة وبرمجيات أول",
        "مهندس ارشد سامانه‌ها و نرم‌افزار",
        "ئەندازیاری باڵای سیستەم و نەرمەکاڵا",
        "Endezyarê Sîstem û Nermalayê yê Bilind",
    ),
    (
        "Senior Systems Engineer",
        "مهندس أنظمة أول",
        "مهندس ارشد سامانه‌ها",
        "ئەندازیاری باڵای سیستەم",
        "Endezyarê Sîsteman ê Bilind",
    ),
    ("Signature", "التوقيع", "امضا", "واژۆ", "Îmze"),
    (
        "Sincerely,",
        "مع خالص التقدير،",
        "با احترام،",
        "بە ڕێزەوە،",
        "Bi rêzdarî,",
    ),
    (
        "Single-binary telemetry inspector in Rust with zero external runtime dependencies.",
        "مفتش قياس عن بُعد بثنائي واحد في Rust بلا أي تبعيات تشغيل خارجية.",
        "بازرس تله‌متری تک‌دودویی در Rust بدون هیچ وابستگی اجرایی خارجی.",
        "پشکنەری پێوانی دوور بە یەک باینەری لە Rust بەبێ هیچ وابەستەییەکی کارپێکردنی دەرەکی.",
        "Kontrolkerê telemetrîyê yê yek-binary di Rust de bêyî tu girêdayîbûna xebitandinê ya derveyî.",
    ),
    (
        "Software Engineer II",
        "مهندس برمجيات ثانٍ",
        "مهندس نرم‌افزار 2",
        "ئەندازیاری نەرمەکاڵا 2",
        "Endezyarê Nermalayê II",
    ),
    (
        "Spanish  •  Professional",
        "الإسبانية  •  احترافية",
        "اسپانیایی  •  حرفه‌ای",
        "ئیسپانی  •  پیشەیی",
        "Spanî  •  Pîşeyî",
    ),
    (
        "Staff Engineer",
        "مهندس رئيسي",
        "مهندس ارشد",
        "ئەندازیاری سەرەکی",
        "Endezyarê Sereke",
    ),
    (
        "Subtotal",
        "المجموع الفرعي",
        "جمع جزء",
        "کۆی لاوەکی",
        "Binkom",
    ),
    ("TASK", "المهمة", "وظیفه", "ئەرک", "ERK"),
    (
        "TEAM MEETING NOTES",
        "ملاحظات اجتماع الفريق",
        "یادداشت‌های جلسه تیم",
        "تێبینییەکانی کۆبوونەوەی تیم",
        "TÊBÎNIYÊN CIVÎNA TÎMÊ",
    ),
    (
        "TECH SUMMIT",
        "قمة التقنية",
        "اجلاس فناوری",
        "لوتکەی تەکنەلۆژیا",
        "CIVÎNA TEKNOLOJIYÊ",
    ),
    ("TIME", "الوقت", "زمان", "کات", "DEM"),
    (
        "TIMELINE (6 WEEKS)",
        "الجدول الزمني (6 أسابيع)",
        "زمان‌بندی (6 هفته)",
        "خشتەی کات (6 هەفتە)",
        "XETA DEMÊ (6 HEFTE)",
    ),
    ("TOOLKIT", "الأدوات", "ابزارها", "ئامرازەکان", "AMÛR"),
    (
        "TOTAL DUE",
        "المبلغ المستحق",
        "مبلغ قابل پرداخت",
        "کۆی پێویستە بدرێت",
        "TEVAHIYA DAYÎNÊ",
    ),
    (
        "TOTAL PROJECT INVESTMENT",
        "إجمالي استثمار المشروع",
        "مجموع سرمایه‌گذاری پروژه",
        "کۆی وەبەرهێنانی پڕۆژە",
        "TEVAHIYA VEHÊNERANA PROJEYÊ",
    ),
    (
        "Talk directly with authors of open-source Rust and web projects.",
        "تحدث مباشرة مع مؤلفي مشاريع Rust والويب مفتوحة المصدر.",
        "مستقیم با نویسندگان پروژه‌های متن‌باز Rust و وب صحبت کنید.",
        "ڕاستەوخۆ لەگەڵ نووسەرانی پڕۆژەکانی Rust و وێبی سەرچاوەکراوە قسە بکە.",
        "Rasterast bi nivîskarên projeyên Rust û webê yên çavkaniya vekirî re biaxive.",
    ),
    (
        "Tax (10%)",
        "الضريبة (10%)",
        "مالیات (10٪)",
        "باج (10٪)",
        "Bac (10%)",
    ),
    (
        "Template Library",
        "مكتبة القوالب",
        "کتابخانه قالب‌ها",
        "کتێبخانەی قاڵبەکان",
        "Pirtûkxaneya Şablonan",
    ),
    (
        "Thank you for your business. Questions? Reply to billing@northstar.studio.",
        "شكراً لتعاملكم معنا. أسئلة؟ ردّوا على billing@northstar.studio.",
        "از همکاری شما سپاسگزاریم. پرسشی دارید؟ به billing@northstar.studio پاسخ دهید.",
        "سوپاس بۆ مامەڵەکردنتان لەگەڵمان. پرسیارتان هەیە؟ وەڵامی billing@northstar.studio بدەنەوە.",
        "Ji bo karê we spas. Pirs hene? Bersiva billing@northstar.studio bidin.",
    ),
    (
        "The Receiving Party agrees to:",
        "يوافق الطرف المتلقي على:",
        "طرف دریافت‌کننده موافقت می‌کند که:",
        "لایەنی وەرگر ڕازی دەبێت بە:",
        "Aliyê Wergir qebûl dike ku:",
    ),
    (
        "This Agreement remains in effect for two (2) years from the Effective Date, and confidentiality obligations survive for three (3) years after termination. Upon written request, the Receiving Party shall promptly return or destroy all Confidential Information.",
        "تبقى هذه الاتفاقية نافذة لسنتين (2) من تاريخ النفاذ، وتبقى التزامات السرية ثلاث (3) سنوات بعد الإنهاء. وعند طلب كتابي يعيد الطرف المتلقي فوراً كل المعلومات السرية أو يتلفها.",
        "این توافق‌نامه دو (2) سال از تاریخ اجرا معتبر می‌ماند و تعهدات محرمانگی سه (3) سال پس از پایان باقی می‌مانند. بنا به درخواست کتبی، طرف دریافت‌کننده باید بی‌درنگ همه اطلاعات محرمانه را بازگرداند یا نابود کند.",
        "ئەم ڕێککەوتنە بۆ دوو (2) ساڵ لە بەرواری کاراکردنەوە کارا دەمێنێتەوە، و پابەندبوونەکانی نهێنیپارێزی سێ (3) ساڵ دوای کۆتاییهاتن دەمێننەوە. لەسەر داواکاریی نووسراو، لایەنی وەرگر دەبێت دەستبەجێ هەموو زانیارییە نهێنییەکان بگەڕێنێتەوە یان لەناوببات.",
        "Ev Peyman du (2) salan ji Dîroka Derbasbûnê ve derbasdar dimîne, û berpirsiyariyên veşartiyê sê (3) salan piştî bidawîbûnê dimînin. Li ser daxwaza nivîskî, Aliyê Wergir divê tavilê hemû Agahiyên Veşartî vegerîne an tune bike.",
    ),
    (
        "This Agreement shall be governed by and construed in accordance with the laws of [Jurisdiction], without regard to its conflict-of-laws principles.",
        "تخضع هذه الاتفاقية وتُفسَّر وفقاً لقوانين [الاختصاص القضائي]، دون اعتبار لمبادئ تنازع القوانين فيها.",
        "این توافق‌نامه تابع قوانین [حوزه قضایی] است و مطابق آن تفسیر می‌شود، بدون توجه به اصول تعارض قوانین آن.",
        "ئەم ڕێککەوتنە دەکەوێتە ژێر یاساکانی [دەسەڵاتی دادوەری] و بەپێی ئەوان ڕاڤە دەکرێت، بەبێ ڕەچاوکردنی بنەماکانی ناکۆکیی یاساکان.",
        "Ev Peyman dê li gorî qanûnên [Dadgehê] be rêvebirin û şîrovekirin, bêyî ku prensîbên nakokiya qanûnan bên berçavgirtin.",
    ),
    (
        "This Mutual Non-Disclosure Agreement (the \"Agreement\") is entered into by and between the parties identified below for the purpose of evaluating a potential business or technical collaboration (the \"Purpose\").",
        "تُبرم اتفاقية عدم الإفصاح المتبادلة هذه («الاتفاقية») بين الطرفين المحددين أدناه لغرض تقييم تعاون تجاري أو تقني محتمل («الغرض»).",
        "این توافق‌نامه عدم افشای متقابل («توافق‌نامه») میان طرف‌های مشخص‌شده در زیر برای ارزیابی همکاری تجاری یا فنی احتمالی («هدف») منعقد می‌شود.",
        "ئەم ڕێککەوتنی ئاشکرانەکردنی دوولایەنەیە («ڕێککەوتن») لە نێوان ئەو لایەنانەدا دەبەسترێت کە لە خوارەوە دیاریکراون بە مەبەستی هەڵسەنگاندنی هاوکارییەکی بازرگانی یان تەکنیکیی ئەگەری («مەبەست»).",
        "Ev Peymana Ne-Eşkerekirina Hevbeş («Peyman») di navbera aliyên li jêr hatine diyarkirin de ji bo nirxandina hevkariyeke bazirganî an teknîkî ya gengaz («Armanc») tê girêdan.",
    ),
    (
        "This proposal outlines a 6-week engagement to modernize Meridian's internal PDF review, signing, and archival process using a fast local-first desktop toolset. Goals include removing cloud subscription dependencies, standardizing templates, and cutting document turnaround time.",
        "يصف هذا المقترح عملاً لستة أسابيع لتحديث عملية مراجعة PDF والتوقيع والأرشفة الداخلية في Meridian بأدوات سطح مكتب سريعة محلية أولاً. تشمل الأهداف إزالة تبعيات اشتراكات السحابة وتوحيد القوالب وتقليص زمن إنجاز المستندات.",
        "این پیشنهاد همکاری شش‌هفته‌ای را برای نوسازی فرایند داخلی بازبینی، امضا و بایگانی PDF در Meridian با ابزار دسکتاپ سریع محلی‌محور شرح می‌دهد. هدف‌ها شامل حذف وابستگی به اشتراک ابری، استانداردسازی قالب‌ها و کاهش زمان انجام اسناد است.",
        "ئەم پێشنیارە کارێکی شەش هەفتەیی دەخاتەڕوو بۆ نوێکردنەوەی پرۆسەی ناوخۆیی پێداچوونەوە، واژۆکردن و ئەرشیفکردنی PDF لە Meridian بە ئامرازی دەسکتۆپی خێرای ناوخۆیی-یەکەم. ئامانجەکان بریتین لە لابردنی وابەستەیی بەشداریی هەور، ستانداردکردنی قاڵبەکان و کەمکردنەوەی کاتی تەواوکردنی بەڵگەنامەکان.",
        "Ev pêşniyar xebateke şeş-hefteyî diyar dike ji bo nûjenkirina pêvajoya navxweyî ya nirxandin, îmzekirin û arşîvkirina PDFê li Meridian bi amûrên sermaseyê yên bilez ên herêmî-pêşîn. Armanc rakirina girêdayîbûna abonetiya ewr, standardkirina şablonan û kêmkirina dema qedandina belgeyan in.",
    ),
    ("Training", "التدريب", "آموزش", "ڕاهێنان", "Perwerde"),
    (
        "Training & Handoff",
        "التدريب والتسليم",
        "آموزش و تحویل",
        "ڕاهێنان و ڕادەستکردن",
        "Perwerde û Radestkirin",
    ),
    (
        "TypeScript / Web",
        "TypeScript / الويب",
        "TypeScript / وب",
        "TypeScript / وێب",
        "TypeScript / Web",
    ),
    (
        "University of California",
        "جامعة كاليفورنيا",
        "دانشگاه کالیفرنیا",
        "زانکۆی کالیفۆرنیا",
        "Zanîngeha Kalîforniyayê",
    ),
    (
        "Update Windows installer hook for Default Apps",
        "تحديث خطاف مثبّت ويندوز للتطبيقات الافتراضية",
        "به‌روزرسانی هوک نصب‌کننده ویندوز برای برنامه‌های پیش‌فرض",
        "نوێکردنەوەی هووکی دامەزرێنەری ویندۆز بۆ بەرنامە بنەڕەتییەکان",
        "Nûkirina hoka sazkerê Windowsê ji bo sepanên xwerû",
    ),
    ("VENUE", "المكان", "محل برگزاری", "شوێن", "CIH"),
    (
        "Verified Windows Default Apps registration via per-user HKCU Capabilities and browser external-open guide.",
        "تحققنا من تسجيل تطبيقات ويندوز الافتراضية عبر HKCU Capabilities لكل مستخدم ودليل الفتح الخارجي للمتصفح.",
        "ثبت برنامه‌های پیش‌فرض ویندوز را از راه HKCU Capabilities هر کاربر و راهنمای باز کردن خارجی مرورگر بررسی کردیم.",
        "تۆمارکردنی بەرنامە بنەڕەتییەکانی ویندۆزمان پشتڕاست کردەوە لە ڕێگەی HKCU Capabilitiesی هەر بەکارهێنەرێک و ڕێبەری کردنەوەی دەرەکیی وێبگەڕ.",
        "Tomarkirina sepanên xwerû yên Windowsê bi HKCU Capabilities a her bikarhêner û rêbera vekirina derveyî ya gerokê piştrast kir.",
    ),
    (
        "Verify 18-language translation coverage",
        "التحقق من تغطية ترجمة 18 لغة",
        "بررسی پوشش ترجمه 18 زبان",
        "پشکنینی داپۆشینی وەرگێڕانی 18 زمان",
        "Kontrolkirina vegirtina wergera 18 zimanan",
    ),
    (
        "WHY ATTEND",
        "لماذا تحضر",
        "چرا شرکت کنید",
        "بۆچی ئامادە بیت",
        "ÇIMA BEŞDAR BIBÎ",
    ),
    ("Week 1", "الأسبوع 1", "هفته 1", "هەفتەی 1", "Hefteya 1"),
    ("Week 6", "الأسبوع 6", "هفته 6", "هەفتەی 6", "Hefteya 6"),
    (
        "Weeks 2-3",
        "الأسبوعان 2-3",
        "هفته‌های 2-3",
        "هەفتەکانی 2-3",
        "Hefteyên 2-3",
    ),
    (
        "Weeks 4-5",
        "الأسبوعان 4-5",
        "هفته‌های 4-5",
        "هەفتەکانی 4-5",
        "Hefteyên 4-5",
    ),
    (
        "Workflow Discovery",
        "اكتشاف سير العمل",
        "شناخت گردش‌کار",
        "دۆزینەوەی ڕەوتی کار",
        "Vedîtina herika xebatê",
    ),
    (
        "Workshop: Pure-Rust PDFs & WebAssembly",
        "ورشة: ملفات PDF بـRust نقي وWebAssembly",
        "کارگاه: PDFهای Rust خالص و WebAssembly",
        "وۆرکشۆپ: PDFی Rustی پاک و WebAssembly",
        "Atolye: PDFyên Rust a paqij û WebAssembly",
    ),
    (
        "Workshops, live demos, lightning talks, and community networking.",
        "ورش وعروض حية ومحاضرات خاطفة وتواصل مجتمعي.",
        "کارگاه‌ها، نمایش‌های زنده، سخنرانی‌های کوتاه و شبکه‌سازی جامعه.",
        "وۆرکشۆپ، نمایشکردنی زیندوو، وتاری خێرا و تۆڕبەندیی کۆمەڵگا.",
        "Atolyeyên xebatê, nîşandanên zindî, axaftinên bilez û torê civakê.",
    ),
    (
        "[Company A Legal Name]",
        "[الاسم القانوني للشركة الأولى]",
        "[نام قانونی شرکت الف]",
        "[ناوی یاسایی کۆمپانیای یەکەم]",
        "[Navê qanûnî yê Şirketa A]",
    ),
    (
        "[Company B Legal Name]",
        "[الاسم القانوني للشركة الثانية]",
        "[نام قانونی شرکت ب]",
        "[ناوی یاسایی کۆمپانیای دووەم]",
        "[Navê qanûnî yê Şirketa B]",
    ),
    (
        "[Street Address, City, Country]",
        "[عنوان الشارع، المدينة، البلد]",
        "[نشانی خیابان، شهر، کشور]",
        "[ناونیشانی شەقام، شار، وڵات]",
        "[Navnîşana kolanê, bajar, welat]",
    ),
    (
        "ap@meridian.example  •  PO-8841",
        "ap@meridian.example  •  أمر شراء PO-8841",
        "ap@meridian.example  •  سفارش خرید PO-8841",
        "ap@meridian.example  •  فەرمانی کڕین PO-8841",
        "ap@meridian.example  •  Fermana kirînê PO-8841",
    ),
    (
        "billing@northstar.studio  •  Tax ID 45-910283",
        "billing@northstar.studio  •  الرقم الضريبي \u{2066}45-910283\u{2069}",
        "billing@northstar.studio  •  شناسه مالیاتی \u{2066}45-910283\u{2069}",
        "billing@northstar.studio  •  ژمارەی باج \u{2066}45-910283\u{2069}",
        "billing@northstar.studio  •  Nasnameya bacê \u{2066}45-910283\u{2069}",
    ),
    (
        "protect such information using at least reasonable care and limit access to personnel with a need to know who are bound by confidentiality duties.",
        "حماية تلك المعلومات بعناية معقولة على الأقل وحصر الوصول على الموظفين المحتاجين للمعرفة والملزمين بواجبات السرية.",
        "حفاظت از آن اطلاعات با دست‌کم مراقبت معقول و محدود کردن دسترسی به کارکنانی که نیاز به دانستن دارند و به وظایف محرمانگی پایبندند.",
        "پاراستنی ئەو زانیارییانە بە لانیکەم چاودێریی گونجاو و سنووردارکردنی دەستڕاگەیشتن بۆ ئەو کارمەندانەی پێویستیان بە زانینە و پابەندن بە ئەرکەکانی نهێنیپارێزی.",
        "wan agahiyan bi kêmanî bi baldarîyeke maqûl biparêze û gihîştinê bi karmendên ku hewceyî zanînê ne û bi erkên veşartiyê ve girêdayî ne sînordar bike.",
    ),
    (
        "use Confidential Information solely to evaluate or carry out the Purpose;",
        "استخدام المعلومات السرية فقط لتقييم الغرض أو تنفيذه؛",
        "استفاده از اطلاعات محرمانه فقط برای ارزیابی یا اجرای هدف؛",
        "بەکارهێنانی زانیاریی نهێنی تەنها بۆ هەڵسەنگاندن یان جێبەجێکردنی مەبەست؛",
        "agahiyên veşartî tenê ji bo nirxandin an pêkanîna Armancê bi kar bîne;",
    ),
    (
        "•  Build releases locally and verify checksums before publishing to GitHub Releases.",
        "•  بناء الإصدارات محلياً والتحقق من البصمات قبل النشر على GitHub Releases.",
        "•  ساخت انتشارها به‌صورت محلی و بررسی چک‌سام‌ها پیش از انتشار در GitHub Releases.",
        "•  دروستکردنی بڵاوکراوەکان بە ناوخۆیی و پشکنینی چێکسەمەکان پێش بڵاوکردنەوە لە GitHub Releases.",
        "•  Avakirina weşanan bi herêmî û kontrolkirina checksuman berî weşandinê li GitHub Releases.",
    ),
    (
        "•  Keep Windows installer footprint near 5 MB by using pure-Rust helpers and SVG art.",
        "•  إبقاء حجم مثبّت ويندوز قرب 5 MB بمساعدات Rust نقية ورسوم SVG.",
        "•  نگه داشتن حجم نصب‌کننده ویندوز نزدیک 5 MB با کمک‌های Rust خالص و هنر SVG.",
        "•  هێشتنەوەی قەبارەی دامەزرێنەری ویندۆز لە نزیک 5 MB بە یارمەتیدەری Rustی پاک و هونەری SVG.",
        "•  Hêştina mezinahiya sazkerê Windowsê li nêzîkî 5 MB bi alîkarên Rust ên paqij û hunera SVG.",
    ),
    (
        "•  Mentored engineers on profiling, security hygiene, and clear code review.",
        "•  أشرفت على مهندسين في قياس الأداء ونظافة الأمان ومراجعة كود واضحة.",
        "•  مهندسان را در سنجش کارایی، بهداشت امنیتی و بازبینی روشن کد راهنمایی کردم.",
        "•  ڕێنمایی ئەندازیارانم کرد لە پێوانی کارایی، پاکوخاوێنیی ئاسایش و پێداچوونەوەی کۆدی ڕوون.",
        "•  Rêberiya endezyaran kir di pîvana performansê, paqijiya ewlehiyê û nirxandina kodê ya zelal de.",
    ),
    (
        "•  Reduced production memory footprint by 64% across core API services.",
        "•  خفضت بصمة ذاكرة الإنتاج بنسبة 64% عبر خدمات API الأساسية.",
        "•  ردپای حافظه تولید را در خدمات اصلی API به میزان 64٪ کاهش دادم.",
        "•  شوێنپێی بیرگەی بەرهەمهێنانم بە ڕێژەی 64٪ کەم کردەوە لە خزمەتگوزارییە سەرەکییەکانی API.",
        "•  Şopa bîra hilberînê di xizmetên API yên sereke de bi 64% kêm kir.",
    ),
    (
        "•  Ship full offline Word-style text editing and system font embedding in v1.1.4.",
        "•  إطلاق تحرير نص كامل دون اتصال بأسلوب Word وتضمين خط النظام في v1.1.4.",
        "•  انتشار ویرایش متن کامل آفلاین به سبک Word و جاسازی فونت سیستم در v1.1.4.",
        "•  بڵاوکردنەوەی دەستکاریکردنی دەقی تەواو بەبێ ئینتەرنێت بە شێوازی Word و جێگیرکردنی فۆنتی سیستەم لە v1.1.4.",
        "•  Weşandina sererastkirina nivîsa tevahî ya bêînternet bi şêwaza Word û bicîhkirina fonta sîstemê di v1.1.4 de.",
    ),
    (
        "•  Shipped cross-platform desktop releases with automated test coverage.",
        "•  أطلقت إصدارات سطح مكتب متعددة المنصات بتغطية اختبارات آلية.",
        "•  انتشارهای دسکتاپ چندسکویی را با پوشش آزمون خودکار منتشر کردم.",
        "•  بڵاوکراوەی دەسکتۆپی فرەپلاتفۆرمم بڵاو کردەوە بە داپۆشینی تاقیکردنەوەی خۆکار.",
        "•  Weşanên sermaseyê yên pirplatform bi vegirtina ceribandina otomatîk weşand.",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sorted_with_unique_english_keys() {
        for pair in TEMPLATE_STRINGS.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "unsorted or duplicate: {:?}",
                pair[0].0
            );
        }
    }

    #[test]
    fn every_language_covers_every_key() {
        // Key parity: all four translations exist, are non-empty, and
        // actually differ from the English source (proper nouns are not
        // in the table at all).
        for row in TEMPLATE_STRINGS {
            for translated in [row.1, row.2, row.3, row.4] {
                assert!(
                    !translated.trim().is_empty(),
                    "empty translation for {:?}",
                    row.0
                );
                // Clause labels and proper-noun/tech rows are legitimately
                // identical in Kurmanji (Latin script, same spelling).
                if !matches!(
                    row.0,
                    "(a)" | "(b)" | "Acme Cloud Systems  •  San Francisco" | "TypeScript / Web"
                ) {
                    assert_ne!(translated, row.0, "untranslated entry for {:?}", row.0);
                }
            }
        }
        assert!(TEMPLATE_STRINGS.len() >= 200, "table shrank unexpectedly");
    }

    #[test]
    fn locale_selection_and_english_fallback() {
        assert_eq!(TemplateStrings::for_locale("ar").t("INVOICE"), "فاتورة");
        assert_eq!(TemplateStrings::for_locale("fa-IR").t("INVOICE"), "فاکتور");
        assert_eq!(TemplateStrings::for_locale("ckb").t("INVOICE"), "پسوڵە");
        assert_eq!(TemplateStrings::for_locale("kmr").t("INVOICE"), "FATÛRE");
        // Untranslated locales fall back cleanly to the whole English
        // template, never a half-translated mix.
        for locale in ["en", "fr", "de-DE", ""] {
            let s = TemplateStrings::for_locale(locale);
            assert!(!s.is_localized());
            assert_eq!(s.t("INVOICE"), "INVOICE");
        }
        // Unknown keys pass through untouched in every language.
        assert_eq!(
            TemplateStrings::for_locale("ar").t("Northstar Studio LLC"),
            "Northstar Studio LLC"
        );
    }
}
