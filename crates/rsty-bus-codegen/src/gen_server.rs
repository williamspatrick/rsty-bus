use crate::naming::Names;
use crate::rust_type::{
    rust_param_type, rust_type, variant_name_for_param, variant_name_for_property,
    variant_name_for_return, variant_name_for_signal_prop,
};
use crate::yaml::Interface;

/// Render the async `#[interface]` server impl for one interface.
pub fn render_server(dotted: &str, iface: &Interface, struct_name: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!("// Async server for `{dotted}`.\n"));
    out.push_str(&format!("#[::zbus::interface(name = \"{dotted}\")]\n"));
    out.push_str(&format!("impl {struct_name} {{\n"));
    for m in &iface.methods {
        out.push_str(&render_method(dotted, m));
    }
    for p in &iface.properties {
        out.push_str(&render_get(dotted, p));
        if !p.flags.iter().any(|f| f == "readonly" || f == "const") {
            out.push_str(&render_set(dotted, p));
        }
    }
    for s in &iface.signals {
        out.push_str(&render_signal(dotted, s));
    }
    out.push_str("}\n");
    let _ = Names::parse(dotted);
    out
}

fn render_method(dotted: &str, m: &crate::yaml::Method) -> String {
    let fname = Names::parse("x.Y").rust_method(&m.name);
    let mut params = Vec::new();
    for p in &m.parameters {
        let hint = variant_name_for_param(&m.name, &p.name);
        let t = rust_param_type(&p.type_name, dotted, Some(&hint))
            .unwrap_or("::zbus::zvariant::OwnedValue".into());
        let n = crate::naming::fix_keyword(&heck::AsSnakeCase(p.name.as_str()).to_string());
        params.push(format!("_{n}: {t}"));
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
    let out_args = if m.returns.len() > 1 {
        let names: Vec<_> = m
            .returns
            .iter()
            .map(|r| {
                if r.name.is_empty() {
                    "ret".to_string()
                } else {
                    heck::AsSnakeCase(r.name.as_str()).to_string()
                }
            })
            .collect();
        format!("#[zbus(out_args(\"{}\"))]\n    ", names.join("\", \""))
    } else {
        String::new()
    };
    format!(
        "    {out_args}async fn {fname}(&self{}) -> ::zbus::fdo::Result<{ret}> {{\n        Err(::zbus::fdo::Error::NotSupported(\"not implemented\".into()))\n    }}\n",
        if params.is_empty() {
            String::new()
        } else {
            format!(", {}", params.join(", "))
        }
    )
}

fn render_get(dotted: &str, p: &crate::yaml::PropField) -> String {
    let fname = Names::parse("x.Y").rust_method(&p.name);
    let hint = variant_name_for_property(&p.name);
    let t = rust_type(&p.type_name, dotted, Some(&hint), false)
        .unwrap_or("::zbus::zvariant::OwnedValue".into());
    let emits = emits_attr(p);
    format!(
        "    #[zbus(property{emits})]\n    async fn {fname}(&self) -> ::zbus::fdo::Result<{t}> {{\n        Err(::zbus::fdo::Error::UnknownProperty(\"{}\".into()))\n    }}\n",
        p.name
    )
}

fn render_set(dotted: &str, p: &crate::yaml::PropField) -> String {
    let fname = Names::parse("x.Y").rust_method(&p.name);
    let hint = variant_name_for_property(&p.name);
    let t = rust_type(&p.type_name, dotted, Some(&hint), false)
        .unwrap_or("::zbus::zvariant::OwnedValue".into());
    format!(
        "    #[zbus(property)]\n    async fn set_{fname}(&self, _value: {t}) -> ::zbus::fdo::Result<()> {{\n        Err(::zbus::fdo::Error::PropertyReadOnly(\"ReadOnly\".into()))\n    }}\n"
    )
}

fn render_signal(dotted: &str, s: &crate::yaml::Signal) -> String {
    let fname = Names::parse("x.Y").rust_method(&s.name);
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
        "    #[zbus(signal)]\n    async fn {fname}(emitter: &::zbus::object_server::SignalEmitter<'_>{}) -> ::zbus::Result<()>;\n",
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
