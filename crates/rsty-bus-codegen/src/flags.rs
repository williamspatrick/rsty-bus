use crate::yaml::Interface;
use anyhow::{bail, Result};

pub const METHOD_FLAGS: &[&str] = &["deprecated", "hidden", "unprivileged", "no_reply"];
pub const PROPERTY_FLAGS: &[&str] = &[
    "const",
    "deprecated",
    "emits_change",
    "emits_invalidation",
    "explicit",
    "hidden",
    "readonly",
    "unprivileged",
];

/// Unknown flags are a hard error, matching sdbusplus raising `ValueError`.
pub fn check(dotted: &str, iface: &Interface) -> Result<()> {
    crate::naming::validate_dbus_iface(dotted)?;
    for m in &iface.methods {
        crate::naming::validate_dbus_member(&m.name)
            .map_err(|_| anyhow::anyhow!("{dotted}: invalid method name `{}`", m.name))?;
        for p in &m.parameters {
            crate::naming::validate_dbus_member(&p.name)
                .map_err(|_| anyhow::anyhow!("{dotted}: invalid parameter name `{}`", p.name))?;
        }
        for r in &m.returns {
            if !r.name.is_empty() {
                crate::naming::validate_dbus_member(&r.name)
                    .map_err(|_| anyhow::anyhow!("{dotted}: invalid return name `{}`", r.name))?;
            }
        }
        for f in &m.flags {
            if !METHOD_FLAGS.contains(&f.as_str()) {
                bail!("{dotted}: unknown method flag `{f}` on {}", m.name);
            }
        }
    }
    for p in &iface.properties {
        crate::naming::validate_dbus_member(&p.name)
            .map_err(|_| anyhow::anyhow!("{dotted}: invalid property name `{}`", p.name))?;
        for f in &p.flags {
            if !PROPERTY_FLAGS.contains(&f.as_str()) {
                bail!("{dotted}: unknown property flag `{f}` on {}", p.name);
            }
        }
    }
    for s in &iface.signals {
        crate::naming::validate_dbus_member(&s.name)
            .map_err(|_| anyhow::anyhow!("{dotted}: invalid signal name `{}`", s.name))?;
        for p in &s.properties {
            crate::naming::validate_dbus_member(&p.name)
                .map_err(|_| anyhow::anyhow!("{dotted}: invalid signal arg `{}`", p.name))?;
        }
    }
    Ok(())
}

/// Flags with no zbus equivalent; warn-and-ignore per policy.
pub fn ignored(dotted: &str, iface: &Interface) -> Vec<String> {
    let mut out = Vec::new();
    for m in &iface.methods {
        for f in &m.flags {
            if matches!(f.as_str(), "deprecated" | "hidden" | "unprivileged") {
                out.push(format!(
                    "{dotted}: method `{}` flag `{f}` has no zbus mapping, ignored",
                    m.name
                ));
            }
        }
    }
    for p in &iface.properties {
        for f in &p.flags {
            if matches!(f.as_str(), "deprecated" | "hidden" | "unprivileged") {
                out.push(format!(
                    "{dotted}: property `{}` flag `{f}` has no zbus mapping, ignored",
                    p.name
                ));
            }
        }
    }
    out
}

/// `emits_changed_signal` sub-attribute for a property, or empty.
pub fn emits_attr(flags: &[String]) -> String {
    if flags.iter().any(|f| f == "const") {
        return "(emits_changed_signal = \"const\")".into();
    }
    if flags.iter().any(|f| f == "emits_invalidation") {
        return "(emits_changed_signal = \"invalidates\")".into();
    }
    if flags.iter().any(|f| f == "explicit") {
        // sdbusplus `explicit` disables automatic change notification;
        // the zbus equivalent is `false`.
        return "(emits_changed_signal = \"false\")".into();
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iface_with(method_flags: &[&str], prop_flags: &[&str]) -> Interface {
        Interface {
            methods: vec![crate::yaml::Method {
                name: "M".into(),
                flags: method_flags.iter().map(|s| s.to_string()).collect(),
                ..Default::default()
            }],
            properties: vec![crate::yaml::PropField {
                name: "P".into(),
                type_name: "uint32".into(),
                flags: prop_flags.iter().map(|s| s.to_string()).collect(),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn rejects_unknown_flags() {
        assert!(check("x.Y", &iface_with(&["bogus"], &[])).is_err());
        assert!(check("x.Y", &iface_with(&[], &["bogus"])).is_err());
        assert!(check("x.Y", &iface_with(&["no_reply"], &["readonly"])).is_ok());
    }

    #[test]
    fn lists_ignored_flags() {
        let w = ignored(
            "x.Y",
            &iface_with(&["deprecated", "no_reply"], &["readonly"]),
        );
        assert_eq!(w.len(), 1);
        assert!(w[0].contains("deprecated"));
    }

    #[test]
    fn explicit_maps_to_false() {
        assert_eq!(
            emits_attr(&["explicit".to_string()]),
            "(emits_changed_signal = \"false\")"
        );
        assert_eq!(
            emits_attr(&["const".to_string()]),
            "(emits_changed_signal = \"const\")"
        );
        assert_eq!(
            emits_attr(&["emits_invalidation".to_string()]),
            "(emits_changed_signal = \"invalidates\")"
        );
        assert_eq!(emits_attr(&[],), String::new());
    }
}
