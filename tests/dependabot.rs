// SPDX-FileCopyrightText: 2026 Oleg Smirnov
// SPDX-License-Identifier: MIT

//! A release published a moment ago may be broken or malicious: Dependabot
//! waits a week before it proposes one, in every ecosystem it watches.

#[test]
fn every_ecosystem_waits_a_week() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/dependabot.yml");
    let text = std::fs::read_to_string(path).expect(".github/dependabot.yml");
    let entries: Vec<&str> = text.split("- package-ecosystem:").skip(1).collect();
    assert!(
        !entries.is_empty(),
        "no package ecosystems found: the check checked nothing"
    );
    let missing: Vec<&str> = entries
        .iter()
        .filter(|entry| !entry.contains("\n    cooldown:\n      default-days: 7\n"))
        .map(|entry| entry.lines().next().unwrap_or("").trim())
        .collect();
    assert!(
        missing.is_empty(),
        "no cooldown with default-days: 7 in {missing:?}"
    );
}
