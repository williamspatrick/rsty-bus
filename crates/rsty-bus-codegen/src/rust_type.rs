use crate::dbus_type::{parse, DbusType};
use anyhow::Result;

/// Maximum tuple arity representable on the wire.
///
/// Both `serde` and `zbus` only implement their serialization traits for
/// tuples up to this size, so anything larger cannot be packed into a single
/// D-Bus struct value.
pub(crate) const MAX_TUPLE_ARITY: usize = 16;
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
        DbusType::Size => "u64".into(),
        DbusType::Ssize => "i64".into(),
        DbusType::Double if ordered => "::rsty_bus::OrderedDouble".into(),
        DbusType::Double => "f64".into(),
        DbusType::UnixFd => "::zbus::OwnedFd".into(),
        DbusType::String => "::std::string::String".into(),
        DbusType::ObjectPath => "::zbus::OwnedObjectPath".into(),
        DbusType::Signature => "::zbus::Signature".into(),
        DbusType::Array(inner) => {
            format!("::std::vec::Vec<{}>", render(inner, iface, None, false)?)
        }
        DbusType::Set(inner) => {
            format!("::std::vec::Vec<{}>", render(inner, iface, None, false)?)
        }
        DbusType::Dict(k, v) => format!(
            "::std::collections::HashMap<{}, {}>",
            render(k, iface, None, false)?,
            render(v, iface, None, false)?
        ),
        DbusType::Struct(items) => {
            if items.len() > MAX_TUPLE_ARITY {
                anyhow::bail!(
                    "struct with {} members exceeds the {MAX_TUPLE_ARITY}-tuple limit",
                    items.len()
                );
            }
            let parts: Result<Vec<_>> = items
                .iter()
                .map(|i| render(i, iface, None, false))
                .collect();
            let joined = parts?.join(", ");
            if items.len() == 1 {
                // A parenthesized type is not a 1-tuple; keep the comma.
                format!("({joined},)")
            } else {
                format!("({joined})")
            }
        }
        DbusType::Variant(_items) => match variant_hint {
            Some(hint) => hint.to_upper_camel_case(),
            None => "::zbus::OwnedVariant".into(),
        },
        DbusType::Enum(path) => enum_rust_type(path, iface),
    })
}

/// Resolve `enum[...]` to a Rust type path.
pub fn enum_rust_type(path: &str, iface: &str) -> String {
    if let Some(local) = path.strip_prefix("self.") {
        return safe_enum_name(&local.to_upper_camel_case());
    }
    let _ = iface;
    let mut parts: Vec<String> = path.split('.').map(str::to_string).collect();
    let enum_name = safe_enum_name(&parts.pop().unwrap_or_default().to_upper_camel_case());
    let mods: Vec<String> = parts
        .iter()
        .map(|n| crate::naming::module_segment(n))
        .collect();
    format!("crate::{}::{enum_name}", mods.join("::"))
}

/// Some YAML enum names collide with Rust/prelude/zbus names that are in
/// scope inside `#[proxy]`/`#[interface]` expansions (`Type`, `Result`).
/// Suffix those with `Enum`; the D-Bus string values are unchanged.
pub fn safe_enum_name(camel: &str) -> String {
    match camel {
        "Type" | "Result" | "Error" | "Option" | "Value" | "Self" | "Self_" => {
            format!("{camel}Enum")
        }
        _ => {
            let fixed = crate::naming::fix_keyword(camel);
            // `fix_keyword` appends `_` for keywords; enum types must remain
            // UpperCamelCase, so use the `Enum` suffix instead.
            if fixed != camel {
                format!("{camel}Enum")
            } else {
                camel.to_string()
            }
        }
    }
}

/// Map a method/signal parameter type. File descriptors are borrowed.
pub fn rust_param_type(type_name: &str, iface: &str, variant_hint: Option<&str>) -> Result<String> {
    let t = parse(type_name)?;
    if matches!(t, DbusType::UnixFd) {
        return Ok("::zbus::Fd<'_>".into());
    }
    render(&t, iface, variant_hint, false)
}

