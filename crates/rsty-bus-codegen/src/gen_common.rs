use crate::dbus_type::DbusType;
use crate::naming::Names;
use crate::rust_type::{
    rust_type, variant_case_name, variant_name_for_param, variant_name_for_property,
    variant_name_for_return, variant_name_for_signal_prop,
};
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
    for (vname, items) in collect_variants(iface) {
        out.push_str(&render_variant_enum(dotted, &vname, &items));
    }
    for p in &iface.properties {
        if let Some(d) = render_default_const(dotted, iface, p) {
            out.push_str(&d);
        }
    }
    let _ = names;
    out
}

/// `pub const DEFAULT_<PROP>` for scalar/enum-typed property defaults.
fn render_default_const(
    dotted: &str,
    iface: &Interface,
    prop: &crate::yaml::PropField,
) -> Option<String> {
    let default = prop.default.as_ref()?;
    let t = crate::dbus_type::parse(&prop.type_name).ok()?;
    if matches!(
        t,
        crate::dbus_type::DbusType::String
            | crate::dbus_type::DbusType::ObjectPath
            | crate::dbus_type::DbusType::Signature
    ) {
        // No const String; emit the default as &str.
        if let serde_yaml::Value::String(s) = default {
            let name = format!("DEFAULT_{}", heck::AsShoutySnakeCase(prop.name.as_str()));
            return Some(format!("pub const {name}: &str = {s:?};\n\n"));
        }
        return None;
    }
    let ty = rust_type(&prop.type_name, dotted, None, false).ok()?;
    let expr = default_expr(dotted, iface, &t, default)?;
    let name = format!("DEFAULT_{}", heck::AsShoutySnakeCase(prop.name.as_str()));
    Some(format!("pub const {name}: {ty} = {expr};\n\n"))
}

fn default_expr(
    dotted: &str,
    iface: &Interface,
    t: &DbusType,
    default: &serde_yaml::Value,
) -> Option<String> {
    use serde_yaml::Value as Y;
    match (t, default) {
        (DbusType::Boolean, Y::Bool(b)) => Some(b.to_string()),
        (DbusType::Byte, n)
        | (DbusType::Int16, n)
        | (DbusType::UInt16, n)
        | (DbusType::Int32, n)
        | (DbusType::UInt32, n)
        | (DbusType::Int64, n)
        | (DbusType::UInt64, n)
        | (DbusType::Size, n)
        | (DbusType::Ssize, n) => int_default(t, n),
        (DbusType::Double, Y::Number(n)) => Some(n.to_string()),
        (DbusType::Double, Y::String(s)) => float_special(s),
        (DbusType::Enum(path), Y::String(s)) => enum_default(dotted, iface, path, s),
        _ => None,
    }
}

fn int_default(t: &DbusType, n: &serde_yaml::Value) -> Option<String> {
    use serde_yaml::Value as Y;
    match n {
        Y::Number(num) => Some(num.to_string()),
        Y::String(s) => match s.to_ascii_lowercase().as_str() {
            "maxint" => Some(format!("{}::MAX", int_ty(t)?)),
            "minint" => Some(format!("{}::MIN", int_ty(t)?)),
            _ => None,
        },
        _ => None,
    }
}

fn int_ty(t: &DbusType) -> Option<&'static str> {
    Some(match t {
        DbusType::Byte => "u8",
        DbusType::Int16 => "i16",
        DbusType::UInt16 => "u16",
        DbusType::Int32 => "i32",
        DbusType::UInt32 => "u32",
        DbusType::Int64 => "i64",
        DbusType::UInt64 => "u64",
        DbusType::Size => "u64",
        DbusType::Ssize => "i64",
        _ => return None,
    })
}

fn float_special(s: &str) -> Option<String> {
    match s.to_ascii_lowercase().as_str() {
        "nan" => Some("f64::NAN".into()),
        "infinity" => Some("f64::INFINITY".into()),
        "-infinity" => Some("f64::NEG_INFINITY".into()),
        "epsilon" => Some("f64::EPSILON".into()),
        _ => None,
    }
}

