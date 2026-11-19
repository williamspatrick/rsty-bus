use crate::naming::Names;
use crate::rust_type::{
    rust_param_type, rust_type, variant_name_for_param, variant_name_for_property,
    variant_name_for_return, variant_name_for_signal_prop,
};
use crate::yaml::Interface;
use askama::Template;

#[derive(Template)]
#[template(path = "server.txt")]
struct ServerTemplate {
    dotted: String,
    struct_name: String,
    methods: Vec<ServerMethod>,
    getters: Vec<ServerProp>,
    setters: Vec<ServerProp>,
    signals: Vec<ServerSignal>,
}

struct ServerMethod {
    name: String,
    dbus_name: String,
    params: Vec<ServerParam>,
    ret: String,
    has_out: bool,
    out_args_joined: String,
}

struct ServerParam {
    name: String,
    ty: String,
}

struct ServerProp {
    name: String,
    dbus_name: String,
    ty: String,
    emits: String,
}

struct ServerSignal {
    name: String,
    dbus_name: String,
    params: Vec<ServerParam>,
}

/// Render the async `#[interface]` server impl for one interface.
pub fn render_server(dotted: &str, iface: &Interface, struct_name: &str) -> String {
    let mut getters = Vec::new();
    let mut setters = Vec::new();
    for p in &iface.properties {
        getters.push(server_prop(dotted, p));
        if !p.flags.iter().any(|f| f == "readonly" || f == "const") {
            setters.push(server_prop(dotted, p));
        }
    }
    ServerTemplate {
        dotted: dotted.to_string(),
        struct_name: struct_name.to_string(),
        methods: iface
            .methods
            .iter()
            .map(|m| server_method(dotted, m))
            .collect(),
        getters,
        setters,
        signals: iface
            .signals
            .iter()
            .map(|s| server_signal(dotted, s))
            .collect(),
    }
    .render()
    .expect("server template renders")
}

fn server_method(dotted: &str, m: &crate::yaml::Method) -> ServerMethod {
    let params = m
        .parameters
        .iter()
        .map(|p| {
            let hint = variant_name_for_param(&m.name, &p.name);
            ServerParam {
                name: crate::naming::fix_keyword(&heck::AsSnakeCase(p.name.as_str()).to_string()),
                ty: rust_param_type(&p.type_name, dotted, Some(&hint))
                    .unwrap_or("::zbus::zvariant::OwnedValue".into()),
            }
        })
        .collect();
    let ret = match m.returns.len() {
        0 => "()".to_string(),
        1 => {
            let hint = variant_name_for_return(&m.name, 0);
            rust_type(&m.returns[0].type_name, dotted, Some(&hint), false)
                .unwrap_or("::zbus::zvariant::OwnedValue".into())
        }
        _ => {
            let parts: Vec<_> = m
                .returns
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let hint = variant_name_for_return(&m.name, i);
                    rust_type(&r.type_name, dotted, Some(&hint), false)
                        .unwrap_or("::zbus::zvariant::OwnedValue".into())
                })
                .collect();
            format!("({})", parts.join(", "))
        }
    };
    let (has_out, out_args_joined) = if m.returns.len() > 1 {
        let names: Vec<_> = m
            .returns
            .iter()
            .enumerate()
            .map(|(i, r)| {
                if r.name.is_empty() {
                    format!("out{i}")
                } else {
                    r.name.clone()
                }
            })
            .collect();
        (true, names.join("\", \""))
    } else {
        (false, String::new())
    };
    ServerMethod {
        name: Names::parse("x.Y").rust_method(&m.name),
        dbus_name: m.name.clone(),
        params,
        ret,
        has_out,
        out_args_joined,
    }
}

fn server_prop(dotted: &str, p: &crate::yaml::PropField) -> ServerProp {
    let hint = variant_name_for_property(&p.name);
    ServerProp {
        name: Names::parse("x.Y").rust_method(&p.name),
        ty: rust_type(&p.type_name, dotted, Some(&hint), false)
            .unwrap_or("::zbus::zvariant::OwnedValue".into()),
        emits: emits_attr(p),
        dbus_name: p.name.clone(),
    }
}

fn server_signal(dotted: &str, s: &crate::yaml::Signal) -> ServerSignal {
    ServerSignal {
        name: Names::parse("x.Y").rust_method(&s.name),
        dbus_name: s.name.clone(),
        params: s
            .properties
            .iter()
            .map(|p| {
                let hint = variant_name_for_signal_prop(&s.name, &p.name);
                ServerParam {
                    name: crate::naming::fix_keyword(
                        &heck::AsSnakeCase(p.name.as_str()).to_string(),
                    ),
                    ty: rust_param_type(&p.type_name, dotted, Some(&hint))
                        .unwrap_or("::zbus::zvariant::OwnedValue".into()),
                }
            })
            .collect(),
    }
}

fn emits_attr(p: &crate::yaml::PropField) -> String {
    if p.flags.iter().any(|f| f == "const") {
        return "(emits_changed_signal = \"const\")".into();
    }
    if p.flags.iter().any(|f| f == "emits_invalidation") {
        return "(emits_changed_signal = \"invalidates\")".into();
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_server_methods() {
        let mut iface = Interface::default();
        iface.methods.push(crate::yaml::Method {
            name: "Reset".into(),
            ..Default::default()
        });
        let code = render_server("x.Y.Z", &iface, "MyServer");
        assert!(code.contains("impl MyServer"));
        assert!(code.contains("async fn reset"));
        assert!(code.contains("x.Y.Z"));
    }

    #[test]
    fn readonly_no_setter() {
        let mut iface = Interface::default();
        iface.properties.push(crate::yaml::PropField {
            name: "Value".into(),
            type_name: "double".into(),
            flags: vec!["readonly".into()],
            ..Default::default()
        });
        let code = render_server("x.Y.Z", &iface, "S");
        assert!(code.contains("async fn value"));
        assert!(!code.contains("set_value"));
    }

    #[test]
    fn struct_name_upper() {
        let names = Names::parse("xyz.openbmc_project.Sensor.Value");
        assert_eq!(names.classname, "Value");
    }
}
