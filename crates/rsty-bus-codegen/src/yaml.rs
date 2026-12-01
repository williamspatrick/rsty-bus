use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Interface {
    #[serde(default, alias = "Description")]
    pub description: String,
    #[serde(default)]
    pub properties: Vec<PropField>,
    #[serde(default)]
    pub methods: Vec<Method>,
    #[serde(default)]
    pub signals: Vec<Signal>,
    #[serde(default)]
    pub enumerations: Vec<Enumeration>,
    #[serde(default)]
    pub paths: Vec<DbusPath>,
    #[serde(default)]
    pub service_names: ServiceNames,
    #[serde(default)]
    pub associations: Vec<Association>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PropField {
    pub name: String,
    #[serde(rename = "type")]
    pub type_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub errors: Vec<String>,
    pub default: Option<noyalib::Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Method {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub parameters: Vec<PropField>,
    #[serde(default)]
    pub returns: Vec<ReturnField>,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ReturnField {
    #[serde(rename = "type")]
    pub type_name: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Signal {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub properties: Vec<PropField>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Enumeration {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub values: Vec<EnumValue>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct EnumValue {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DbusPath {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub namespace: Option<String>,
    #[serde(default)]
    pub instance: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub segments: Vec<PathSegment>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PathSegment {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ServiceNames {
    #[default]
    None,
    Singleton {
        #[serde(default)]
        default: String,
        #[serde(default)]
        description: String,
    },
    List(Vec<ServiceName>),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ServiceName {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub value: String,
    /// Singleton shorthand (`service_names: [{default: ...}]`).
    #[serde(default)]
    pub default: Option<String>,
    #[serde(default)]
    pub description: String,
}

impl ServiceName {
    /// Effective `(const-name, value)`, mirroring sdbusplus which names a
    /// `default` entry `DefaultService` (overriding any `name` key).
    pub fn effective(&self) -> (String, String) {
        match &self.default {
            Some(d) => ("DefaultService".to_string(), d.clone()),
            None => (self.name.clone(), self.value.clone()),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Association {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub reverse_name: String,
    #[serde(default)]
    pub required_endpoint_interfaces: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ErrorEntry {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub errno: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct EventFile {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub errors: Vec<EventEntry>,
    #[serde(default)]
    pub events: Vec<EventEntry>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct EventEntry {
    pub name: String,
    #[serde(default)]
    pub severity: String,
    #[serde(default)]
    pub errno: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub metadata: Vec<EventMetadata>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct EventMetadata {
    #[serde(default)]
    pub name: String,
    #[serde(rename = "type", default)]
    pub type_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub primary: bool,
}

/// Validate a dotted D-Bus interface name (`A.B.C`).
///
/// Only `A-Za-z0-9_` segments starting with a letter or underscore are
/// accepted. This rejects `..`, `/`, `\`, and absolute paths so the
/// `dotted.replace('.', "/")` mapping below cannot escape `rootdir`.
pub fn validate_dotted(dotted: &str) -> Result<()> {
    use anyhow::bail;
    if dotted.is_empty() {
        bail!("invalid empty interface name");
    }
    if dotted.starts_with('.') || dotted.ends_with('.') || dotted.contains("..") {
        bail!("invalid interface name: {dotted}");
    }
    for seg in dotted.split('.') {
        let mut chars = seg.chars();
        match chars.next() {
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
            _ => bail!("invalid interface name segment in: {dotted}"),
        }
        if !seg.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            bail!("invalid interface name segment in: {dotted}");
        }
    }
    Ok(())
}

fn join_under(rootdir: &Path, dotted: &str, suffix: &str) -> Result<std::path::PathBuf> {
    validate_dotted(dotted)?;
    let rel = dotted.replace('.', "/") + suffix;
    Ok(rootdir.join(rel))
}

pub fn interface_path(rootdir: &Path, dotted: &str) -> std::path::PathBuf {
    // Fallible validation happens in `load_*`; keep this infallible for
    // existing callers but never emit an absolute path.
    match join_under(rootdir, dotted, ".interface.yaml") {
        Ok(p) => p,
        Err(_) => rootdir.join("__invalid__.interface.yaml"),
    }
}

pub fn load_interface(rootdir: &Path, dotted: &str) -> Result<(String, Interface)> {
    let p = join_under(rootdir, dotted, ".interface.yaml")?;
    let text = std::fs::read_to_string(&p).with_context(|| format!("read {}", p.display()))?;
    let iface: Interface =
        noyalib::from_str(&text).with_context(|| format!("parse {}", p.display()))?;
    Ok((dotted.to_string(), iface))
}

pub fn load_errors(rootdir: &Path, dotted: &str) -> Result<Vec<ErrorEntry>> {
    let p = join_under(rootdir, dotted, ".errors.yaml")?;
    let text = std::fs::read_to_string(&p).with_context(|| format!("read {}", p.display()))?;
    noyalib::from_str(&text).with_context(|| format!("parse {}", p.display()))
}

pub fn load_events(rootdir: &Path, dotted: &str) -> Result<EventFile> {
    let p = join_under(rootdir, dotted, ".events.yaml")?;
    let text = std::fs::read_to_string(&p).with_context(|| format!("read {}", p.display()))?;
    noyalib::from_str(&text).with_context(|| format!("parse {}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phosphor_root() -> std::path::PathBuf {
        if let Some(dir) = std::option_env!("PHOSPHOR_YAML_DIR") {
            return std::path::PathBuf::from(dir);
        }
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../phosphor-dbus-interfaces/yaml")
    }

    fn requires_phosphor() -> Option<std::path::PathBuf> {
        let root = phosphor_root();
        if !root.is_dir() {
            eprintln!("skipping: phosphor YAML not found at {}", root.display());
            return None;
        }
        Some(root)
    }

    #[test]
    fn loads_sensor_value() {
        let Some(root) = requires_phosphor() else {
            return;
        };
        let (_, i) = load_interface(&root, "xyz.openbmc_project.Sensor.Value").unwrap();
        assert!(!i.properties.is_empty());
        assert_eq!(i.enumerations.len(), 1);
        assert_eq!(i.enumerations[0].name, "Unit");
        assert!(i.paths.iter().any(|p| p.namespace.is_some()));
    }

    #[test]
    fn loads_software_update() {
        let Some(root) = requires_phosphor() else {
            return;
        };
        let (_, i) = load_interface(&root, "xyz.openbmc_project.Software.Update").unwrap();
        assert_eq!(i.methods.len(), 1);
        assert_eq!(i.methods[0].name, "StartUpdate");
        assert_eq!(i.methods[0].errors.len(), 5);
    }

    #[test]
    fn loads_errors() {
        let Some(root) = requires_phosphor() else {
            return;
        };
        let e = load_errors(&root, "xyz.openbmc_project.Common").unwrap();
        assert!(e.iter().any(|x| x.name == "InvalidArgument"));
    }

    #[test]
    fn loads_events() {
        let Some(root) = requires_phosphor() else {
            return;
        };
        let e = load_events(&root, "xyz.openbmc_project.Common").unwrap();
        assert!(!e.errors.is_empty());
    }

    #[test]
    fn service_names_shapes() {
        let Some(root) = requires_phosphor() else {
            return;
        };
        let (_, i) = load_interface(&root, "xyz.openbmc_project.ObjectMapper").unwrap();
        match i.service_names {
            ServiceNames::Singleton { .. } | ServiceNames::List(_) | ServiceNames::None => {}
        }
    }

    #[test]
    fn missing_interface_errors() {
        let Some(root) = requires_phosphor() else {
            return;
        };
        assert!(load_interface(&root, "xyz.openbmc_project.Does.Not.Exist").is_err());
    }
}
