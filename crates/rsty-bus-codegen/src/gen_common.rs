use crate::dbus_type::DbusType;
use crate::naming::Names;
use crate::rust_type::{
    rust_type, variant_case_name, variant_name_for_param, variant_name_for_property,
    variant_name_for_return, variant_name_for_signal_prop,
};
use crate::yaml::Interface;
use anyhow::Result;
use askama::Template;
use heck::ToUpperCamelCase;

/// Render the shared `common` module for one interface.
pub fn render_common(dotted: &str, iface: &Interface) -> Result<String> {
    crate::flags::check(dotted, iface)?;
    crate::naming::validate_dbus_iface(dotted)?;
    for e in &iface.enumerations {
        crate::naming::validate_dbus_member(&e.name)?;
        for v in &e.values {
            crate::naming::validate_dbus_member(&v.name)?;
        }
    }
    let names = Names::parse(dotted);
    let mut out = format!(
        "//! Common types for `{dotted}`.\npub const INTERFACE_NAME: &str = {};\n\n",
        crate::naming::rust_string_literal(dotted),
    );
    let mut seen_types: std::collections::HashSet<String> = std::collections::HashSet::new();
    for e in &iface.enumerations {
        let ty = crate::rust_type::safe_enum_name(&heck::ToUpperCamelCase::to_upper_camel_case(
            e.name.as_str(),
        ));
        crate::naming::validate_rust_ident(&ty)?;
        if !seen_types.insert(ty.clone()) {
            anyhow::bail!("{dotted}: duplicate enum type `{ty}`");
        }
    }
    for e in &iface.enumerations {
        out.push_str(&render_enum(
            dotted,
            &e.name,
            &e.values.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(),
        )?);
    }
    for (vname, items) in collect_variants(iface) {
        crate::naming::validate_rust_ident(&vname)?;
        if !seen_types.insert(vname.clone()) {
            anyhow::bail!("{dotted}: duplicate variant type `{vname}`");
        }
        out.push_str(&render_variant_enum(dotted, &vname, &items)?);
    }
    for m in &iface.methods {
        if m.parameters.len() > crate::rust_type::MAX_TUPLE_ARITY {
            out.push_str(&render_wide_struct(dotted, m)?);
        }
    }
    for p in &iface.properties {
        if let Some(d) = render_default_const(dotted, iface, p) {
            out.push_str(&d);
        }
    }
    if !iface.properties.is_empty() {
        out.push_str(&render_properties(dotted, iface)?);
    }
    out.push_str(&render_paths_and_services(dotted, iface)?);
    let _ = names;
    Ok(out)
}

/// `pub const PATH_*` / `pub const SERVICE_*` for paths and service names.
///
/// Mirrors sdbusplus `common.hpp` path/service-name constants, flattened to
/// one const per entry (`PATH_<NAME>`, `PATH_<PARENT>_<SEGMENT>`).
/// Invalid values fail generation, matching sdbusplus raising `ValueError`.
fn render_paths_and_services(dotted: &str, iface: &Interface) -> Result<String> {
    let mut out = String::new();
    for p in &iface.paths {
        let vp = validated_path(dotted, p)?;
        let base = format!("PATH_{}", heck::AsShoutySnakeCase(vp.name.as_str()));
        crate::naming::validate_rust_ident(&base)?;
        out.push_str(&format!(
            "pub const {base}: &str = {};\n\n",
            crate::naming::rust_string_literal(&vp.value)
        ));
        for (seg_name, seg_value) in vp.segments {
            let seg = format!("{base}_{}", heck::AsShoutySnakeCase(seg_name.as_str()));
            crate::naming::validate_rust_ident(&seg)?;
            out.push_str(&format!(
                "pub const {seg}: &str = {};\n\n",
                crate::naming::rust_string_literal(&seg_value)
            ));
        }
    }
    let services = match &iface.service_names {
        crate::yaml::ServiceNames::None => vec![],
        crate::yaml::ServiceNames::Singleton { default, .. } => {
            vec![("SERVICE_NAME".to_string(), default.clone())]
        }
        crate::yaml::ServiceNames::List(entries) if entries.len() == 1 => {
            vec![("SERVICE_NAME".to_string(), entries[0].effective().1)]
        }
        crate::yaml::ServiceNames::List(entries) => entries
            .iter()
            .map(|e| {
                let (n, v) = e.effective();
                (
                    format!("SERVICE_{}", heck::AsShoutySnakeCase(n.as_str())),
                    v,
                )
            })
            .collect(),
    };
    for (name, value) in services {
        validated_service_name(dotted, &value)?;
        crate::naming::validate_rust_ident(&name)?;
        out.push_str(&format!(
            "pub const {name}: &str = {};\n\n",
            crate::naming::rust_string_literal(&value)
        ));
    }
    Ok(out)
}

