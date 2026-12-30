//! Right-to-left (Arabic/Hebrew) text-order repair for extracted PDF text.
//!
//! Most PDF producers store RTL glyphs in *visual* order (left-to-right as
//! drawn), so a plain content-stream extraction yields reversed Arabic:
//! "كتاب رسمي" comes out as "يمسر باتك". Some producers (including
//! Siber Paper's own writer) store a logical `/ToUnicode` mapping instead, so
//! their extraction is already in reading order and must not be flipped.
//!
//! [`fix_rtl_line`] distinguishes the two: Arabic presentation forms only
//! occur in visual-order text, and for standard codepoints a small
//! plausibility score (common words, definite-article prefixes, impossible
//! word-initial letters) decides which direction reads as Arabic. Ties keep
//! the original order, so already-logical text is left untouched.
//!
//! The conversion itself is the inverse of UAX #9 rule L2: assign embedding
//! levels with an RTL paragraph base, then reverse every maximal run at or
//! above each level from the highest down to 1. Reordering is its own
//! inverse given the same per-character levels, which keeps embedded
//! numbers, dates and Latin words intact instead of reversing them.

use unicode_bidi::{BidiClass, BidiInfo, Level};
use unicode_normalization::UnicodeNormalization;

/// True for characters whose strong direction is right-to-left.
fn is_strong_rtl(ch: char) -> bool {
    matches!(
        unicode_bidi::bidi_class(ch),
        BidiClass::R | BidiClass::AL | BidiClass::RLE | BidiClass::RLI
    )
}

fn is_strong_ltr(ch: char) -> bool {
    matches!(
        unicode_bidi::bidi_class(ch),
        BidiClass::L | BidiClass::LRE | BidiClass::LRI
    )
}

/// Arabic presentation forms (U+FB50–U+FDFF, U+FE70–U+FEFF) are shaped
/// glyphs; they only appear when a producer stored visual order.
pub fn has_presentation_forms(text: &str) -> bool {
    text.chars()
        .any(|c| ('\u{fb50}'..='\u{fdff}').contains(&c) || ('\u{fe70}'..='\u{feff}').contains(&c))
}

/// True if the text contains at least one strong RTL character.
pub fn has_rtl_chars(text: &str) -> bool {
    text.chars().any(is_strong_rtl)
}

/// True when RTL strong characters are at least as numerous as LTR ones.
pub fn is_rtl_dominant(text: &str) -> bool {
    let rtl = text.chars().filter(|&c| is_strong_rtl(c)).count();
    if rtl == 0 {
        return false;
    }
    let ltr = text.chars().filter(|&c| is_strong_ltr(c)).count();
    rtl >= ltr
}

const COMMON_WORDS: &[&str] = &[
    // Arabic
    "في",
    "من",
    "إلى",
    "الى",
    "على",
    "عن",
    "أن",
    "إن",
    "ان",
    "ما",
    "لا",
    "لم",
    "لن",
    "هو",
    "هي",
    "كان",
    "هذا",
    "هذه",
    "التي",
    "الذي",
    "مع",
    "بعد",
    "قبل",
    "عند",
    "لدى",
    "بين",
    "غير",
    "كل",
    "أي",
    "ذو",
    "ذات",
    "نحو",
    "يوم",
    "عام",
    "سنة",
    "شهر",
    "رقم",
    "تاريخ",
    // Persian (Farsi)
    "در",
    "به",
    "از",
    "که",
    "با",
    "را",
    "این",
    "است",
    "می",
    "برای",
    "آن",
    "های",
    "شود",
    "شده",
    "خود",
    "یک",
    "تا",
    "بر",
    "هم",
    "کرد",
    "گفت",
    "دارد",
    "بود",
    "شد",
    "نیز",
    "اما",
    "یا",
    "اگر",
    "چون",
    "ولی",
    "پس",
    "هر",
    "ما",
    "شما",
    "او",
    "من",
    "تو",
    "ایران",
    "تهران",
    "صفحه",
    "شماره",
    "نام",
    "متن",
    "کتاب",
    "فارسی",
    "فایل",
    "سال",
    "ماه",
    "روز",
    "توضیحات",
    "موضوع",
    "قرارداد",
    "گزارش",
    "شرکت",
    "بخش",
    "مورد",
    "کار",
    "باید",
    "تواند",
    "دیگر",
    "همه",
    "تنها",
    "بسیار",
    "طریق",
    "همچنان",
    "براساس",
    "همچنین",
    "توسط",
    "مربوط",
];