/// Deterministic closed-variant enum name for each usage site.
pub fn variant_name_for_property(prop: &str) -> String {
    format!("{}Variant", prop.to_upper_camel_case())
}

pub fn variant_name_for_param(method: &str, param: &str) -> String {
    format!(
        "{}{}Variant",
        method.to_upper_camel_case(),
        param.to_upper_camel_case()
    )
}

pub fn variant_name_for_return(method: &str, idx: usize) -> String {
    format!("{}Return{idx}Variant", method.to_upper_camel_case())
}

pub fn variant_name_for_signal_prop(signal: &str, prop: &str) -> String {
    format!(
        "{}{}Variant",
        signal.to_upper_camel_case(),
        prop.to_upper_camel_case()
    )
}

/// Short variant-case name for one `variant[...]` member.
pub fn variant_case_name(t: &DbusType, idx: usize) -> String {
    match t {
        DbusType::Byte => "Byte".into(),
        DbusType::Boolean => "Boolean".into(),
        DbusType::Int16 => "Int16".into(),
        DbusType::UInt16 => "UInt16".into(),
        DbusType::Int32 => "Int32".into(),
        DbusType::UInt32 => "UInt32".into(),
        DbusType::Int64 => "Int64".into(),
        DbusType::UInt64 => "UInt64".into(),
        DbusType::Size => "Size".into(),
        DbusType::Ssize => "Ssize".into(),
        DbusType::Double => "Double".into(),
        DbusType::UnixFd => "UnixFd".into(),
        DbusType::String => "String".into(),
        DbusType::ObjectPath => "ObjectPath".into(),
        DbusType::Signature => "Signature".into(),
        DbusType::Array(_) => format!("Array{idx}"),
        DbusType::Set(_) => format!("Set{idx}"),
        DbusType::Dict(_, _) => format!("Dict{idx}"),
        DbusType::Struct(_) => format!("Struct{idx}"),
        DbusType::Variant(_) => format!("Variant{idx}"),
        DbusType::Enum(p) => {
            safe_enum_name(&p.rsplit('.').next().unwrap_or("Enum").to_upper_camel_case())
        }
    }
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
        assert_eq!(rust_type("size", "x.Y", None, false).unwrap(), "u64");
        assert_eq!(rust_type("ssize", "x.Y", None, false).unwrap(), "i64");
    }

    #[test]
    fn containers_map() {
        assert_eq!(
            rust_type("array[string]", "x.Y", None, false).unwrap(),
            "::std::vec::Vec<::std::string::String>"
        );
        assert_eq!(
            rust_type("set[string]", "x.Y", None, false).unwrap(),
            "::std::vec::Vec<::std::string::String>"
        );
        assert_eq!(
            rust_type("dict[string, uint32]", "x.Y", None, false).unwrap(),
            "::std::collections::HashMap<::std::string::String, u32>"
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

    #[test]
    fn colliding_enums_renamed() {
        assert_eq!(safe_enum_name("Type"), "TypeEnum");
        assert_eq!(safe_enum_name("Result"), "ResultEnum");
        assert_eq!(safe_enum_name("Unit"), "Unit");
        assert_eq!(
            rust_type("enum[self.Type]", "x.Y", None, false).unwrap(),
            "TypeEnum"
        );
    }

    #[test]
    fn fd_params_borrowed() {
        assert_eq!(
            rust_param_type("unixfd", "x.Y", None).unwrap(),
            "::zbus::Fd<'_>"
        );
        assert_eq!(
            rust_type("unixfd", "x.Y", None, false).unwrap(),
            "::zbus::OwnedFd"
        );
    }

    #[test]
    fn nested_variant_stays_open() {
        let t = rust_type(
            "dict[string, variant[string]]",
            "x.Y",
            Some("FooVariant"),
            false,
        )
        .unwrap();
        assert!(t.contains("OwnedVariant"));
        assert!(!t.contains("FooVariant"));
    }
}
