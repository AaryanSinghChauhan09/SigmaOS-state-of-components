//! Fleet health report: status histogram + actionable gap lists.

use crate::model::{ComponentRecord, Registry};
use std::collections::BTreeMap;

/// A computed fleet report.
#[derive(Debug, Default)]
pub struct FleetReport {
    /// Total registry entries.
    pub total: usize,
    /// Count per status value (sorted keys).
    pub by_status: BTreeMap<String, usize>,
    /// Implemented (or otherwise non-planned) components missing from
    /// the published set — the publish backlog.
    pub pending_publish: Vec<String>,
    /// Published on GitHub but registry still says `planned`/missing —
    /// registry drift to fix.
    pub registry_drift: Vec<String>,
    /// Planned components with a substantive description (>= 30 chars,
    /// not an auto-generated "Integration for ..." stub).
    pub actionable_planned: Vec<String>,
    /// Archived/consolidated entries.
    pub archived: Vec<String>,
    /// Consolidation targets that are themselves unpublished.
    pub dangling_consolidations: Vec<String>,
}

fn is_substantive(rec: &ComponentRecord) -> bool {
    let d = rec.description.trim();
    d.len() >= 30
        && !d.to_lowercase().starts_with("integration for")
        && !d.to_lowercase().contains("sigmaos sigmaos")
}

/// Build a report from a registry, the published repo set, and an
/// optional local-checkout root (unused for now; reserved).
pub fn build(reg: &Registry, published: &[String]) -> FleetReport {
    let pubset: std::collections::BTreeSet<&str> = published.iter().map(String::as_str).collect();
    let mut r = FleetReport {
        total: reg.components.len(),
        ..Default::default()
    };
    for rec in reg.components.values() {
        *r.by_status.entry(rec.status.clone()).or_insert(0) += 1;
        let is_pub = pubset.contains(rec.name.as_str());
        match rec.status.as_str() {
            "implemented" | "beta" | "stable" | "production" => {
                if !is_pub {
                    r.pending_publish.push(rec.name.clone());
                }
            }
            "planned" => {
                if is_pub {
                    r.registry_drift.push(rec.name.clone());
                } else if is_substantive(rec) {
                    r.actionable_planned.push(rec.name.clone());
                }
            }
            "archived" => {
                r.archived.push(rec.name.clone());
                if let Some(t) = &rec.consolidated_into {
                    if !pubset.contains(t.as_str()) {
                        r.dangling_consolidations
                            .push(format!("{} -> {}", rec.name, t));
                    }
                }
            }
            _ => {}
        }
    }
    r.pending_publish.sort();
    r.registry_drift.sort();
    r.actionable_planned.sort();
    r.archived.sort();
    r.dangling_consolidations.sort();
    r
}

/// Render the report as human-readable text.
pub fn render_text(r: &FleetReport, registry_path: &str) -> String {
    let mut o = String::new();
    o.push_str(&format!("# SigmaOS fleet state — {}\n\n", registry_path));
    o.push_str(&format!("Total components: {}\n\n", r.total));
    o.push_str("## Status histogram\n\n");
    for (k, v) in &r.by_status {
        o.push_str(&format!("- {k}: {v}\n"));
    }
    o.push_str(&format!(
        "\n## Publish backlog (implemented, not on GitHub): {}\n",
        r.pending_publish.len()
    ));
    for n in r.pending_publish.iter().take(50) {
        o.push_str(&format!("- {n}\n"));
    }
    if r.pending_publish.len() > 50 {
        o.push_str(&format!("- … and {} more\n", r.pending_publish.len() - 50));
    }
    o.push_str(&format!(
        "\n## Registry drift (published but still 'planned'): {}\n",
        r.registry_drift.len()
    ));
    for n in &r.registry_drift {
        o.push_str(&format!("- {n}\n"));
    }
    o.push_str(&format!(
        "\n## Actionable planned (substantive, unpublished): {}\n",
        r.actionable_planned.len()
    ));
    for n in r.actionable_planned.iter().take(40) {
        o.push_str(&format!("- {n}\n"));
    }
    if r.actionable_planned.len() > 40 {
        o.push_str(&format!(
            "- … and {} more\n",
            r.actionable_planned.len() - 40
        ));
    }
    o.push_str(&format!(
        "\n## Archived/consolidated: {}\n",
        r.archived.len()
    ));
    o.push_str(&format!(
        "\n## Dangling consolidations (target unpublished): {}\n",
        r.dangling_consolidations.len()
    ));
    for n in &r.dangling_consolidations {
        o.push_str(&format!("- {n}\n"));
    }
    o
}