const RTL_BIGRAMS: &[&str] = &[
    // Arabic
    "ال", "لا", "ما", "في", "من", "لي", "يا", "ها", "ات", "ين", "ون", "ية", "مو", "اد", "عل", "لم",
    "لن", "هو", "هي", "كل", "بع", "عن", "ذا", "هذ", "كم", "نا", "هم", "تي", "ري", "دي", "سي", "بي",
    "قي", "عي", "شي", "حي", "تا", "اب", "مي", "فا", "تو", "ور", "رة", "مر", "حب", "سل", "ام", "يك",
    "جه", "يز", "طل", "قر", "كت", "مد", "شؤ", "مح", "تر", "مة", "سم", "رو", "وت", "با", "تك",
    // Persian (Farsi)
    "در", "بر", "از", "به", "را", "ها", "ان", "ار", "ام", "اه", "ای", "ست", "ند", "ید", "یم", "ود",
    "شد", "شت", "فت", "خت", "رد", "یر", "ین", "یش", "یز", "یک", "یه", "می", "نی", "کی", "گی", "پی",
    "چی", "که", "چه", "کر", "گر", "گذ", "نگ", "پژ", "رس", "سی", "تی", "دی", "ری", "لی", "فی", "شی",
    "هی", "بی", "کا", "سا", "نا", "دا", "پا", "چا", "گا", "وا", "کو", "شو", "نو", "دو", "بو", "پو",
    "گو",
];

fn score_rtl_morpheme(word: &str) -> i32 {
    if word.is_empty() || !word.chars().any(is_strong_rtl) {
        return 0;
    }
    let mut score = 0i32;
    if COMMON_WORDS.contains(&word) {
        score += 3;
    }
    let letters: Vec<char> = word.chars().collect();
    for pair in letters.windows(2) {
        let bigram: String = pair.iter().collect();
        if RTL_BIGRAMS.contains(&bigram.as_str()) {
            score += 1;
        }
    }
    score
}

/// Rough Arabic/Persian plausibility score: higher reads more like logical RTL text.
fn rtl_script_score(text: &str) -> i32 {
    let mut score = 0i32;
    for raw in
        text.split(|c: char| c.is_whitespace() || ".,;:!?،؛؟٪«»\"'()[]{}<>|/\\-–-".contains(c))
    {
        let word: String = raw
            .chars()
            .filter(|c| !('\u{064b}'..='\u{065f}').contains(c) && *c != '\u{0670}')
            .collect();
        if word.is_empty() || !word.chars().any(is_strong_rtl) {
            continue;
        }
        // Persian ZWNJ (U+200C) morphological cues before splitting.
        if word.contains('\u{200c}') {
            if word.starts_with("می\u{200c}") || word.starts_with("نمی\u{200c}") {
                score += 4;
            }
            if word.ends_with("\u{200c}یم") || word.ends_with("\u{200c}یمن") {
                score -= 4;
            }
            for suffix in [
                "\u{200c}ها",
                "\u{200c}های",
                "\u{200c}تر",
                "\u{200c}ترین",
                "\u{200c}ام",
                "\u{200c}ای",
                "\u{200c}اش",
                "\u{200c}اند",
                "\u{200c}ایم",
                "\u{200c}اید",
            ] {
                if word.ends_with(suffix) {
                    score += 3;
                    break;
                }
            }
            for rev_prefix in ["اه\u{200c}", "یاه\u{200c}", "رت\u{200c}", "نیرت\u{200c}"]
            {
                if word.starts_with(rev_prefix) {
                    score -= 3;
                    break;
                }
            }
            for part in word.split('\u{200c}') {
                score += score_rtl_morpheme(part);
            }
        } else {
            score += score_rtl_morpheme(&word);
        }

        if word.starts_with("ال") && word.chars().count() > 3 {
            score += 2;
        }
        if word.starts_with('آ') && word.chars().count() > 1 {
            score += 1;
        }
        // ة, ى and ۀ never begin a logical word; reversed text is full of them.
        if word.starts_with(['ة', 'ى', 'ۀ']) {
            score -= 3;
        }
        if word.ends_with(['ة', 'ى', 'ۀ']) {
            score += 1;
        }
        for suffix in ["ات", "ين", "ون", "ها", "هم", "كم", "نا", "ية"] {
            if word.ends_with(suffix) && word.chars().count() > suffix.chars().count() + 1 {
                score += 1;
                break;
            }
        }
        for suffix in [
            "های", "ها", "ترین", "ستان", "سازی", "شدن", "کردن", "دارد", "باشد", "است", "اند",
        ] {
            if word.ends_with(suffix) && word.chars().count() > suffix.chars().count() {
                score += 2;
                break;
            }
        }
        // Words rarely end in أ/إ/آ logically; reversed words often do
        // (أبيض -> ضيبأ).
        if word.ends_with(['أ', 'إ', 'آ']) {
            score -= 2;
        }
        // Word-final لا/لإ is the reversed definite article.
        if word.ends_with("لا") && word.chars().count() > 3 {
            score -= 2;
        }
    }
    score
}

