use crate::naming::Names;
use crate::rust_type::{
    rust_param_type, rust_type, variant_name_for_param, variant_name_for_property,
    variant_name_for_return, variant_name_for_signal_prop,
};
use crate::yaml::Interface;
use heck::ToUpperCamelCase;

/// Render the async `#[proxy]` client for one interface.
pub fn render_proxy(dotted: &str, iface: &Interface) -> String {
    let names = Names::parse(dotted);
    let trait_name = format!("{}Proxy", names.classname.to_upper_camel_case());
    let mut out = String::new();
    out.push_str(&format!("// Async proxy for `{dotted}`.\n"));
    out.push_str(&format!(
        "#[::zbus::proxy(interface = \"{dotted}\", assume_defaults = true)]\n"
    ));
    out.push_str(&format!("pub trait {trait_name} {{\n"));
    for m in &iface.methods {
        out.push_str(&render_method(dotted, m));
    }
    for p in &iface.properties {
        out.push_str(&render_property_get(dotted, p));
        if !p.flags.iter().any(|f| f == "readonly" || f == "const") {
            out.push_str(&render_property_set(dotted, p));
        }
    }
    for s in &iface.signals {
        out.push_str(&render_signal(dotted, s));
    }
    out.push_str("}\n");
    out
}

fn render_method(dotted: &str, m: &crate::yaml::Method) -> String {
    let fname = crate::naming::Names::parse("x.Y").rust_method(&m.name);
    let mut params = Vec::new();
    for p in &m.parameters {
        let hint = variant_name_for_param(&m.name, &p.name);
        let t = rust_param_type(&p.type_name, dotted, Some(&hint))
            .unwrap_or("::zbus::zvariant::OwnedValue".into());
        let n = crate::naming::fix_keyword(&heck::AsSnakeCase(p.name.as_str()).to_string());
        params.push(format!("{n}: {t}"));
    }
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
    let no_reply = m.flags.iter().any(|f| f == "no_reply");
    let mut out = String::new();
    if no_reply {
        out.push_str("    #[zbus(no_reply)]\n");
    }
    out.push_str(&format!(
        "    fn {fname}(&self{}) -> ::zbus::Result<{ret}>;\n",
        if params.is_empty() {
            String::new()
        } else {
            format!(", {}", params.join(", "))
        }
    ));
    out
}

fn render_property_get(dotted: &str, p: &crate::yaml::PropField) -> String {
    let fname = crate::naming::Names::parse("x.Y").rust_method(&p.name);
    let hint = variant_name_for_property(&p.name);
    let t = rust_type(&p.type_name, dotted, Some(&hint), false)
        .unwrap_or("::zbus::zvariant::OwnedValue".into());
    let emits = emits_attr(p);
    format!("    #[zbus(property{emits})]\n    fn {fname}(&self) -> ::zbus::Result<{t}>;\n")
}

fn render_property_set(dotted: &str, p: &crate::yaml::PropField) -> String {
    let fname = crate::naming::Names::parse("x.Y").rust_method(&p.name);
    let hint = variant_name_for_property(&p.name);
    let t = rust_type(&p.type_name, dotted, Some(&hint), false)
        .unwrap_or("::zbus::zvariant::OwnedValue".into());
    format!("    #[zbus(property)]\n    fn set_{fname}(&self, value: {t}) -> ::zbus::Result<()>;\n")
}

fn render_signal(dotted: &str, s: &crate::yaml::Signal) -> String {
    let fname = crate::naming::Names::parse("x.Y").rust_method(&s.name);
    let params: Vec<String> = s
        .properties
        .iter()
        .map(|p| {
            let n = crate::naming::fix_keyword(&heck::AsSnakeCase(p.name.as_str()).to_string());
            let hint = variant_name_for_signal_prop(&s.name, &p.name);
            let t = rust_param_type(&p.type_name, dotted, Some(&hint))
                .unwrap_or("::zbus::zvariant::OwnedValue".into());
            format!("{n}: {t}")
        })
        .collect();
    format!(
        "    #[zbus(signal)]\n    fn {fname}(&self{}) -> ::zbus::Result<()>;\n",
        if params.is_empty() {
            String::new()
        } else {
            format!(", {}", params.join(", "))
        }
    )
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
