//! Component record model and registry loading.

use std::collections::BTreeMap;
use std::path::Path;

/// One `[[component]]` entry from a COMPONENTS.toml registry.
#[derive(Debug, Clone)]
pub struct ComponentRecord {
    /// Component name, e.g. `SigmaOS-foo`.
    pub name: String,
    /// Human description (may be empty).
    pub description: String,
    /// Registry status string (`planned`, `implemented`, `archived`, ...).
    pub status: String,
    /// `consolidated_into` target, if archived into another component.
    pub consolidated_into: Option<String>,
    /// Whether the entry is flagged archived.
    pub archived: bool,
    /// Free-form note.
    pub note: String,
}

/// A parsed registry.
#[derive(Debug, Default)]
pub struct Registry {
    /// All component records, name → record.
    pub components: BTreeMap<String, ComponentRecord>,
}

/// Errors loading a registry.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// File could not be read.
    #[error("read {path}: {source}")]
    Io {
        /// Path attempted.
        path: String,
        /// Underlying error.
        source: std::io::Error,
    },
    /// TOML parse failure.
    #[error("parse {path}: {source}")]
    Parse {
        /// Path attempted.
        path: String,
        /// Underlying error.
        source: toml::de::Error,
    },
}

fn s(v: &toml::Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string()
}

/// Load a COMPONENTS.toml registry file.
pub fn load_registry(path: &Path) -> Result<Registry, LoadError> {
    let text = std::fs::read_to_string(path).map_err(|e| LoadError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    let value: toml::Value = toml::from_str(&text).map_err(|e| LoadError::Parse {
        path: path.display().to_string(),
        source: e,
    })?;
    let mut reg = Registry::default();
    let arr = value
        .get("component")
        .and_then(|c| c.as_array())
        .cloned()
        .unwrap_or_default();
    for item in arr {
        let name = s(&item, "name");
        if name.is_empty() {
            continue;
        }
        reg.components.insert(
            name.clone(),
            ComponentRecord {
                name,
                description: s(&item, "description"),
                status: {
                    let st = s(&item, "status");
                    if st.is_empty() {
                        "undeclared".to_string()
                    } else {
                        st
                    }
                },
                consolidated_into: item
                    .get("consolidated_into")
                    .and_then(|x| x.as_str())
                    .map(str::to_string),
                archived: item
                    .get("archived")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(false),
                note: s(&item, "note"),
            },
        );
    }
    Ok(reg)
}

/// Load a published-repo list (one repo name per line, `#` comments ok).
pub fn load_published(path: &Path) -> Result<Vec<String>, LoadError> {
    let text = std::fs::read_to_string(path).map_err(|e| LoadError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_component_array() {
        let dir = std::env::temp_dir().join(format!("soc-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("COMPONENTS.toml");
        std::fs::write(
            &f,
            r#"
[[component]]
name = "SigmaOS-a"
description = "desc a"
status = "implemented"
note = "n"

[[component]]
name = "SigmaOS-b"
status = "archived"
consolidated_into = "SigmaOS-a"
archived = true
"#,
        )
        .unwrap();
        let reg = load_registry(&f).unwrap();
        assert_eq!(reg.components.len(), 2);
        let a = &reg.components["SigmaOS-a"];
        assert_eq!(a.status, "implemented");
        assert_eq!(a.description, "desc a");
        let b = &reg.components["SigmaOS-b"];
        assert!(b.archived);
        assert_eq!(b.consolidated_into.as_deref(), Some("SigmaOS-a"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_status_is_undeclared() {
        let dir = std::env::temp_dir().join(format!("soc-test2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("C.toml");
        std::fs::write(&f, "[[component]]\nname = \"SigmaOS-x\"\n").unwrap();
        let reg = load_registry(&f).unwrap();
        assert_eq!(reg.components["SigmaOS-x"].status, "undeclared");
        std::fs::remove_dir_all(&dir).ok();
    }
}
