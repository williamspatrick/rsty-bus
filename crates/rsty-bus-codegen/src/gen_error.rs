use crate::yaml::{ErrorEntry, EventFile};
use askama::Template;
use heck::ToUpperCamelCase;

#[derive(Template)]
#[template(path = "error.txt")]
struct ErrorTemplate {
    dotted: String,
    prefix: String,
    kind: &'static str,
    type_name: &'static str,
    errors: Vec<ErrorVariant>,
}

struct ErrorVariant {
    name: String,
    variant: String,
}

fn error_template(
    dotted: &str,
    prefix: String,
    kind: &'static str,
    type_name: &'static str,
    names: impl IntoIterator<Item = String>,
) -> String {
    ErrorTemplate {
        dotted: dotted.to_string(),
        prefix,
        kind,
        type_name,
        errors: names
            .into_iter()
            .map(|name| ErrorVariant {
                variant: name.to_upper_camel_case(),
                name,
            })
            .collect(),
    }
    .render()
    .expect("error template renders")
}

/// Render `*.errors.yaml` as raisable `DBusError` types.
///
/// D-Bus names follow sdbusplus: `{iface}.Error.{Name}`.
pub fn render_errors(dotted: &str, errors: &[ErrorEntry]) -> String {
    error_template(
        dotted,
        format!("{dotted}.Error"),
        "Errors",
        "Errors",
        errors.iter().map(|e| e.name.clone()),
    )
}

/// Render `*.events.yaml` errors/events as raisable `DBusError` types.
///
/// D-Bus names follow sdbusplus: `{iface}.{Name}`.
pub fn render_events(dotted: &str, events: &EventFile) -> String {
    error_template(
        dotted,
        dotted.to_string(),
        "Events",
        "Events",
        events
            .errors
            .iter()
            .chain(events.events.iter())
            .map(|e| e.name.clone()),
    )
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
