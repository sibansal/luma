//! Fuzzy matching shared by the launcher and the folder filter.

use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};

/// Returns indexes into `names`, best match first. An empty query keeps order.
pub fn rank<'a>(query: &str, names: impl IntoIterator<Item = &'a str>) -> Vec<usize> {
    let names = names.into_iter();
    if query.trim().is_empty() {
        return (0..names.count()).collect();
    }
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
    let mut buf = Vec::new();
    let mut hits: Vec<(usize, u32)> = names
        .enumerate()
        .filter_map(|(i, name)| {
            pattern
                .score(Utf32Str::new(name, &mut buf), &mut matcher)
                .map(|score| (i, score))
        })
        .collect();
    hits.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    hits.into_iter().map(|(i, _)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_and_filters() {
        let names = ["Calculator", "Safari", "System Settings"];
        assert_eq!(rank("saf", names), [1]);
        assert_eq!(rank("", names), [0, 1, 2]);
        assert!(rank("zzz", names).is_empty());
    }
}
