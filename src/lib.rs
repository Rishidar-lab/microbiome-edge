//! Aggregate provenance utilities. Synthetic tests only; not original Study 2 code.
use std::collections::BTreeSet;

/// Returns distinct non-empty accession strings shared by two collections.
/// Matching is exact after whitespace trimming; no case folding or fuzzy joins.
/// This detects shared identifiers, not measured model leakage.
pub fn shared_accessions<'a>(
    left: impl IntoIterator<Item = &'a str>,
    right: impl IntoIterator<Item = &'a str>,
) -> Vec<String> {
    let clean = |s: &'a str| s.trim();
    let left: BTreeSet<&str> = left.into_iter().map(clean).filter(|s| !s.is_empty()).collect();
    let right: BTreeSet<&str> = right.into_iter().map(clean).filter(|s| !s.is_empty()).collect();
    left.intersection(&right).map(|s| (*s).to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersection_is_unique_sorted_and_exact() {
        let a = [" RUN_B ", "RUN_A", "RUN_B", "", "run_c"];
        let b = ["RUN_A", "RUN_B", "RUN_C", " "];
        assert_eq!(shared_accessions(a, b), vec!["RUN_A".to_string(), "RUN_B".to_string()]);
    }

    #[test]
    fn empty_and_disjoint() {
        assert!(shared_accessions(["RUN_A"], ["RUN_B"]).is_empty());
        assert!(shared_accessions(std::iter::empty::<&str>(), ["RUN_A"]).is_empty());
    }
}
