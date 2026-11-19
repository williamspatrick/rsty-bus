use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Interface {
    #[serde(default)]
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
    pub default: Option<serde_yaml::Value>,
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

pub fn interface_path(rootdir: &Path, dotted: &str) -> std::path::PathBuf {
    rootdir.join(dotted.replace('.', "/") + ".interface.yaml")
}

pub fn load_interface(rootdir: &Path, dotted: &str) -> Result<(String, Interface)> {
    let p = interface_path(rootdir, dotted);
    let text = std::fs::read_to_string(&p).with_context(|| format!("read {}", p.display()))?;
    let iface: Interface =
        serde_yaml::from_str(&text).with_context(|| format!("parse {}", p.display()))?;
    Ok((dotted.to_string(), iface))
}

pub fn load_errors(rootdir: &Path, dotted: &str) -> Result<Vec<ErrorEntry>> {
    let p = rootdir.join(dotted.replace('.', "/") + ".errors.yaml");
    let text = std::fs::read_to_string(&p).with_context(|| format!("read {}", p.display()))?;
    serde_yaml::from_str(&text).with_context(|| format!("parse {}", p.display()))
}

pub fn load_events(rootdir: &Path, dotted: &str) -> Result<EventFile> {
    let p = rootdir.join(dotted.replace('.', "/") + ".events.yaml");
    let text = std::fs::read_to_string(&p).with_context(|| format!("read {}", p.display()))?;
    serde_yaml::from_str(&text).with_context(|| format!("parse {}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SENSOR: &str = "/home/apwillia/local/sync/openbmc-sources/phosphor-dbus-interfaces/yaml";

    #[test]
    fn loads_sensor_value() {
        let root = Path::new(SENSOR);
        let (_, i) = load_interface(root, "xyz.openbmc_project.Sensor.Value").unwrap();
        assert!(!i.properties.is_empty());
        assert_eq!(i.enumerations.len(), 1);
        assert_eq!(i.enumerations[0].name, "Unit");
        assert!(i.paths.iter().any(|p| p.namespace.is_some()));
    }

    #[test]
    fn loads_software_update() {
        let root = Path::new(SENSOR);
        let (_, i) = load_interface(root, "xyz.openbmc_project.Software.Update").unwrap();
        assert_eq!(i.methods.len(), 1);
        assert_eq!(i.methods[0].name, "StartUpdate");
        assert_eq!(i.methods[0].errors.len(), 5);
    }

    #[test]
    fn loads_errors() {
        let root = Path::new(SENSOR);
        let e = load_errors(root, "xyz.openbmc_project.Common").unwrap();
        assert!(e.iter().any(|x| x.name == "InvalidArgument"));
    }

    #[test]
    fn loads_events() {
        let root = Path::new(SENSOR);
        let e = load_events(root, "xyz.openbmc_project.Common").unwrap();
        assert!(!e.errors.is_empty());
    }

    #[test]
    fn service_names_shapes() {
        let root = Path::new(SENSOR);
        let (_, i) = load_interface(root, "xyz.openbmc_project.ObjectMapper").unwrap();
        match i.service_names {
            ServiceNames::Singleton { .. } | ServiceNames::List(_) | ServiceNames::None => {}
        }
    }

    #[test]
    fn missing_interface_errors() {
        let root = Path::new(SENSOR);
        assert!(load_interface(root, "xyz.openbmc_project.Does.Not.Exist").is_err());
    }
}