fn mirror_brackets(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '(' => ')',
            ')' => '(',
            '[' => ']',
            ']' => '[',
            '{' => '}',
            '}' => '{',
            '<' => '>',
            '>' => '<',
            '«' => '»',
            '»' => '«',
            other => other,
        })
        .collect()
}

/// Convert one visual-order RTL line to logical order (inverse UAX #9 L2).
pub fn visual_to_logical(line: &str) -> String {
    // Fold presentation forms back to standard letters (per character, so
    // NFKC does not decompose standard letters like إ into base + mark
    // that reversal would then separate).
    let normalized: String = line
        .chars()
        .flat_map(|c| {
            if ('\u{fb50}'..='\u{fdff}').contains(&c) || ('\u{fe70}'..='\u{feff}').contains(&c) {
                // A ligature glyph (لا) is one visual unit; expanding it in
                // visual order means emitting its letters reversed, so the
                // line reversal restores logical order.
                let mut expanded: Vec<char> = c.nfkc().collect();
                if expanded.len() > 1 {
                    expanded.reverse();
                }
                expanded
            } else {
                vec![c]
            }
        })
        .collect();
    let info = BidiInfo::new(&normalized, Some(Level::rtl()));
    let mut chars: Vec<char> = normalized.chars().collect();
    let mut levels: Vec<u8> = Vec::with_capacity(chars.len());
    for (byte_idx, _) in normalized.char_indices() {
        levels.push(info.levels.get(byte_idx).map(|l| l.number()).unwrap_or(1));
    }
    if let Some(max_level) = levels.iter().max().copied() {
        for threshold in (1..=max_level).rev() {
            let mut i = 0;
            while i < chars.len() {
                if levels[i] >= threshold {
                    let start = i;
                    while i < chars.len() && levels[i] >= threshold {
                        i += 1;
                    }
                    chars[start..i].reverse();
                } else {
                    i += 1;
                }
            }
        }
    }
    let logical: String = chars.into_iter().collect();
    // NFC recomposes letters NFKC decomposed (إ، أ، آ) and canonically
    // orders combining marks that reversal separated from their base.
    mirror_brackets(&logical).nfc().collect()
}

/// Repair one extracted line if it is visual-order RTL; otherwise return it
/// unchanged. LTR-dominant lines keep their order, but embedded RTL runs
/// (an Arabic phrase inside an English sentence) are repaired in place.
pub fn fix_rtl_line(line: &str) -> String {
    if !line.chars().any(is_strong_rtl) {
        return line.to_string();
    }
    // A line whose first strong character is LTR with a substantial Latin
    // share is an LTR sentence carrying an Arabic phrase, not an Arabic
    // line ending in a Latin word.
    let first_strong_ltr = line
        .chars()
        .find(|&c| is_strong_rtl(c) || is_strong_ltr(c))
        .is_some_and(is_strong_ltr);
    let rtl_chars = line.chars().filter(|&c| is_strong_rtl(c)).count();
    let ltr_chars = line.chars().filter(|&c| is_strong_ltr(c)).count();
    let ltr_sentence = first_strong_ltr && ltr_chars * 4 >= rtl_chars + ltr_chars;
    if is_rtl_dominant(line) && !ltr_sentence {
        if has_presentation_forms(line) {
            return visual_to_logical(line);
        }
        let converted = visual_to_logical(line);
        // Only flip when the result reads clearly more like logical RTL; this
        // protects producers that already extract in logical order.
        if rtl_script_score(&converted) > rtl_script_score(line) {
            return converted;
        }
        return line.to_string();
    }
    fix_embedded_rtl_runs(line)
}

fn is_rtl_run_extender(c: char) -> bool {
    is_strong_rtl(c)
        || unicode_bidi::bidi_class(c) == BidiClass::NSM
        || matches!(
            c,
            '\u{200c}'
                | '\u{200d}'
                | '\u{200f}'
                | '\u{0640}'
                | '،'
                | '؛'
                | '؟'
                | '٪'
                | '\u{0660}'..='\u{0669}'
                | '\u{06f0}'..='\u{06f9}'
        )
}

