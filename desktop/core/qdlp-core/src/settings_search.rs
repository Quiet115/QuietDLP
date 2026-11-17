use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchEntry {
    pub id: String,
    pub titles: Vec<String>,
    pub keywords: Vec<String>,
}
pub fn normalize(text: &str) -> String {
    static MARKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Mn}+").unwrap());
    let decomposed = text.to_lowercase().nfd().collect::<String>();
    MARKS.replace_all(&decomposed, "").into_owned()
}
pub fn search<'a>(query: &str, entries: &'a [SearchEntry]) -> Vec<&'a SearchEntry> {
    let query = normalize(query);
    let words = query.split_whitespace().collect::<Vec<_>>();
    if words.is_empty() {
        return vec![];
    }
    let mut scored = entries
        .iter()
        .filter_map(|entry| {
            let title = normalize(&entry.titles.join(" "));
            let all = format!("{title} {}", normalize(&entry.keywords.join(" ")));
            words.iter().all(|word| all.contains(word)).then(|| {
                (
                    u8::from(!words.iter().all(|word| title.contains(word))),
                    entry,
                )
            })
        })
        .collect::<Vec<_>>();
    scored.sort_by_key(|(score, _)| *score);
    scored.into_iter().map(|(_, entry)| entry).collect()
}