/// Render the report as JSON.
pub fn render_json(r: &FleetReport) -> String {
    let mut s = String::from("{\n  \"total\": ");
    s.push_str(&r.total.to_string());
    s.push_str(",\n  \"by_status\": {");
    let mut first = true;
    for (k, v) in &r.by_status {
        if !first {
            s.push(',');
        }
        first = false;
        s.push_str(&format!("{}: {}", json_str(k), v));
    }
    s.push_str("},\n");
    let arr = |name: &str, items: &[String]| {
        let mut t = format!("  \"{name}\": [");
        for (i, it) in items.iter().enumerate() {
            if i > 0 {
                t.push(',');
            }
            t.push_str(&json_str(it));
        }
        t.push_str("],\n");
        t
    };
    s.push_str(&arr("pending_publish", &r.pending_publish));
    s.push_str(&arr("registry_drift", &r.registry_drift));
    s.push_str(&arr("actionable_planned", &r.actionable_planned));
    s.push_str(&arr("archived", &r.archived));
    // drop trailing comma before closing brace
    if s.ends_with(",\n") {
        s.truncate(s.len() - 2);
    }
    s.push_str(&format!(
        ",\n  \"dangling_consolidations\": [{}]\n}}\n",
        r.dangling_consolidations
            .iter()
            .map(|d| json_str(d))
            .collect::<Vec<_>>()
            .join(",")
    ));
    s
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::load_registry;
    use std::io::Write;

    fn fixture() -> (Registry, Vec<String>, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("COMPONENTS.toml");
        let mut w = std::fs::File::create(&f).unwrap();
        write!(
            w,
            r#"
[[component]]
name = "SigmaOS-done"
status = "implemented"
description = "real implemented component with a long description"

[[component]]
name = "SigmaOS-local"
status = "implemented"
description = "implemented but not yet pushed anywhere"

[[component]]
name = "SigmaOS-live"
status = "planned"
description = "Declared component; repository not yet published to GitHub."

[[component]]
name = "SigmaOS-gap"
status = "planned"
description = "A genuinely unique planned component with enough description text"

[[component]]
name = "SigmaOS-old"
status = "archived"
consolidated_into = "SigmaOS-done"
archived = true
"#
        )
        .unwrap();
        let reg = load_registry(&f).unwrap();
        let pubf = dir.path().join("published.txt");
        std::fs::write(&pubf, "SigmaOS-done\nSigmaOS-live\n").unwrap();
        let pubs = crate::model::load_published(&pubf).unwrap();
        (reg, pubs, dir)
    }

    #[test]
    fn report_buckets_correctly() {
        let (reg, pubs, _d) = fixture();
        let r = build(&reg, &pubs);
        assert_eq!(r.total, 5);
        assert_eq!(r.by_status["implemented"], 2);
        assert_eq!(r.by_status["planned"], 2);
        assert_eq!(r.by_status["archived"], 1);
        assert_eq!(r.pending_publish, vec!["SigmaOS-local"]);
        assert_eq!(r.registry_drift, vec!["SigmaOS-live"]);
        assert_eq!(r.actionable_planned, vec!["SigmaOS-gap"]);
        assert_eq!(r.archived, vec!["SigmaOS-old"]);
        assert!(r.dangling_consolidations.is_empty());
    }

    #[test]
    fn dangling_consolidation_detected() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("C.toml");
        std::fs::write(
            &f,
            "[[component]]\nname=\"SigmaOS-x\"\nstatus=\"archived\"\nconsolidated_into=\"SigmaOS-missing\"\n",
        )
        .unwrap();
        let reg = load_registry(&f).unwrap();
        let r = build(&reg, &[]);
        assert_eq!(r.dangling_consolidations.len(), 1);
    }

    #[test]
    fn json_is_valid_shape() {
        let (reg, pubs, _d) = fixture();
        let r = build(&reg, &pubs);
        let j = render_json(&r);
        assert!(j.contains("\"pending_publish\""));
        assert!(j.contains("SigmaOS-local"));
        assert!(j.trim_end().ends_with('}'));
    }
}
