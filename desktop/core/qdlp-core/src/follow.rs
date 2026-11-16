use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}
pub fn interval(text: &str) -> Option<f64> {
    let value: f64 = text.trim().replace(',', ".").parse().ok()?;
    if !value.is_finite() {
        None
    } else {
        Some(clamp_days(value))
    }
}
pub fn clamp_days(value: f64) -> f64 {
    if !value.is_finite() {
        1.0
    } else if value < 0.02 {
        0.02
    } else if value < 1.0 {
        (value * 100.0).round() / 100.0
    } else {
        value.round().min(3650.0)
    }
}
pub fn interval_ms(days: f64) -> i64 {
    (clamp_days(days) * 86_400_000.0) as i64
}
pub fn fresh(listed: &[String], seen: &HashSet<String>) -> Vec<String> {
    let mut known = seen.clone();
    listed
        .iter()
        .filter(|url| known.insert((*url).clone()))
        .cloned()
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct FollowState {
    pub seen: HashSet<String>,
    pub pending: Vec<String>,
    pub overflow: bool,
}
impl FollowState {
    // Pending and seen are one value, committed together by the engine store.
    pub fn discover(&self, listed: &[String]) -> Self {
        let mut next = self.clone();
        let known: HashSet<_> = self
            .seen
            .iter()
            .chain(self.pending.iter())
            .cloned()
            .collect();
        next.pending.extend(fresh(listed, &known));
        next.overflow = next.pending.len() > 500;
        next
    }
    pub fn accepted(&self, urls: &HashSet<String>) -> Self {
        let mut next = self.clone();
        for url in &self.pending {
            if urls.contains(url) {
                next.seen.insert(url.clone());
            }
        }
        next.pending.retain(|url| !urls.contains(url));
        next.overflow = next.pending.len() > 500;
        next
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn android_interval_cases() {
        for (text, value) in [
            ("0.25", 0.25),
            ("0,5", 0.5),
            ("2.6", 3.0),
            ("0", 0.02),
            ("-3", 0.02),
        ] {
            assert_eq!(interval(text), Some(value));
        }
        for text in ["", "abc", "NaN", "inf"] {
            assert_eq!(interval(text), None);
        }
        assert_eq!(interval_ms(0.02), 1_728_000);
    }
    #[test]
    fn ids_cannot_choose_paths() {
        for id in ["abc-123_", "a"] {
            assert!(safe_id(id));
        }
        for id in ["../x", "a/b", "a\\b", "", "雪"] {
            assert!(!safe_id(id));
        }
    }
    #[test]
    fn five_hundred_and_one_discoveries_are_retained_and_acknowledged_only_after_acceptance() {
        let urls: Vec<_> = (0..501)
            .map(|n| format!("https://example.test/{n}"))
            .collect();
        let state = FollowState::default().discover(&urls);
        assert_eq!(state.pending.len(), 501);
        assert!(state.overflow);
        assert!(state.seen.is_empty());
        assert_eq!(state.discover(&urls), state);
        let accepted = HashSet::from([urls[0].clone()]);
        let next = state.accepted(&accepted);
        assert_eq!(next.pending.len(), 500);
        assert_eq!(next.seen.len(), 1);
        assert!(!next.overflow);
    }
}
