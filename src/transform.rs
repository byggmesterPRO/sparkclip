#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformKind {
    TrimClean,
    Uppercase,
    Lowercase,
    JsonPretty,
}

impl TransformKind {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "trim" => Some(Self::TrimClean),
            "upper" => Some(Self::Uppercase),
            "lower" => Some(Self::Lowercase),
            "json" => Some(Self::JsonPretty),
            _ => None,
        }
    }
}

pub fn is_valid_json(text: &str) -> bool {
    let trimmed = text.trim();
    if !(trimmed.starts_with('{') || trimmed.starts_with('[')) {
        return false;
    }
    serde_json::from_str::<serde_json::Value>(trimmed).is_ok()
}

pub fn apply_transform(text: &str, kind: TransformKind) -> Option<String> {
    match kind {
        TransformKind::TrimClean => {
            let mut out = String::with_capacity(text.len());
            let mut blank_run = 0usize;
            for raw_line in text.lines() {
                let line = raw_line.trim();
                if line.is_empty() {
                    blank_run += 1;
                    if blank_run <= 1 && !out.is_empty() {
                        out.push('\n');
                    }
                } else {
                    blank_run = 0;
                    if !out.is_empty() {
                        out.push('\n');
                    }
                    out.push_str(line);
                }
            }
            Some(out.trim().to_string())
        }
        TransformKind::Uppercase => Some(text.to_uppercase()),
        TransformKind::Lowercase => Some(text.to_lowercase()),
        TransformKind::JsonPretty => {
            let trimmed = text.trim();
            let val: serde_json::Value = serde_json::from_str(trimmed).ok()?;
            serde_json::to_string_pretty(&val).ok()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_formats_json() {
        assert!(is_valid_json(r#"{"a":1,"b":[2,3]}"#));
        assert!(is_valid_json("  [1, 2, 3]  "));
        assert!(!is_valid_json("123"));
        assert!(!is_valid_json("hello {world}"));

        let pretty = apply_transform(r#"{"a":1,"b":[2,3]}"#, TransformKind::JsonPretty).unwrap();
        assert!(pretty.contains('\n'));
        assert!(pretty.contains("  \"a\": 1"));
    }

    #[test]
    fn converts_unicode_case_and_trims() {
        assert_eq!(
            apply_transform("Привіт світ", TransformKind::Uppercase).as_deref(),
            Some("ПРИВІТ СВІТ")
        );
        assert_eq!(
            apply_transform("ПРИВІТ ЇЖАК", TransformKind::Lowercase).as_deref(),
            Some("привіт їжак")
        );
        assert_eq!(
            apply_transform("  hello  \n\n\n\n   world  \r\n", TransformKind::TrimClean).as_deref(),
            Some("hello\n\nworld")
        );
    }
}
