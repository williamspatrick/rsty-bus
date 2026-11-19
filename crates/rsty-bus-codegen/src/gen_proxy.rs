use crate::naming::Names;
use crate::rust_type::{
    rust_param_type, rust_type, variant_name_for_param, variant_name_for_property,
    variant_name_for_return, variant_name_for_signal_prop,
};
use crate::yaml::Interface;
use askama::Template;
use heck::ToUpperCamelCase;

#[derive(Template)]
#[template(path = "proxy.txt")]
struct ProxyTemplate {
    dotted: String,
    trait_name: String,
    methods: Vec<ProxyMethod>,
    props: Vec<ProxyProp>,
    signals: Vec<ProxySignal>,
}

struct ProxyMethod {
    name: String,
    dbus_name: String,
    params: Vec<ProxyParam>,
    ret: String,
    no_reply: bool,
}

struct ProxyParam {
    name: String,
    ty: String,
}

struct ProxyProp {
    name: String,
    dbus_name: String,
    ty: String,
    setter: bool,
    emits: String,
}

struct ProxySignal {
    name: String,
    dbus_name: String,
    params: Vec<ProxyParam>,
}

/// Render the async `#[proxy]` client for one interface.
pub fn render_proxy(dotted: &str, iface: &Interface) -> String {
    let names = Names::parse(dotted);
    ProxyTemplate {
        dotted: dotted.to_string(),
        trait_name: format!("{}Proxy", names.classname.to_upper_camel_case()),
        methods: iface
            .methods
            .iter()
            .map(|m| proxy_method(dotted, m))
            .collect(),
        props: iface
            .properties
            .iter()
            .map(|p| proxy_prop(dotted, p))
            .collect(),
        signals: iface
            .signals
            .iter()
            .map(|s| proxy_signal(dotted, s))
            .collect(),
    }
    .render()
    .expect("proxy template renders")
}

fn proxy_method(dotted: &str, m: &crate::yaml::Method) -> ProxyMethod {
    let params = m
        .parameters
        .iter()
        .map(|p| {
            let hint = variant_name_for_param(&m.name, &p.name);
            ProxyParam {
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
    ProxyMethod {
        name: crate::naming::Names::parse("x.Y").rust_method(&m.name),
        dbus_name: m.name.clone(),
        params,
        ret,
        no_reply: m.flags.iter().any(|f| f == "no_reply"),
    }
}

fn proxy_prop(dotted: &str, p: &crate::yaml::PropField) -> ProxyProp {
    let hint = variant_name_for_property(&p.name);
    ProxyProp {
        name: crate::naming::Names::parse("x.Y").rust_method(&p.name),
        dbus_name: p.name.clone(),
        ty: rust_type(&p.type_name, dotted, Some(&hint), false)
            .unwrap_or("::zbus::zvariant::OwnedValue".into()),
        setter: !p.flags.iter().any(|f| f == "readonly" || f == "const"),
        emits: emits_attr(p),
    }
}

fn proxy_signal(dotted: &str, s: &crate::yaml::Signal) -> ProxySignal {
    ProxySignal {
        name: crate::naming::Names::parse("x.Y").rust_method(&s.name),
        dbus_name: s.name.clone(),
        params: s
            .properties
            .iter()
            .map(|p| {
                let hint = variant_name_for_signal_prop(&s.name, &p.name);
                ProxyParam {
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
    fn renders_method_and_props() {
        let mut iface = Interface::default();
        iface.methods.push(crate::yaml::Method {
            name: "StartUpdate".into(),
            parameters: vec![],
            returns: vec![],
            ..Default::default()
        });
        iface.properties.push(crate::yaml::PropField {
            name: "Value".into(),
            type_name: "double".into(),
            ..Default::default()
        });
        let code = render_proxy("x.Y.Z", &iface);
        assert!(code.contains("start_update"));
        assert!(code.contains("fn value("));
        assert!(code.contains("fn set_value("));
    }

    #[test]
    fn readonly_has_no_setter() {
        let mut iface = Interface::default();
        iface.properties.push(crate::yaml::PropField {
            name: "Value".into(),
            type_name: "double".into(),
            flags: vec!["readonly".into()],
            ..Default::default()
        });
        let code = render_proxy("x.Y.Z", &iface);
        assert!(!code.contains("set_value"));
    }

    #[test]
    fn const_emits_attr() {
        let mut iface = Interface::default();
        iface.properties.push(crate::yaml::PropField {
            name: "Version".into(),
            type_name: "string".into(),
            flags: vec!["const".into()],
            ..Default::default()
        });
        let code = render_proxy("x.Y.Z", &iface);
        assert!(code.contains("emits_changed_signal = \"const\""));
    }
}