fn enum_default(dotted: &str, iface: &Interface, path: &str, value: &str) -> Option<String> {
    let local = path.strip_prefix("self.")?;
    let e = iface.enumerations.iter().find(|e| e.name == local)?;
    let bare = value.rsplit('.').next().unwrap_or(value);
    let v = e.values.iter().find(|v| v.name == bare)?;
    let ty = rust_type(&format!("enum[{path}]"), dotted, None, false).ok()?;
    Some(format!("{ty}::{}", v.name.to_upper_camel_case()))
}

fn collect_variants(iface: &Interface) -> Vec<(String, Vec<DbusType>)> {
    let mut out = Vec::new();
    for p in &iface.properties {
        if let Ok(crate::dbus_type::DbusType::Variant(items)) =
            crate::dbus_type::parse(&p.type_name)
        {
            out.push((variant_name_for_property(&p.name), items));
        }
    }
    for m in &iface.methods {
        for p in &m.parameters {
            if let Ok(crate::dbus_type::DbusType::Variant(items)) =
                crate::dbus_type::parse(&p.type_name)
            {
                out.push((variant_name_for_param(&m.name, &p.name), items));
            }
        }
        for (i, r) in m.returns.iter().enumerate() {
            if let Ok(crate::dbus_type::DbusType::Variant(items)) =
                crate::dbus_type::parse(&r.type_name)
            {
                out.push((variant_name_for_return(&m.name, i), items));
            }
        }
    }
    for s in &iface.signals {
        for p in &s.properties {
            if let Ok(crate::dbus_type::DbusType::Variant(items)) =
                crate::dbus_type::parse(&p.type_name)
            {
                out.push((variant_name_for_signal_prop(&s.name, &p.name), items));
            }
        }
    }
    out
}

fn render_variant_enum(_iface: &str, name: &str, items: &[DbusType]) -> String {
    let mut out = String::new();
    out.push_str("#[derive(Debug, Clone, PartialEq)]\n");
    out.push_str(&format!("pub enum {name} {{\n"));
    let mut cases: Vec<(String, String)> = Vec::new();
    for (i, t) in items.iter().enumerate() {
        let case = variant_case_name(t, i);
        let ty = if matches!(t, DbusType::UnixFd) {
            // Owned fds are neither Clone nor convertible; keep this member open.
            "::zbus::zvariant::OwnedValue".into()
        } else {
            rust_type(&dbus_type_to_yaml(t), _iface, None, false)
                .unwrap_or("::zbus::zvariant::OwnedValue".into())
        };
        cases.push((case.clone(), ty.clone()));
        out.push_str(&format!("    {case}({ty}),\n"));
    }
    out.push_str("}\n\n");
    out.push_str(&format!(
        "impl ::zbus::zvariant::Type for {name} {{\n    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Variant;\n}}\n\n"
    ));
    out.push_str(&format!("impl ::std::convert::From<{name}> for ::zbus::zvariant::OwnedValue {{\n    fn from(v: {name}) -> Self {{\n"));
    out.push_str("        match v {\n");
    for (case, _) in &cases {
        out.push_str(&format!(
            "            {name}::{case}(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect(\"variant member converts\"),\n"
        ));
    }
    out.push_str("        }\n    }\n}\n\n");
    out.push_str(&format!("impl<'a> ::std::convert::From<{name}> for ::zbus::zvariant::Value<'a> {{\n    fn from(v: {name}) -> Self {{\n"));
    out.push_str("        match v {\n");
    for (case, _) in &cases {
        out.push_str(&format!(
            "            {name}::{case}(x) => Self::from(x),\n"
        ));
    }
    out.push_str("        }\n    }\n}\n\n");
    out.push_str(&format!("impl ::serde::Serialize for {name} {{\n    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {{\n"));
    out.push_str(
        "        <::zbus::zvariant::OwnedValue as ::serde::Serialize>::serialize(&::zbus::zvariant::OwnedValue::from(self.clone()), s)\n    }\n}\n\n"
    );
    out.push_str(&format!("impl<'de> ::serde::Deserialize<'de> for {name} {{\n    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {{\n"));
    out.push_str(
        "        let v = <::zbus::zvariant::OwnedValue as ::serde::Deserialize>::deserialize(d)?;\n        <Self as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v).map_err(::serde::de::Error::custom)\n    }\n}\n\n"
    );
    out.push_str(&format!("impl ::std::convert::TryFrom<::zbus::zvariant::OwnedValue> for {name} {{\n    type Error = ::zbus::zvariant::Error;\n    fn try_from(v: ::zbus::zvariant::OwnedValue) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {{\n"));
    let mut open_fallthrough: Option<String> = None;
    for (case, ty) in &cases {
        if ty == "::zbus::zvariant::OwnedValue" {
            // Infallible: only the first open member can be a fallthrough.
            if open_fallthrough.is_none() {
                open_fallthrough = Some(case.clone());
            }
            continue;
        }
        out.push_str(&format!(
            "        if let ::std::result::Result::Ok(x) = <{ty} as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) {{ return ::std::result::Result::Ok({name}::{case}(x)); }}\n"
        ));
    }
    match open_fallthrough {
        Some(case) => out.push_str(&format!(
            "        ::std::result::Result::Ok({name}::{case}(v))\n    }}\n}}\n\n"
        )),
        None => out.push_str(
            "        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)\n    }\n}\n\n",
        ),
    }
    out
}