fn fix_embedded_rtl_runs(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < chars.len() {
        if is_strong_rtl(chars[i]) {
            // Extend over RTL chars, combining marks, ZWNJ/ZWJ/RLM, Persian/Arabic
            // punctuation, digits, and spaces that sit between two RTL words.
            let start = i;
            let mut end = i;
            let mut j = i;
            while j < chars.len() {
                let c = chars[j];
                if is_rtl_run_extender(c) {
                    j += 1;
                    end = j;
                } else if c == ' '
                    && chars[j + 1..]
                        .iter()
                        .find(|&&n| n != ' ')
                        .is_some_and(|&n| is_rtl_run_extender(n))
                {
                    j += 1;
                } else {
                    break;
                }
            }
            let run: String = chars[start..end].iter().collect();
            out.push_str(&fix_rtl_line(&run));
            i = end;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// Normalize text for RTL-friendly search (Arabic/Persian letter equivalence,
/// presentation-form folding, Arabic-Indic and Persian digit folding, and
/// Arabic-script diacritic stripping) while preserving Latin combining marks
/// (such as Turkish dotted-I decomposition) and returning a byte offset map
/// back into `s`.
pub fn normalize_for_rtl_search(s: &str) -> (String, Vec<usize>) {
    let mut norm = String::with_capacity(s.len());
    let mut map = Vec::with_capacity(s.len() + 1);
    for (orig_idx, ch) in s.char_indices() {
        if ('\u{064b}'..='\u{065f}').contains(&ch) || ch == '\u{0670}' || ch == '\u{0640}' {
            continue;
        }
        let expanded: Vec<char> =
            if ('\u{fb50}'..='\u{fdff}').contains(&ch) || ('\u{fe70}'..='\u{feff}').contains(&ch) {
                ch.nfkc().collect()
            } else {
                vec![ch]
            };
        for ec in expanded {
            if ('\u{064b}'..='\u{065f}').contains(&ec) || ec == '\u{0670}' || ec == '\u{0640}' {
                continue;
            }
            let mapped = match ec {
                'ك' => 'ک',
                'ي' | 'ى' => 'ی',
                'ۀ' | 'ة' => 'ه',
                'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
                '\u{0660}'..='\u{0669}' => {
                    char::from_u32('0' as u32 + (ec as u32 - 0x0660)).unwrap_or(ec)
                }
                '\u{06f0}'..='\u{06f9}' => {
                    char::from_u32('0' as u32 + (ec as u32 - 0x06f0)).unwrap_or(ec)
                }
                other => other,
            };
            for lc in mapped.to_lowercase() {
                let before = norm.len();
                norm.push(lc);
                for _ in before..norm.len() {
                    map.push(orig_idx);
                }
            }
        }
    }
    map.push(s.len());
    (norm, map)
}

/// Repair every line of extracted text.
pub fn fix_rtl_text(text: &str) -> String {
    text.split('\n')
        .map(|line| fix_rtl_line(line.trim_end_matches('\r')))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presentation_forms_convert_to_logical() {
        // "كتاب رسمي" as shaped visual glyphs.
        let visual = "\u{fef3}\u{fee2}\u{feb3}\u{fead} \u{fe8f}\u{fe8e}\u{fe98}\u{fedb}";
        assert!(has_presentation_forms(visual));
        assert_eq!(fix_rtl_line(visual), "كتاب رسمي");
    }

    #[test]
    fn visual_standard_arabic_converts() {
        assert_eq!(
            fix_rtl_line("ةمرتحملا ةيرادإلا نوؤشلا ةيريدم ىلإ"),
            "إلى مديرية الشؤون الإدارية المحترمة"
        );
    }

    #[test]
    fn already_logical_arabic_is_untouched() {
        let logical = "إلى مديرية الشؤون الإدارية المحترمة";
        assert_eq!(fix_rtl_line(logical), logical);
        assert_eq!(fix_rtl_line("مرحب ١٢٣"), "مرحب ١٢٣");
        assert_eq!(fix_rtl_line("فاتورة ٢٠٢٦"), "فاتورة ٢٠٢٦");
    }

    #[test]
    fn numbers_and_dates_survive() {
        // Logical: "المبلغ 1,250,000 دينار بتاريخ 2026-12-20"
        let visual = "2026-12-20 خيراتب رانيد 1,250,000 غلبملا";
        assert_eq!(
            fix_rtl_line(visual),
            "المبلغ 1,250,000 دينار بتاريخ 2026-12-20"
        );
    }

    #[test]
    fn mixed_latin_word_survives() {
        // Logical: "طلب تجهيز ورق A4 أبيض"
        let visual = "ضيبأ A4 قرو زيهجت بلط";
        assert_eq!(fix_rtl_line(visual), "طلب تجهيز ورق A4 أبيض");
    }

    #[test]
    fn brackets_mirror() {
        // Logical: "الموضوع (طلب تجهيز) عاجل"
        let visual = "لجاع (زيهجت بلط) عوضوملا";
        assert_eq!(fix_rtl_line(visual), "الموضوع (طلب تجهيز) عاجل");
    }

    #[test]
    fn diacritics_stay_attached() {
        // Logical: "تُسلَّم المواد خلال عشرة أيام"
        let visual = "مايأ ةرشع لالخ داوملا مَّلسُت";
        let fixed = fix_rtl_line(visual);
        assert_eq!(fixed, "تُسلَّم المواد خلال عشرة أيام".nfc().collect::<String>());
    }

    #[test]
    fn embedded_run_in_ltr_line() {
        let line = "Subject: ةيبتكم داوم زيهجت بلط (urgent)";
        assert_eq!(
            fix_rtl_line(line),
            "Subject: طلب تجهيز مواد مكتبية (urgent)"
        );
    }

    #[test]
    fn plain_ltr_untouched() {
        assert_eq!(fix_rtl_line("Hello world 2026"), "Hello world 2026");
    }

    #[test]
    fn visual_persian_converts() {
        // Logical: "این گزارش برای شرکت فارسی است"
        let visual = "تسا یسراف تکرش یارب شرازگ نیا";
        assert_eq!(fix_rtl_line(visual), "این گزارش برای شرکت فارسی است");
    }

    #[test]
    fn already_logical_persian_is_untouched() {
        let logical = "این کتاب برای مطالعه زبان فارسی است";
        assert_eq!(fix_rtl_line(logical), logical);
    }

    #[test]
    fn persian_zwnj_converts_and_survives() {
        let logical = "کتاب‌ها در ایران چاپ می‌شود";
        assert_eq!(fix_rtl_line(logical), logical);
        let visual = "دوش\u{200c}یم پاچ ناریا رد اه\u{200c}باتک";
        assert_eq!(fix_rtl_line(visual), logical);
    }

    #[test]
    fn persian_presentation_forms_convert() {
        // "چاپ" in visual left-to-right presentation forms: پ(FB57 final) ا(FE8E final) چ(FB7C initial)
        let chap_visual = "\u{fb57}\u{fe8e}\u{fb7c}";
        assert_eq!(fix_rtl_line(chap_visual), "چاپ");
        // "ژگی" in visual left-to-right presentation forms: ی(FBFF) گ(FB94) ژ(FB8A)
        let mixed_visual = "\u{fbff}\u{fb94}\u{fb8a}";
        assert_eq!(fix_rtl_line(mixed_visual), "ژگی");
        // "کتاب" with Persian Keheh (FB91/FB8E): ب(FE8F) ا(FE8E) ت(FE98) ک(FB90)
        let ketab_visual = "\u{fe8f}\u{fe8e}\u{fe98}\u{fb90}";
        assert_eq!(fix_rtl_line(ketab_visual), "کتاب");
    }

    #[test]
    fn persian_digits_and_guillemets_survive() {
        let visual = "۱۴۰۵/۱۰/۰۶ «نارهت» رد شرازگ";
        assert_eq!(fix_rtl_line(visual), "گزارش در «تهران» ۱۴۰۵/۱۰/۰۶");
    }

    #[test]
    fn embedded_persian_with_zwnj_in_english() {
        let line = "Title: دوش\u{200c}یم پاچ باتک (draft)";
        assert_eq!(fix_rtl_line(line), "Title: کتاب چاپ می\u{200c}شود (draft)");
    }

    #[test]
    fn normalize_for_rtl_search_folds_scripts_and_preserves_latin_marks() {
        let (k1, _) = normalize_for_rtl_search("کتاب");
        let (k2, _) = normalize_for_rtl_search("كتاب");
        assert_eq!(k1, k2);
        let (f1, _) = normalize_for_rtl_search("فارسی");
        let (f2, _) = normalize_for_rtl_search("فارسي");
        assert_eq!(f1, f2);
        let (d1, _) = normalize_for_rtl_search("۱۴۰۵/۱۰/۰۶");
        let (d2, _) = normalize_for_rtl_search("1405/10/06");
        let (d3, _) = normalize_for_rtl_search("١٤٠٥/١٠/٠٦");
        assert_eq!(d1, d2);
        assert_eq!(d2, d3);
        let (tr, map) = normalize_for_rtl_search("İSTANBUL");
        assert!(tr.starts_with("i\u{0307}stanbul"), "got {tr:?}");
        assert_eq!(map.last().copied(), Some("İSTANBUL".len()));
    }
}
