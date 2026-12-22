use std::collections::HashMap;
use std::sync::OnceLock;
const CATALOGS: [(&str, &str); 12] = [
    ("en", include_str!("../lang/en.json")),
    ("ko", include_str!("../lang/ko.json")),
    ("ja", include_str!("../lang/ja.json")),
    ("zh-TW", include_str!("../lang/zh-TW.json")),
    ("ru", include_str!("../lang/ru.json")),
    ("vi", include_str!("../lang/vi.json")),
    ("es", include_str!("../lang/es.json")),
    ("el", include_str!("../lang/el.json")),
    ("hi", include_str!("../lang/hi.json")),
    ("ka", include_str!("../lang/ka.json")),
    ("nl", include_str!("../lang/nl.json")),
    ("ar", include_str!("../lang/ar.json")),
];
const FIXED_CATALOGS: [(&str, &str); 12] = [
    ("en", include_str!("../lang/fixed-en.json")),
    ("ko", include_str!("../lang/fixed-ko.json")),
    ("ja", include_str!("../lang/fixed-ja.json")),
    ("zh-TW", include_str!("../lang/fixed-zh-TW.json")),
    ("ru", include_str!("../lang/fixed-ru.json")),
    ("vi", include_str!("../lang/fixed-vi.json")),
    ("es", include_str!("../lang/fixed-es.json")),
    ("el", include_str!("../lang/fixed-el.json")),
    ("hi", include_str!("../lang/fixed-hi.json")),
    ("ka", include_str!("../lang/fixed-ka.json")),
    ("nl", include_str!("../lang/fixed-nl.json")),
    ("ar", include_str!("../lang/fixed-ar.json")),
];
static FIXED_RESOURCES: OnceLock<HashMap<&'static str, HashMap<String, String>>> = OnceLock::new();
fn fixed_resources() -> &'static HashMap<&'static str, HashMap<String, String>> {
    FIXED_RESOURCES.get_or_init(|| FIXED_CATALOGS.into_iter().map(|(locale, json)| {
        (locale, serde_json::from_str(json).expect("Valid LPMBox fixed-text locale JSON"))
    }).collect())
}
pub fn translate_fixed(language: &str, original: &str) -> Option<String> {
    let locale = if language == "jp" { "ja" } else { language };
    fixed_resources().get(locale).and_then(|map| map.get(original))
        .filter(|text| !text.is_empty()).cloned()
}

static TEMPLATES: OnceLock<Vec<&'static str>> = OnceLock::new();
fn templates() -> &'static [&'static str] {
    TEMPLATES.get_or_init(|| {
        let literal_len = |key: &str| key.split(['{', '}']).step_by(2)
            .map(|part| part.chars().count()).sum::<usize>();
        let mut keys: Vec<&str> = fixed_resources()["ko"].keys().map(String::as_str)
            .filter(|key| key.contains('{'))
            .filter(|key| !key.starts_with('{') || literal_len(key) >= 9
                || key.matches('{').count() > 1 && !key.ends_with('}'))
            .collect();
        keys.sort_by_key(|key| (key.starts_with('{'), std::cmp::Reverse(literal_len(key)), *key));
        keys
    })
}
fn template_args<'t, 's>(template: &'t str, text: &'s str) -> Option<Vec<(&'t str, &'s str)>> {
    let (head, mut template) = template.split_once('{')?;
    let mut text = text.strip_prefix(head)?;
    let mut args = Vec::new();
    loop {
        let (name, rest) = template.split_once('}')?;
        let Some((literal, next)) = rest.split_once('{') else {
            args.push((name, text.strip_suffix(rest)?));
            return Some(args);
        };
        if literal.is_empty() { return None; }
        let (value, tail) = text.split_once(literal)?;
        args.push((name, value));
        (template, text) = (next, tail);
    }
}
pub fn translate_template(
    language: &str,
    original: &str,
    translate_arg: impl Fn(&str) -> String,
) -> Option<String> {
    let (key, mut args) = templates().iter()
        .find_map(|key| Some((*key, template_args(key, original)?)))?;
    let translated = translate_fixed(language, key)?;
    let mut rest = translated.as_str();
    let mut out = String::new();
    while let Some((literal, tail)) = rest.split_once('{') {
        let (name, tail) = tail.split_once('}')?;
        let (_, value) = args.remove(args.iter().position(|(arg, _)| *arg == name)?);
        out.push_str(literal);
        if value.chars().any(|ch| ('가'..='힣').contains(&ch)) {
            out.push_str(&translate_arg(value));
        } else {
            out.push_str(value);
        }
        rest = tail;
    }
    out.push_str(rest);
    Some(out)
}