fn dbus_type_to_yaml(t: &DbusType) -> String {
    match t {
        DbusType::Byte => "byte".into(),
        DbusType::Boolean => "boolean".into(),
        DbusType::Int16 => "int16".into(),
        DbusType::UInt16 => "uint16".into(),
        DbusType::Int32 => "int32".into(),
        DbusType::UInt32 => "uint32".into(),
        DbusType::Int64 => "int64".into(),
        DbusType::UInt64 => "uint64".into(),
        DbusType::Size => "size".into(),
        DbusType::Ssize => "ssize".into(),
        DbusType::Double => "double".into(),
        DbusType::UnixFd => "unixfd".into(),
        DbusType::String => "string".into(),
        DbusType::ObjectPath => "object_path".into(),
        DbusType::Signature => "signature".into(),
        DbusType::Array(i) => format!("array[{}]", dbus_type_to_yaml(i)),
        DbusType::Set(i) => format!("set[{}]", dbus_type_to_yaml(i)),
        DbusType::Dict(k, v) => format!("dict[{}, {}]", dbus_type_to_yaml(k), dbus_type_to_yaml(v)),
        DbusType::Struct(items) => {
            let parts: Vec<_> = items.iter().map(dbus_type_to_yaml).collect();
            format!("struct[{}]", parts.join(", "))
        }
        DbusType::Variant(items) => {
            let parts: Vec<_> = items.iter().map(dbus_type_to_yaml).collect();
            format!("variant[{}]", parts.join(", "))
        }
        DbusType::Enum(p) => format!("enum[{p}]"),
    }
}

