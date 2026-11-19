use crate::dbus_type::{parse, DbusType};
use anyhow::Result;
use heck::ToUpperCamelCase;

/// Map a YAML type string to a Rust type.
pub fn rust_type(
    type_name: &str,
    iface: &str,
    variant_hint: Option<&str>,
    ordered: bool,
) -> Result<String> {
    let t = parse(type_name)?;
    render(&t, iface, variant_hint, ordered)
}

fn render(t: &DbusType, iface: &str, variant_hint: Option<&str>, ordered: bool) -> Result<String> {
    Ok(match t {
        DbusType::Byte => "u8".into(),
        DbusType::Boolean => "bool".into(),
        DbusType::Int16 => "i16".into(),
        DbusType::UInt16 => "u16".into(),
        DbusType::Int32 => "i32".into(),
        DbusType::UInt32 => "u32".into(),
        DbusType::Int64 => "i64".into(),
        DbusType::UInt64 => "u64".into(),
        DbusType::Size => "usize".into(),
        DbusType::Ssize => "isize".into(),
        DbusType::Double if ordered => "::rsty_bus::OrderedDouble".into(),
        DbusType::Double => "f64".into(),
        DbusType::UnixFd => "::zbus::zvariant::OwnedFd".into(),
        DbusType::String => "::std::string::String".into(),
        DbusType::ObjectPath => "::zbus::zvariant::OwnedObjectPath".into(),
        DbusType::Signature => "::zbus::zvariant::OwnedSignature".into(),
        DbusType::Array(inner) => format!(
            "::std::vec::Vec<{}>",
            render(inner, iface, variant_hint, false)?
        ),
        DbusType::Set(inner) => format!(
            "::std::collections::BTreeSet<{}>",
            render(inner, iface, variant_hint, true)?
        ),
        DbusType::Dict(k, v) => format!(
            "::std::collections::BTreeMap<{}, {}>",
            render(k, iface, variant_hint, true)?,
            render(v, iface, variant_hint, false)?
        ),
        DbusType::Struct(items) => {
            let parts: Result<Vec<_>> = items
                .iter()
                .map(|i| render(i, iface, variant_hint, false))
                .collect();
            format!("({})", parts?.join(", "))
        }
        DbusType::Variant(items) => {
            let name = variant_hint.unwrap_or("Variant").to_upper_camel_case();
            let _ = items;
            name
        }
        DbusType::Enum(path) => enum_rust_type(path, iface),
    })
}

/// Resolve `enum[...]` to a Rust type path.
pub fn enum_rust_type(path: &str, iface: &str) -> String {
    if let Some(local) = path.strip_prefix("self.") {
        return local.to_upper_camel_case();
    }
    let _ = iface;
    let mut parts: Vec<String> = path.split('.').map(str::to_string).collect();
    let enum_name = parts.pop().unwrap_or_default().to_upper_camel_case();
    let mods: Vec<String> = parts
        .iter()
        .map(|n| heck::AsSnakeCase(n).to_string())
        .collect();
    format!("crate::{}::{enum_name}", mods.join("::"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bases_map() {
        assert_eq!(rust_type("byte", "x.Y", None, false).unwrap(), "u8");
        assert_eq!(rust_type("boolean", "x.Y", None, false).unwrap(), "bool");
        assert_eq!(rust_type("uint32", "x.Y", None, false).unwrap(), "u32");
        assert_eq!(rust_type("double", "x.Y", None, false).unwrap(), "f64");
        assert_eq!(
            rust_type("double", "x.Y", None, true).unwrap(),
            "::rsty_bus::OrderedDouble"
        );
        assert_eq!(rust_type("size", "x.Y", None, false).unwrap(), "usize");
        assert_eq!(rust_type("ssize", "x.Y", None, false).unwrap(), "isize");
    }

    #[test]
    fn containers_map() {
        assert_eq!(
            rust_type("array[string]", "x.Y", None, false).unwrap(),
            "::std::vec::Vec<::std::string::String>"
        );
        assert_eq!(
            rust_type("set[string]", "x.Y", None, false).unwrap(),
            "::std::collections::BTreeSet<::std::string::String>"
        );
        assert_eq!(
            rust_type("set[double]", "x.Y", None, false).unwrap(),
            "::std::collections::BTreeSet<::rsty_bus::OrderedDouble>"
        );
    }

    #[test]
    fn struct_maps_to_tuple() {
        let t = rust_type("struct[string, uint32]", "x.Y", None, false).unwrap();
        assert!(t.starts_with('(') && t.contains("u32"));
    }

    #[test]
    fn local_enum() {
        assert_eq!(
            rust_type("enum[self.Unit]", "x.Y", None, false).unwrap(),
            "Unit"
        );
    }
}
