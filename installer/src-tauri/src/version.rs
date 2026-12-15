//! How program versions compare: `0.2.0a14` < `1.0.0rc1` < `1.0.0`.

use std::cmp::Ordering;

/// The parts of a version that order it: the release numbers, then the pre-release stage and number. A release has
/// no stage and comes after every pre-release of the same numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Version {
    release: Vec<u64>,
    /// `0` alpha, `1` beta, `2` release candidate, `3` final release.
    stage: u8,
    stage_number: u64,
}

fn parse(text: &str) -> Option<Version> {
    let text = text.trim();
    let split = text
        .find(|character: char| character.is_ascii_alphabetic())
        .unwrap_or(text.len());
    let (numbers, suffix) = text.split_at(split);
    let release = numbers
        .split('.')
        .map(|part| part.parse::<u64>().ok())
        .collect::<Option<Vec<u64>>>()?;
    if release.is_empty() {
        return None;
    }
    let (stage, rest) = if suffix.is_empty() {
        (3, "0")
    } else if let Some(rest) = suffix.strip_prefix("rc") {
        (2, rest)
    } else if let Some(rest) = suffix.strip_prefix('b') {
        (1, rest)
    } else {
        (0, suffix.strip_prefix('a')?)
    };
    Some(Version {
        release,
        stage,
        stage_number: rest.parse().ok()?,
    })
}

fn compare_release(left: &[u64], right: &[u64]) -> Ordering {
    let length = left.len().max(right.len());
    (0..length)
        .map(|index| {
            let a = left.get(index).copied().unwrap_or(0);
            let b = right.get(index).copied().unwrap_or(0);
            a.cmp(&b)
        })
        .find(|ordering| *ordering != Ordering::Equal)
        .unwrap_or(Ordering::Equal)
}

/// Compares two versions, or `None` when either cannot be read.
pub fn compare_versions(left: &str, right: &str) -> Option<Ordering> {
    let (left, right) = (parse(left)?, parse(right)?);
    Some(
        compare_release(&left.release, &right.release)
            .then(left.stage.cmp(&right.stage))
            .then(left.stage_number.cmp(&right.stage_number)),
    )
}

/// True when the text is a version that this module can order.
pub fn is_version(text: &str) -> bool {
    parse(text).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pre_releases_come_before_the_release() {
        assert_eq!(
            compare_versions("0.2.0a14", "0.2.0a9"),
            Some(Ordering::Greater)
        );
        assert_eq!(
            compare_versions("1.0.0rc1", "1.0.0b3"),
            Some(Ordering::Greater)
        );
        assert_eq!(
            compare_versions("1.0.0", "1.0.0rc1"),
            Some(Ordering::Greater)
        );
        assert_eq!(compare_versions("1.0", "1.0.0"), Some(Ordering::Equal));
    }

    #[test]
    fn text_that_is_no_version_is_refused() {
        assert_eq!(compare_versions("latest", "1.0.0"), None);
        assert!(!is_version("1.0.0x1"));
        assert!(!is_version(""));
        assert!(is_version("0.2.0a14"));
    }
}