fn render_enum(iface: &str, enum_name: &str, values: &[&str]) -> String {
    let ty = crate::rust_type::safe_enum_name(&enum_name.to_upper_camel_case());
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
        "impl ::zbus::zvariant::Basic for {ty} {{\n    const SIGNATURE_CHAR: char = 's';\n    const SIGNATURE_STR: &'static str = \"s\";\n}}\n\n"
    ));
    out.push_str(&format!(
        "impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for {ty} {{\n    type Error = ::zbus::zvariant::Error;\n    fn try_from(v: ::zbus::zvariant::Value<'a>) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {{\n        match v {{\n            ::zbus::zvariant::Value::Str(s) => Self::from_str(&s).ok_or(::zbus::zvariant::Error::IncorrectType),\n            _ => Err(::zbus::zvariant::Error::IncorrectType),\n        }}\n    }}\n}}\n\n"
    ));
    out.push_str(&format!(
        "impl ::std::convert::TryFrom<::zbus::zvariant::OwnedValue> for {ty} {{\n    type Error = ::zbus::zvariant::Error;\n    fn try_from(v: ::zbus::zvariant::OwnedValue) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {{\n        let ve: ::zbus::zvariant::Value<'_> = v.into();\n        <Self as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(ve)\n    }}\n}}\n\n"
    ));
    out.push_str(&format!(
        "impl<'a> ::std::convert::From<{ty}> for ::zbus::zvariant::Value<'a> {{\n    fn from(v: {ty}) -> Self {{\n        Self::from(v.as_str().to_owned())\n    }}\n}}\n\n"
    ));
    out.push_str(&format!(
        "impl ::std::convert::From<{ty}> for ::zbus::zvariant::OwnedValue {{\n    fn from(v: {ty}) -> Self {{\n        Self::try_from(::zbus::zvariant::Value::from(v)).expect(\"string converts\")\n    }}\n}}\n\n"
    ));
    out.push_str(&format!(
        "impl ::serde::Serialize for {ty} {{\n    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {{\n        s.serialize_str(self.as_str())\n    }}\n}}\n\n"
    ));
    out.push_str(&format!(
        "impl<'de> ::serde::Deserialize<'de> for {ty} {{\n    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {{\n        let s = <::std::string::String as ::serde::Deserialize>::deserialize(d)?;\n        Self::from_str(&s).ok_or_else(|| ::serde::de::Error::custom(\"invalid enum string\"))\n    }}\n}}\n\n"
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

    #[test]
    fn scalar_defaults() {
        use serde_yaml::Value as Y;
        let mut iface = Interface::default();
        iface.properties.push(crate::yaml::PropField {
            name: "Enabled".into(),
            type_name: "boolean".into(),
            default: Some(Y::Bool(true)),
            ..Default::default()
        });
        iface.properties.push(crate::yaml::PropField {
            name: "Count".into(),
            type_name: "uint32".into(),
            default: Some(Y::Number(42.into())),
            ..Default::default()
        });
        iface.properties.push(crate::yaml::PropField {
            name: "Max".into(),
            type_name: "uint64".into(),
            default: Some(Y::String("maxint".into())),
            ..Default::default()
        });
        iface.properties.push(crate::yaml::PropField {
            name: "Limit".into(),
            type_name: "double".into(),
            default: Some(Y::String("infinity".into())),
            ..Default::default()
        });
        iface.properties.push(crate::yaml::PropField {
            name: "Name".into(),
            type_name: "string".into(),
            default: Some(Y::String("hi".into())),
            ..Default::default()
        });
        let code = render_common("x.Y.Z", &iface);
        assert!(code.contains("pub const DEFAULT_ENABLED: bool = true;"));
        assert!(code.contains("pub const DEFAULT_COUNT: u32 = 42;"));
        assert!(code.contains("pub const DEFAULT_MAX: u64 = u64::MAX;"));
        assert!(code.contains("pub const DEFAULT_LIMIT: f64 = f64::INFINITY;"));
        assert!(code.contains("pub const DEFAULT_NAME: &str = \"hi\";"));
    }

    #[test]
    fn enum_default_uses_bare_name() {
        use serde_yaml::Value as Y;
        let mut iface = Interface::default();
        iface.enumerations.push(crate::yaml::Enumeration {
            name: "Mode".into(),
            description: String::new(),
            values: vec![
                crate::yaml::EnumValue {
                    name: "Off".into(),
                    description: String::new(),
                },
                crate::yaml::EnumValue {
                    name: "On".into(),
                    description: String::new(),
                },
            ],
        });
        iface.properties.push(crate::yaml::PropField {
            name: "Mode".into(),
            type_name: "enum[self.Mode]".into(),
            default: Some(Y::String("Off".into())),
            ..Default::default()
        });
        let code = render_common("x.Y.Z", &iface);
        assert!(code.contains("pub const DEFAULT_MODE: Mode = Mode::Off;"));
    }
}
