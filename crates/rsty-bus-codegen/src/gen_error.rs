use crate::yaml::{ErrorEntry, EventFile};
use heck::ToUpperCamelCase;

/// Render `*.errors.yaml` as raisable `DBusError` types.
pub fn render_errors(dotted: &str, errors: &[ErrorEntry]) -> String {
    let prefix = dotted;
    let mut out = String::new();
    out.push_str(&format!("//! Errors for `{dotted}`.\n"));
    out.push_str(&format!(
        "#[derive(Debug, ::zbus::DBusError)]\n#[zbus(prefix = \"{prefix}\")]\n"
    ));
    out.push_str("pub enum Errors {\n");
    for e in errors {
        let v = e.name.to_upper_camel_case();
        out.push_str(&format!(
            "    #[zbus(name = \"{prefix}.{name}\")]\n    {v}(::std::string::String),\n",
            name = e.name
        ));
    }
    out.push_str("}\n");
    out
}

/// Render `*.events.yaml` errors/events as raisable `DBusError` types.
pub fn render_events(dotted: &str, events: &EventFile) -> String {
    let mut out = String::new();
    out.push_str(&format!("//! Events for `{dotted}`.\n"));
    out.push_str(&format!(
        "#[derive(Debug, ::zbus::DBusError)]\n#[zbus(prefix = \"{dotted}\")]\n"
    ));
    out.push_str("pub enum Events {\n");
    for e in events.errors.iter().chain(events.events.iter()) {
        let v = e.name.to_upper_camel_case();
        out.push_str(&format!(
            "    #[zbus(name = \"{dotted}.{name}\")]\n    {v}(::std::string::String),\n",
            name = e.name
        ));
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_error_enum() {
        let errors = vec![
            ErrorEntry {
                name: "InvalidArgument".into(),
                description: String::new(),
                errno: None,
            },
            ErrorEntry {
                name: "NotAllowed".into(),
                description: String::new(),
                errno: None,
            },
        ];
        let code = render_errors("xyz.openbmc_project.Common", &errors);
        assert!(code.contains("pub enum Errors"));
        assert!(code.contains("InvalidArgument"));
        assert!(code.contains("xyz.openbmc_project.Common"));
    }

    #[test]
    fn renders_events() {
        let f = EventFile {
            version: "1.0.0".into(),
            errors: vec![crate::yaml::EventEntry {
                name: "ObjectAlreadyExists".into(),
                ..Default::default()
            }],
            events: vec![],
        };
        let code = render_events("xyz.openbmc_project.Common", &f);
        assert!(code.contains("ObjectAlreadyExists"));
    }

    #[test]
    fn empty_errors_still_compiles_shape() {
        let code = render_errors("x.Y", &[]);
        assert!(code.contains("pub enum Errors"));
    }
}
