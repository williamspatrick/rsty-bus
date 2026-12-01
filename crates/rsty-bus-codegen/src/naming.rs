use heck::{ToSnakeCase, ToUpperCamelCase};

const RUST_KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "union",
];

/// Dotted D-Bus name split into namespace path and class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Names {
    pub namespaces: Vec<String>,
    pub classname: String,
}

impl Names {
    pub fn parse(dotted: &str) -> Self {
        let mut parts: Vec<String> = dotted.split('.').map(str::to_string).collect();
        let classname = parts.pop().unwrap_or_else(|| "Unnamed".to_string());
        Self {
            namespaces: parts,
            classname,
        }
    }

    pub fn module_path(&self) -> String {
        self.namespaces
            .iter()
            .map(|n| n.to_snake_case())
            .collect::<Vec<_>>()
            .join("::")
    }

    pub fn rust_type(&self) -> String {
        self.classname.to_upper_camel_case()
    }

    pub fn rust_field(&self, name: &str) -> String {
        fix_keyword(&name.to_snake_case())
    }

    pub fn rust_method(&self, name: &str) -> String {
        fix_keyword(&name.to_snake_case())
    }
}

pub fn bus_name_to_module(dotted: &str) -> String {
    dotted
        .split('.')
        .map(|s| s.to_snake_case())
        .collect::<Vec<_>>()
        .join("::")
}

/// `CamelCase(Interface)` names reused across generated modules.
pub fn classname_upper(dotted: &str) -> String {
    Names::parse(dotted).classname.to_upper_camel_case()
}

/// Name of the generated argument struct for a wide (over-arity) method.
pub fn wide_args_name(method: &str) -> String {
    format!(
        "{}Args",
        Names::parse("x.Y")
            .rust_method(method)
            .to_upper_camel_case()
    )
}

pub fn fix_keyword(s: &str) -> String {
    if RUST_KEYWORDS.contains(&s) || s == "Self" || s == "_" || s.is_empty() {
        format!("{s}_")
    } else {
        s.to_string()
    }
}

/// Render a `&str` value as a Rust string literal with escaping.
pub fn rust_string_literal(s: &str) -> String {
    format!("{s:?}")
}

/// Validate a single D-Bus member name (`[A-Za-z_][A-Za-z0-9_]*`).
pub fn validate_dbus_member(name: &str) -> anyhow::Result<()> {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => anyhow::bail!("invalid D-Bus member name: {name}"),
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        anyhow::bail!("invalid D-Bus member name: {name}");
    }
    Ok(())
}

/// Validate a dotted D-Bus interface name.
pub fn validate_dbus_iface(dotted: &str) -> anyhow::Result<()> {
    if dotted.is_empty()
        || dotted.starts_with('.')
        || dotted.ends_with('.')
        || dotted.contains("..")
    {
        anyhow::bail!("invalid interface name: {dotted}");
    }
    for seg in dotted.split('.') {
        validate_dbus_member(seg)
            .map_err(|_| anyhow::anyhow!("invalid interface name: {dotted}"))?;
    }
    Ok(())
}

/// Validate that a string is a usable Rust identifier (and not a keyword).
pub fn validate_rust_ident(ident: &str) -> anyhow::Result<()> {
    if ident.is_empty() {
        anyhow::bail!("invalid empty Rust identifier");
    }
    let mut chars = ident.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => anyhow::bail!("invalid Rust identifier: {ident}"),
    }
    if !ident.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        anyhow::bail!("invalid Rust identifier: {ident}");
    }
    if RUST_KEYWORDS.contains(&ident) || ident == "Self" || ident == "_" {
        anyhow::bail!("Rust identifier is a keyword: {ident}");
    }
    Ok(())
}

/// Single module path segment: snake_case + keyword escape.
pub fn module_segment(s: &str) -> String {
    fix_keyword(&s.to_snake_case())
}

/// Fallible module segment that rejects names mapping to invalid identifiers.
pub fn checked_module_segment(s: &str) -> anyhow::Result<String> {
    validate_dbus_member(s)?;
    let seg = module_segment(s);
    validate_rust_ident(&seg)?;
    Ok(seg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_namespace_and_class() {
        let n = Names::parse("xyz.openbmc_project.Sensor.Value");
        assert_eq!(n.classname, "Value");
        assert_eq!(n.namespaces.len(), 3);
    }

    #[test]
    fn module_path_snakes() {
        let n = Names::parse("xyz.openbmc_project.Sensor.Value");
        assert_eq!(n.module_path(), "xyz::openbmc_project::sensor");
    }

    #[test]
    fn camel_names_lowered() {
        let n = Names::parse("x.Y");
        assert_eq!(n.rust_field("MaxValue"), "max_value");
        assert_eq!(n.rust_method("StartUpdate"), "start_update");
    }

    #[test]
    fn keywords_escaped() {
        assert_eq!(fix_keyword("type"), "type_");
        assert_eq!(fix_keyword("self"), "self_");
        assert_eq!(fix_keyword("value"), "value");
    }

    #[test]
    fn acronym_method() {
        let n = Names::parse("x.Y");
        assert_eq!(n.rust_method("MACAddress"), "mac_address");
    }

    #[test]
    fn dotted_module() {
        assert_eq!(
            bus_name_to_module("xyz.openbmc_project.Sensor"),
            "xyz::openbmc_project::sensor"
        );
    }

    #[test]
    fn keyword_module_segment() {
        assert_eq!(module_segment("Type"), "type_");
        assert_eq!(module_segment("Sensor"), "sensor");
    }
}