/// A path entry after sdbusplus-style normalization and validation.
struct ValidatedPath {
    name: String,
    value: String,
    segments: Vec<(String, String)>,
}

/// Effective `(const-name, value)` for a path entry, mirroring sdbusplus
/// `Path`: `namespace:`/`instance:` entries are named `NamespacePath` /
/// `InstancePath`, and empty segment values default to the snake-cased name.
fn validated_path(dotted: &str, p: &crate::yaml::DbusPath) -> anyhow::Result<ValidatedPath> {
    let (name, value) = match (&p.namespace, &p.instance) {
        (Some(n), _) => ("NamespacePath".to_string(), n.clone()),
        (None, Some(i)) => ("InstancePath".to_string(), i.clone()),
        (None, None) => (p.name.clone(), p.value.clone()),
    };
    if value.is_empty() {
        anyhow::bail!("{dotted}: invalid empty path");
    }
    if !value.starts_with('/') {
        anyhow::bail!("{dotted}: paths must start with /: {value}");
    }
    check_path_segments(dotted, &value)?;
    let mut segments = Vec::new();
    for s in &p.segments {
        if s.name.is_empty() {
            anyhow::bail!("{dotted}: path segments need a name");
        }
        let v = if s.value.is_empty() {
            heck::AsSnakeCase(s.name.as_str()).to_string()
        } else {
            s.value.clone()
        };
        if v.starts_with('/') {
            anyhow::bail!("{dotted}: segments cannot start with /: {v}");
        }
        check_path_segments(dotted, &v)?;
        segments.push((s.name.clone(), v));
    }
    Ok(ValidatedPath {
        name,
        value,
        segments,
    })
}

fn check_path_segments(dotted: &str, value: &str) -> anyhow::Result<()> {
    // Validate each '/'-separated piece: non-empty, alnum/underscore only.
    // A leading '/' produces one empty first piece, which is skipped.
    for (i, piece) in value.split('/').enumerate() {
        if i == 0 && value.starts_with('/') {
            continue;
        }
        if piece.is_empty() {
            anyhow::bail!("{dotted}: paths cannot have consecutive /: {value}");
        }
        if piece
            .chars()
            .any(|c| !(c.is_ascii_alphanumeric() || c == '_'))
        {
            anyhow::bail!("{dotted}: path contains illegal characters: {value}");
        }
    }
    Ok(())
}

/// Mirror of sdbusplus `ServiceName` validation.
fn validated_service_name(dotted: &str, value: &str) -> anyhow::Result<()> {
    if value.is_empty() {
        anyhow::bail!("{dotted}: invalid empty service-name");
    }
    for s in value.split('.') {
        if s.is_empty() {
            anyhow::bail!("{dotted}: service names cannot have consecutive .: {value}");
        }
        if s.chars().any(|c| !(c.is_ascii_alphanumeric() || c == '_')) {
            anyhow::bail!("{dotted}: service name contains illegal characters: {value}");
        }
        if s.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            anyhow::bail!("{dotted}: service name segments may not start with a number: {value}");
        }
    }
    Ok(())
}