static RESOURCES: OnceLock<HashMap<&'static str, HashMap<String, String>>> = OnceLock::new();
fn resources() -> &'static HashMap<&'static str, HashMap<String, String>> {
    RESOURCES.get_or_init(|| CATALOGS.into_iter().map(|(locale, json)| {
        (locale, serde_json::from_str(json).expect("Valid LPMBox locale JSON"))
    }).collect())
}
pub fn translate(language: &str, key: &str) -> String {
    let locale = if language == "jp" { "ja" } else { language };
    resources().get(locale).and_then(|map| map.get(key))
        .or_else(|| resources().get("en").and_then(|map| map.get(key)))
        .cloned().unwrap_or_else(|| key.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_language_catalogs_have_matching_keys() {
        let first = resources().get("en").unwrap();
        for (name, dictionary) in resources() {
            assert_eq!(dictionary.len(), first.len(), "{name}");
            for key in first.keys() { assert!(dictionary.contains_key(key), "{name}: {key}"); }
        }
    }
    #[test]
    fn fixed_json_catalogs_cover_all_source_literals() {
        let first = fixed_resources().get("ko").unwrap();
        assert!(first.len() >= 1000, "Expected all fixed source strings");
        for (name, dictionary) in fixed_resources() {
            assert_eq!(dictionary.len(), first.len(), "fixed locale {name}");
            for key in first.keys() { assert!(dictionary.contains_key(key), "{name}: {key}"); }
        }
        assert!(translate_fixed("jp", "이미 작업이 진행 중입니다.").is_some());
    }
    fn placeholder_tokens(input: &str) -> Vec<String> {
        let mut params = Vec::new();
        for tail in input.split('{').skip(1) {
            if let Some((name, _)) = tail.split_once('}') {
                params.push(name.to_string());
            }
        }
        params.sort();
        params
    }

    #[test]
    fn all_localized_placeholders_match_source() {
        let main = resources();
        let ko = main.get("ko").unwrap();
        for (locale, dictionary) in main {
            for (key, ko_text) in ko {
                let translated = dictionary.get(key)
                    .unwrap_or_else(|| panic!("missing {locale}/{key}"));
                assert_eq!(
                    placeholder_tokens(ko_text),
                    placeholder_tokens(translated),
                    "placeholder changed in {locale}/{key}"
                );
            }
        }
        for (locale, dictionary) in fixed_resources() {
            for (key, value) in dictionary {
                assert_eq!(
                    placeholder_tokens(key),
                    placeholder_tokens(value),
                    "placeholder changed in {locale}/{key}"
                );
                let has_hangul = value.chars().any(|ch| ('가'..='힣').contains(&ch));
                assert!(*locale == "ko" || !has_hangul, "untranslated {locale}/{key}");
            }
        }
    }

    #[test]
    fn templates_fill_values_and_translate_nested_text() {
        assert_eq!(
            translate_template("en", "[케이블] 덤프 전송 중: 479 / 2048 MB (23%)", str::to_string)
                .as_deref(),
            Some("[Cable] Transferring dump: 479 / 2048 MB (23%)")
        );
        assert_eq!(
            translate_template("en", "[케이블] USB 모드 전환 실패 (계속 진행): 원인", |arg| {
                assert_eq!(arg, "원인");
                "cause".to_string()
            }).as_deref(),
            Some("[Cable] Failed to switch the USB mode (continuing): cause")
        );
        assert_eq!(
            translate_template("en", "[SPFT 오류] boot_a 덤프 임시 파일이 존재하지 않습니다.", |arg| {
                assert_eq!(arg, "boot_a 덤프 임시 파일이 존재하지 않습니다.");
                "cause".to_string()
            }).as_deref(),
            Some("[SPFT error] cause")
        );
        assert_eq!(
            translate_template("en", "[1단계] · 8줄", str::to_string).as_deref(),
            Some("[1단계] · 8 lines")
        );
        assert_eq!(translate_template("en", "선택해주세요.", str::to_string), None);
        assert_eq!(translate_template("en", "일치하는 문장이 없음", str::to_string), None);
    }

    #[test]
    fn legacy_japanese_code_and_fallback() {
        assert_eq!(translate("jp", "ui.settings.theme"), "テーマ");
        assert_eq!(translate("invalid", "ui.settings.theme"), "Theme");
    }

    #[test]
    fn rom_ui_fixed_titles_and_recovery_lk_notice_have_all_translations() {
        let titles = [
            "image 폴더 선택",
            "선택한 image 폴더 정보",
            "작업 선택",
            "로그 관리",
            "기기 복구",
            "image 폴더를 선택해주세요.",
            "작업 로그를 확인하고 텍스트 파일로 저장합니다.",
            "[Recovery LK] 일반 ROM 설치와 동일한 모델·지역·버전별 LK 패치 정책을 적용합니다.",
        ];
        for (locale, dictionary) in fixed_resources() {
            for source in titles {
                let value = dictionary.get(source).unwrap_or_else(||
                    panic!("missing fixed text {locale} / {source}")
                );
                assert!(!value.trim().is_empty(), "empty {locale} / {source}");
                if *locale != "ko" {
                    assert_ne!(value.as_str(), source,
                        "untranslated fixed UI string {locale} / {source}");
                }
            }
        }
    }
}
