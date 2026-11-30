// SPDX-License-Identifier: AGPL-3.0-only

//! The two-sided honesty assertion shared by the source-scan
//! inventories (#1412): totality — every live site is covered by an
//! explicit exemption whose recorded count matches the scan exactly —
//! and no stale exemptions — a dropped count fails the gate so the
//! entry leaves in the same commit that migrated the residue; a
//! raised count fails it (a new violation has no entry). The
//! failure messages carry the rule text so a new violation reads as
//! the rule, not a scan artifact.

use std::collections::BTreeMap;

/// The live `(file, pattern) → site count` map one scanner produces.
pub(crate) type LiveSites = BTreeMap<(String, &'static str), usize>;

/// An exemption row: `(file, pattern, live_sites, reason)` — the
/// reason names the governing issue.
pub(crate) type ExemptionRow = (&'static str, &'static str, usize);

/// The shared two-sided assertion (see the module docs). `rules` is
/// the inventory's rule citation, embedded verbatim in the failure
/// messages.
pub(crate) fn assert_total_and_stale_free(
    live: &LiveSites,
    exemptions: &[ExemptionRow],
    rules: &str,
) {
    for (file, pattern) in live.keys() {
        let entry = exemptions
            .iter()
            .find(|entry| entry.0 == file.as_str() && entry.1 == *pattern)
            .unwrap_or_else(|| {
                panic!(
                    "a {pattern} site in {file} breaks the inventory's rules \
                     ({rules}) and has no exemption entry — remove the site or \
                     record an explicit, issue-linked exemption"
                )
            });
        let observed = live.get(&(file.clone(), *pattern)).copied().unwrap_or(0);
        assert_eq!(
            entry.2, observed,
            "the exemption count for {pattern} in {file} disagrees with the scan"
        );
    }
    for entry in exemptions {
        let observed = live
            .get(&(entry.0.to_owned(), entry.1))
            .copied()
            .unwrap_or(0);
        assert_eq!(
            observed,
            entry.2,
            "the exemption count for {entry_pattern:?} in {entry_file} is stale — \
             the row (and its reason in the EXEMPTIONS doc comment) must leave in \
             the same commit that migrated the residue",
            entry_pattern = entry.1,
            entry_file = entry.0,
        );
    }
}