/// `pub struct <Class>Properties` + batch unpack from a property map.
///
/// Mirrors sdbusplus `properties_t`/`unpack`: unknown map entries are
/// ignored, wrong types are an error, and a missing key falls back to the
/// YAML default when one exists.
fn render_properties(dotted: &str, iface: &Interface) -> Result<String> {
    #[derive(askama::Template)]
    #[template(path = "properties.rs", escape = "none")]
    struct PropertiesTemplate {
        name: String,
        fields: Vec<PropertiesField>,
    }

    struct PropertiesField {
        rust_name: String,
        dbus_name: String,
        ty: String,
        missing: String,
    }

    let mut fields = Vec::new();
    for p in &iface.properties {
        let hint = crate::rust_type::variant_name_for_property(&p.name);
        let t = crate::dbus_type::parse(&p.type_name)?;
        let ty = rust_type(&p.type_name, dotted, Some(&hint), false)?;
        // The `None` arm sits in value position: defaults must already have
        // the field type, otherwise diverge with an early return.
        let missing = match render_default_const(dotted, iface, p) {
            Some(_) if path_like(&t) => {
                let name = default_const_name(&p.name);
                format!(
                    "match {ty}::try_from({name}) {{ Ok(v) => v, Err(_) => return ::std::result::Result::Err(::zbus::Error::Failure(::std::string::String::from(\"property '{}': invalid default\"))) }}",
                    p.name
                )
            }
            Some(_) => {
                let name = default_const_name(&p.name);
                if ty == "::std::string::String" {
                    format!("{name}.to_owned()")
                } else {
                    name
                }
            }
            None => format!(
                "return ::std::result::Result::Err(::zbus::Error::Failure(::std::string::String::from(\"property '{}': missing\")))",
                p.name
            ),
        };
        fields.push(PropertiesField {
            rust_name: crate::naming::fix_keyword(&heck::AsSnakeCase(p.name.as_str()).to_string()),
            dbus_name: p.name.clone(),
            ty,
            missing,
        });
    }
    PropertiesTemplate {
        name: format!("{}Properties", crate::naming::classname_upper(dotted)),
        fields,
    }
    .render()
    .map_err(|e| anyhow::anyhow!("{e}"))
}

/// Object paths and signatures have owned Rust types but `&str` defaults.
fn path_like(t: &crate::dbus_type::DbusType) -> bool {
    matches!(
        t,
        crate::dbus_type::DbusType::ObjectPath | crate::dbus_type::DbusType::Signature
    )
}

/// Named argument struct for a wide method (more parameters than fit in a
/// tuple). Both sides use it: the client builds it instead of a tuple, and
/// the server takes it as a single struct parameter. Deriving `Type` keeps
/// introspection accurate; the derive macros have no field-count limit.
fn render_wide_struct(dotted: &str, m: &crate::yaml::Method) -> Result<String> {
    #[derive(askama::Template)]
    #[template(path = "wide_struct.rs", escape = "none")]
    struct WideStructTemplate {
        name: String,
        fields: Vec<WideField>,
    }

    struct WideField {
        rust_name: String,
        ty: String,
    }

    let fields: Vec<WideField> = m
        .parameters
        .iter()
        .map(|p| {
            let hint = crate::rust_type::variant_name_for_param(&m.name, &p.name);
            Ok(WideField {
                rust_name: crate::naming::fix_keyword(
                    &heck::AsSnakeCase(p.name.as_str()).to_string(),
                ),
                ty: crate::rust_type::rust_param_type(&p.type_name, dotted, Some(&hint))?,
            })
        })
        .collect::<Result<_>>()?;
    WideStructTemplate {
        name: crate::naming::wide_args_name(&m.name),
        fields,
    }
    .render()
    .map_err(|e| anyhow::anyhow!("{e}"))
}

/// `pub const DEFAULT_<PROP>` for scalar/enum-typed property defaults.
fn default_const_name(prop_name: &str) -> String {
    format!("DEFAULT_{}", heck::AsShoutySnakeCase(prop_name))
}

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
        if let noyalib::Value::String(s) = default {
            let name = default_const_name(&prop.name);
            return Some(format!("pub const {name}: &str = {s:?};\n\n"));
        }
        return None;
    }
    let ty = rust_type(&prop.type_name, dotted, None, false).ok()?;
    let expr = default_expr(dotted, iface, &t, default)?;
    let name = default_const_name(&prop.name);
    Some(format!("pub const {name}: {ty} = {expr};\n\n"))
}

fn default_expr(
    dotted: &str,
    iface: &Interface,
    t: &DbusType,
    default: &noyalib::Value,
) -> Option<String> {
    use noyalib::Value as Y;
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
        (DbusType::Double, Y::Number(n)) => {
            let f = n.as_f64();
            if f.is_nan() {
                Some("f64::NAN".into())
            } else if f == f64::INFINITY {
                Some("f64::INFINITY".into())
            } else if f == f64::NEG_INFINITY {
                Some("f64::NEG_INFINITY".into())
            } else {
                Some(n.to_string())
            }
        }
        (DbusType::Double, Y::String(s)) => float_special(s),
        (DbusType::Enum(path), Y::String(s)) => enum_default(dotted, iface, path, s),
        _ => None,
    }
}

