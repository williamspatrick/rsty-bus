use crate::naming::Names;
use crate::yaml::Interface;
use heck::ToUpperCamelCase;

/// Render the shared `common` module for one interface.
pub fn render_common(dotted: &str, iface: &Interface) -> String {
    let names = Names::parse(dotted);
    let mut out = String::new();
    out.push_str(&format!("//! Common types for `{dotted}`.\n"));
    out.push_str(&format!(
        "pub const INTERFACE_NAME: &str = \"{dotted}\";\n\n"
    ));
    for e in &iface.enumerations {
        out.push_str(&render_enum(
            dotted,
            &e.name,
            &e.values.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(),
        ));
    }
    let _ = names;
    out
}

fn render_enum(iface: &str, enum_name: &str, values: &[&str]) -> String {
    let ty = enum_name.to_upper_camel_case();
    let mut out = String::new();
    out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]\n");
    out.push_str(&format!("pub enum {ty} {{\n"));
    for v in values {
        out.push_str(&format!("    {},\n", v.to_upper_camel_case()));
    }
    out.push_str("}\n\n");
    out.push_str(&format!("impl {ty} {{\n"));
    out.push_str("    pub fn as_str(self) -> &'static str {\n");
    out.push_str("        match self {\n");
    for v in values {
        out.push_str(&format!(
            "            Self::{} => \"{iface}.{enum_name}.{v}\",\n",
            v.to_upper_camel_case()
        ));
    }
    out.push_str("        }\n    }\n");
    out.push_str("    pub fn from_str(s: &str) -> Option<Self> {\n");
    out.push_str("        match s {\n");
    for v in values {
        out.push_str(&format!(
            "            \"{iface}.{enum_name}.{v}\" => Some(Self::{}),\n",
            v.to_upper_camel_case()
        ));
    }
    out.push_str("            _ => None,\n        }\n    }\n}\n\n");
    out.push_str(&format!(
        "impl ::zbus::zvariant::Type for {ty} {{\n    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Str;\n}}\n\n"
    ));
    out.push_str(&format!(
        "impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for {ty} {{\n    type Error = ::zbus::zvariant::Error;\n    fn try_from(v: ::zbus::zvariant::Value<'a>) -> Result<Self, Self::Error> {{\n        match v {{\n            ::zbus::zvariant::Value::Str(s) => Self::from_str(&s).ok_or(::zbus::zvariant::Error::IncorrectType),\n            _ => Err(::zbus::zvariant::Error::IncorrectType),\n        }}\n    }}\n}}\n\n"
    ));
    out.push_str(&format!(
        "impl ::serde::Serialize for {ty} {{\n    fn serialize<S: ::serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {{\n        s.serialize_str(self.as_str())\n    }}\n}}\n\n"
    ));
    out.push_str(&format!(
        "impl<'de> ::serde::Deserialize<'de> for {ty} {{\n    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {{\n        let s = <::std::string::String as ::serde::Deserialize>::deserialize(d)?;\n        Self::from_str(&s).ok_or_else(|| ::serde::de::Error::custom(\"invalid enum string\"))\n    }}\n}}\n\n"
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_unit_enum() {
        let mut iface = Interface::default();
        iface.enumerations.push(crate::yaml::Enumeration {
            name: "Unit".into(),
            description: String::new(),
            values: vec![
                crate::yaml::EnumValue {
                    name: "Watts".into(),
                    description: String::new(),
                },
                crate::yaml::EnumValue {
                    name: "Volts".into(),
                    description: String::new(),
                },
            ],
        });
        let code = render_common("xyz.openbmc_project.Sensor.Value", &iface);
        assert!(code.contains("pub enum Unit"));
        assert!(code.contains("xyz.openbmc_project.Sensor.Value.Unit.Watts"));
        assert!(code.contains("INTERFACE_NAME"));
    }

    #[test]
    fn empty_interface_still_has_name() {
        let code = render_common("x.Y.Z", &Interface::default());
        assert!(code.contains("x.Y.Z"));
    }
}