fn int_default(t: &DbusType, n: &noyalib::Value) -> Option<String> {
    use noyalib::Value as Y;
    match n {
        Y::Number(num) => {
            let (lo, hi) = int_range(t)?;
            if let Some(i) = num.as_i64() {
                if (lo..=hi).contains(&(i as i128)) {
                    return Some(num.to_string());
                }
            } else if let Some(u) = num.as_u64() {
                if (lo..=hi).contains(&(u as i128)) {
                    return Some(num.to_string());
                }
            } else if num.is_float() {
                // Float literal for an integer property; skip rather than
                // emit a const that would not compile.
            }
            None
        }
        Y::String(s) => match s.to_ascii_lowercase().as_str() {
            "maxint" => Some(format!("{}::MAX", int_ty(t)?)),
            "minint" => Some(format!("{}::MIN", int_ty(t)?)),
            _ => None,
        },
        _ => None,
    }
}

/// Inclusive `(min, max)` range for YAML integer types.
fn int_range(t: &DbusType) -> Option<(i128, i128)> {
    Some(match t {
        DbusType::Byte => (u8::MIN as i128, u8::MAX as i128),
        DbusType::Int16 => (i16::MIN as i128, i16::MAX as i128),
        DbusType::UInt16 => (u16::MIN as i128, u16::MAX as i128),
        DbusType::Int32 => (i32::MIN as i128, i32::MAX as i128),
        DbusType::UInt32 => (u32::MIN as i128, u32::MAX as i128),
        DbusType::Int64 => (i64::MIN as i128, i64::MAX as i128),
        DbusType::UInt64 => (0, u64::MAX as i128),
        DbusType::Size => (0, u64::MAX as i128),
        DbusType::Ssize => (i64::MIN as i128, i64::MAX as i128),
        _ => return None,
    })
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

fn render_variant_enum(_iface: &str, name: &str, items: &[DbusType]) -> Result<String> {
    #[derive(askama::Template)]
    #[template(path = "variant.rs", escape = "none")]
    struct VariantTemplate {
        name: String,
        cases: Vec<VariantCase>,
        closed: Vec<VariantCase>,
        has_open: bool,
        open_case: String,
    }

    #[derive(Clone)]
    struct VariantCase {
        case: String,
        ty: String,
    }

    let mut cases: Vec<VariantCase> = Vec::new();
    let mut used: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (i, t) in items.iter().enumerate() {
        // Duplicate member shapes (e.g. variant[int32, int32]) would emit
        // duplicate case names; disambiguate with a numeric suffix.
        let mut case = variant_case_name(t, i);
        let mut n = 2;
        while !used.insert(case.clone()) {
            case = format!("{}{}", variant_case_name(t, i), n);
            n += 1;
        }
        let ty = if contains_fd(t) {
            // Owned fds are neither Clone nor convertible, and any container
            // holding one cannot round-trip through `Variant`; keep open.
            "::zbus::OwnedVariant".to_string()
        } else {
            rust_type(&dbus_type_to_yaml(t), _iface, None, false)?
        };
        cases.push(VariantCase { case, ty });
    }
    let mut closed: Vec<VariantCase> = Vec::new();
    let mut open_case = String::new();
    for c in &cases {
        if c.ty == "::zbus::OwnedVariant" {
            // Infallible: only the first open member can be a fallthrough.
            if open_case.is_empty() {
                open_case = c.case.clone();
            }
        } else {
            closed.push(c.clone());
        }
    }
    VariantTemplate {
        name: name.to_string(),
        cases,
        closed,
        has_open: !open_case.is_empty(),
        open_case,
    }
    .render()
    .map_err(|e| anyhow::anyhow!("{e}"))
}

fn contains_fd(t: &DbusType) -> bool {
    match t {
        DbusType::UnixFd => true,
        DbusType::Array(inner) | DbusType::Set(inner) => contains_fd(inner),
        DbusType::Dict(k, v) => contains_fd(k) || contains_fd(v),
        DbusType::Struct(items) | DbusType::Variant(items) => items.iter().any(contains_fd),
        _ => false,
    }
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

fn render_enum(iface: &str, enum_name: &str, values: &[&str]) -> Result<String> {
    #[derive(askama::Template)]
    #[template(path = "enum.rs", escape = "none")]
    struct EnumTemplate<'a> {
        ty: String,
        iface: &'a str,
        enum_name: &'a str,
        values: Vec<EnumValueView<'a>>,
    }

    struct EnumValueView<'a> {
        camel: String,
        name: &'a str,
    }

    EnumTemplate {
        ty: crate::rust_type::safe_enum_name(&enum_name.to_upper_camel_case()),
        iface,
        enum_name,
        values: values
            .iter()
            .map(|v| EnumValueView {
                camel: v.to_upper_camel_case(),
                name: v,
            })
            .collect(),
    }
    .render()
    .map_err(|e| anyhow::anyhow!("{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iface_with_paths() -> Interface {
        Interface {
            paths: vec![
                crate::yaml::DbusPath {
                    namespace: Some("/com/example/things".into()),
                    segments: vec![crate::yaml::PathSegment {
                        name: "Item".into(),
                        value: "item".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                crate::yaml::DbusPath {
                    instance: Some("/com/example/singleton".into()),
                    ..Default::default()
                },
                crate::yaml::DbusPath {
                    name: "Plain".into(),
                    value: "/com/example/plain".into(),
                    ..Default::default()
                },
            ],
            service_names: crate::yaml::ServiceNames::List(vec![
                crate::yaml::ServiceName {
                    name: "First".into(),
                    value: "com.example.First".into(),
                    ..Default::default()
                },
                crate::yaml::ServiceName {
                    name: "Second".into(),
                    value: "com.example.Second".into(),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        }
    }

    #[test]
    fn renders_path_and_service_consts() {
        let code = render_common("x.Y.Z", &iface_with_paths()).unwrap();
        assert!(code.contains("pub const PATH_NAMESPACE_PATH: &str = \"/com/example/things\";"));
        assert!(code.contains("pub const PATH_NAMESPACE_PATH_ITEM: &str = \"item\";"));
        assert!(code.contains("pub const PATH_INSTANCE_PATH: &str = \"/com/example/singleton\";"));
        assert!(code.contains("pub const PATH_PLAIN: &str = \"/com/example/plain\";"));
        assert!(code.contains("pub const SERVICE_FIRST: &str = \"com.example.First\";"));
        assert!(code.contains("pub const SERVICE_SECOND: &str = \"com.example.Second\";"));
    }

    #[test]
    fn singleton_service_gets_plain_name() {
        let iface = Interface {
            service_names: crate::yaml::ServiceNames::Singleton {
                default: "com.example.Single".into(),
                description: String::new(),
            },
            ..Default::default()
        };
        let code = render_common("x.Y.Z", &iface).unwrap();
        assert!(code.contains("pub const SERVICE_NAME: &str = \"com.example.Single\";"));
    }

    #[test]
    fn default_service_list_form_gets_plain_name() {
        // `service_names: [{default: ...}]`, the ObjectMapper shape.
        let iface = Interface {
            service_names: crate::yaml::ServiceNames::List(vec![crate::yaml::ServiceName {
                default: Some("com.example.Single".into()),
                ..Default::default()
            }]),
            ..Default::default()
        };
        let code = render_common("x.Y.Z", &iface).unwrap();
        assert!(code.contains("pub const SERVICE_NAME: &str = \"com.example.Single\";"));
    }

    #[test]
    fn rejects_bad_paths_and_services() {
        for yaml in [
            "paths: [{value: ''}]",
            "paths: [{value: 'relative/no/leading/slash'}]",
            "paths: [{value: '/a//b'}]",
            "paths: [{value: '/has space'}]",
            "service_names: [{name: X, value: ''}]",
            "service_names: [{name: X, value: 'bad..dots'}]",
            "service_names: [{name: X, value: '9bad.start'}]",
            "service_names: [{name: X, value: 'has space'}]",
        ] {
            let iface: Interface = noyalib::from_str(yaml).unwrap();
            assert!(render_common("x.Y.Z", &iface).is_err(), "{yaml}");
        }
    }

    #[test]
    fn object_path_default_not_used_as_field_value() {
        use noyalib::Value as Y;
        let mut iface = Interface::default();
        iface.properties.push(crate::yaml::PropField {
            name: "Root".into(),
            type_name: "object_path".into(),
            default: Some(Y::String("/x/y".into())),
            ..Default::default()
        });
        let code = render_common("x.Y.Z", &iface).unwrap();
        // The &str const is still emitted for documentation...
        assert!(code.contains("pub const DEFAULT_ROOT: &str"));
        // ...but the unpack fallback parses it into the owned type,
        // erroring only if the default itself is invalid.
        assert!(code.contains("OwnedObjectPath::try_from(DEFAULT_ROOT)"));
        assert!(!code.contains("None => DEFAULT_ROOT,"));
    }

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
        let code = render_common("xyz.openbmc_project.Sensor.Value", &iface).unwrap();
        assert!(code.contains("pub enum Unit"));
        assert!(code.contains("xyz.openbmc_project.Sensor.Value.Unit.Watts"));
        assert!(code.contains("INTERFACE_NAME"));
    }

    #[test]
    fn renders_enum_pair_variant() {
        let mut iface = Interface::default();
        iface.enumerations.push(crate::yaml::Enumeration {
            name: "Rounding".into(),
            description: String::new(),
            values: vec![crate::yaml::EnumValue {
                name: "Up".into(),
                description: String::new(),
            }],
        });
        iface.properties.push(crate::yaml::PropField {
            name: "Mode".into(),
            type_name: "variant[enum[self.Rounding], enum[self.Notation]]".into(),
            ..Default::default()
        });
        let code = render_common("x.Y.Z", &iface).unwrap();
        assert!(code.contains("pub enum ModeVariant"));
        assert!(code.contains("Rounding(Rounding)"));
        // Unknown local enums resolve at use sites, not here; the member
        // type falls back to a crate-relative path.
        assert!(code.contains("Notation("));
    }

    #[test]
    fn duplicate_variant_members_disambiguated() {
        let mut iface = Interface::default();
        iface.properties.push(crate::yaml::PropField {
            name: "Dup".into(),
            type_name: "variant[int32, int32]".into(),
            ..Default::default()
        });
        let code = render_common("x.Y.Z", &iface).unwrap();
        assert!(code.contains("Int32(i32)"));
        assert!(code.contains("Int322(i32)"));
    }

    #[test]
    fn wide_method_gets_argument_struct() {
        let mut iface = Interface::default();
        iface.methods.push(crate::yaml::Method {
            name: "Wide".into(),
            parameters: (0..17)
                .map(|i| crate::yaml::PropField {
                    name: format!("P{i}"),
                    type_name: "uint32".into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        });
        let code = render_common("x.Y.Z", &iface).unwrap();
        assert!(code.contains("pub struct WideArgs"));
        assert!(code.contains("pub p0: u32"));
        assert!(code.contains("pub p16: u32"));
    }

    #[test]
    fn empty_interface_still_has_name() {
        let code = render_common("x.Y.Z", &Interface::default()).unwrap();
        assert!(code.contains("x.Y.Z"));
    }

    #[test]
    fn scalar_defaults() {
        use noyalib::Value as Y;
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
        let code = render_common("x.Y.Z", &iface).unwrap();
        assert!(code.contains("pub const DEFAULT_ENABLED: bool = true;"));
        assert!(code.contains("pub const DEFAULT_COUNT: u32 = 42;"));
        assert!(code.contains("pub const DEFAULT_MAX: u64 = u64::MAX;"));
        assert!(code.contains("pub const DEFAULT_LIMIT: f64 = f64::INFINITY;"));
        assert!(code.contains("pub const DEFAULT_NAME: &str = \"hi\";"));
    }

    #[test]
    fn out_of_range_defaults_skipped() {
        use noyalib::Value as Y;
        let mut iface = Interface::default();
        iface.properties.push(crate::yaml::PropField {
            name: "Negative".into(),
            type_name: "uint32".into(),
            default: Some(Y::Number((-1).into())),
            ..Default::default()
        });
        iface.properties.push(crate::yaml::PropField {
            name: "Fraction".into(),
            type_name: "uint32".into(),
            default: Some(Y::Number(noyalib::Number::from(1.5))),
            ..Default::default()
        });
        let code = render_common("x.Y.Z", &iface).unwrap();
        assert!(!code.contains("DEFAULT_NEGATIVE"));
        assert!(!code.contains("DEFAULT_FRACTION"));
    }

    #[test]
    fn enum_default_uses_bare_name() {
        use noyalib::Value as Y;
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
        let code = render_common("x.Y.Z", &iface).unwrap();
        assert!(code.contains("pub const DEFAULT_MODE: Mode = Mode::Off;"));
    }
}
