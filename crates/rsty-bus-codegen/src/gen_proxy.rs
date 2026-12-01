use crate::naming::Names;
use crate::rust_type::{
    rust_param_type, rust_type, variant_name_for_param, variant_name_for_property,
    variant_name_for_return, variant_name_for_signal_prop,
};
use crate::yaml::Interface;
use anyhow::Result;
use askama::Template;
use heck::ToUpperCamelCase;

#[derive(Template)]
#[template(path = "proxy.rs", escape = "none")]
struct ProxyTemplate {
    dotted: String,
    trait_name: String,
    methods: Vec<ProxyMethod>,
    props: Vec<ProxyProp>,
    signals: Vec<ProxySignal>,
}

#[derive(Template)]
#[template(path = "proxy_wide.rs", escape = "none")]
struct ProxyWideTemplate {
    proxy_struct: String,
    max_arity: usize,
    methods: Vec<WideMethod>,
}

struct ProxyMethod {
    name: String,
    dbus_name: String,
    params: Vec<ProxyParam>,
    ret: String,
    no_reply: bool,
}

/// A method with more parameters than fit in a tuple. The `#[proxy]` macro
/// packs call arguments into a tuple, which tops out at
/// [`crate::rust_type::MAX_TUPLE_ARITY`] elements, so these are implemented
/// by hand with a `StructureBuilder` instead.
struct WideMethod {
    name: String,
    dbus_name: String,
    params: Vec<ProxyParam>,
    ret: String,
    struct_name: String,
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
pub fn render_proxy(dotted: &str, iface: &Interface) -> Result<String> {
    crate::flags::check(dotted, iface)?;
    let names = Names::parse(dotted);
    let trait_name = format!("{}Proxy", names.classname.to_upper_camel_case());
    crate::naming::validate_rust_ident(&trait_name)?;
    let mut seen_rust: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut check_unique = |rust: &str, dbus: &str| -> Result<()> {
        crate::naming::validate_rust_ident(rust)?;
        if !seen_rust.insert(rust.to_string()) {
            anyhow::bail!("{dotted}: Rust name collision on `{rust}` (from `{dbus}`)");
        }
        Ok(())
    };
    for m in &iface.methods {
        check_unique(
            &crate::naming::Names::parse("x.Y").rust_method(&m.name),
            &m.name,
        )?;
    }
    for p in &iface.properties {
        let rust = crate::naming::Names::parse("x.Y").rust_method(&p.name);
        check_unique(&rust, &p.name)?;
        check_unique(&format!("set_{rust}"), &p.name)?;
    }
    for s in &iface.signals {
        check_unique(
            &crate::naming::Names::parse("x.Y").rust_method(&s.name),
            &s.name,
        )?;
    }
    let mut normal = Vec::new();
    let mut wide = Vec::new();
    for m in &iface.methods {
        if m.parameters.len() > crate::rust_type::MAX_TUPLE_ARITY {
            wide.push(wide_method(dotted, m)?);
        } else {
            normal.push(proxy_method(dotted, m)?);
        }
    }
    let mut out = ProxyTemplate {
        dotted: dotted.to_string(),
        trait_name: trait_name.clone(),
        methods: normal,
        props: iface
            .properties
            .iter()
            .map(|p| proxy_prop(dotted, p))
            .collect::<Result<_>>()?,
        signals: iface
            .signals
            .iter()
            .map(|s| proxy_signal(dotted, s))
            .collect::<Result<_>>()?,
    }
    .render()
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    if !wide.is_empty() {
        out.push_str(
            &ProxyWideTemplate {
                proxy_struct: format!("{trait_name}Proxy"),
                max_arity: crate::rust_type::MAX_TUPLE_ARITY,
                methods: wide,
            }
            .render()
            .map_err(|e| anyhow::anyhow!("{e}"))?,
        );
    }
    if !iface.properties.is_empty() {
        out.push_str(&render_proxy_ext(dotted)?);
    }
    Ok(out)
}

fn wide_method(dotted: &str, m: &crate::yaml::Method) -> Result<WideMethod> {
    if m.returns.len() > 1 {
        anyhow::bail!(
            "{dotted}: method `{}` has {} parameters and {} return values; wide methods support at most one",
            m.name,
            m.parameters.len(),
            m.returns.len()
        );
    }
    if m.flags.iter().any(|f| f == "no_reply") {
        anyhow::bail!("{dotted}: wide method `{}` cannot use no_reply", m.name);
    }
    let params: Vec<ProxyParam> = m
        .parameters
        .iter()
        .map(|p| {
            let hint = variant_name_for_param(&m.name, &p.name);
            Ok(ProxyParam {
                name: crate::naming::fix_keyword(&heck::AsSnakeCase(p.name.as_str()).to_string()),
                ty: rust_param_type(&p.type_name, dotted, Some(&hint))?,
            })
        })
        .collect::<Result<_>>()?;
    // Wide methods are limited to zero or one return value; the single value
    // (or unit) deserializes without tuple arity limits.
    let ret = match m.returns.len() {
        0 => "()".to_string(),
        1 => {
            let hint = variant_name_for_return(&m.name, 0);
            rust_type(&m.returns[0].type_name, dotted, Some(&hint), false)?
        }
        _ => unreachable!("wide methods with multiple returns are rejected above"),
    };
    Ok(WideMethod {
        name: crate::naming::Names::parse("x.Y").rust_method(&m.name),
        dbus_name: m.name.clone(),
        params,
        ret,
        struct_name: crate::naming::wide_args_name(&m.name),
    })
}

/// One-shot `properties()` fetch for a proxy.
///
/// Implemented as an extension trait so the `#[proxy]` trait itself stays a
/// plain method list.
fn render_proxy_ext(dotted: &str) -> Result<String> {
    #[derive(askama::Template)]
    #[template(path = "proxy_ext.rs", escape = "none")]
    struct ProxyExtTemplate {
        trait_name: String,
        proxy_struct: String,
        props_struct: String,
    }

    let classname = crate::naming::classname_upper(dotted);
    ProxyExtTemplate {
        trait_name: format!("{classname}ProxyExt"),
        proxy_struct: format!("{classname}ProxyProxy"),
        props_struct: format!("{classname}Properties"),
    }
    .render()
    .map_err(|e| anyhow::anyhow!("{e}"))
}

fn proxy_method(dotted: &str, m: &crate::yaml::Method) -> Result<ProxyMethod> {
    let is_no_reply = m.flags.iter().any(|f| f == "no_reply");
    if is_no_reply && !m.returns.is_empty() {
        anyhow::bail!(
            "{dotted}: method `{}` uses no_reply but has return values",
            m.name
        );
    }
    let params: Vec<ProxyParam> = m
        .parameters
        .iter()
        .map(|p| {
            let hint = variant_name_for_param(&m.name, &p.name);
            Ok(ProxyParam {
                name: crate::naming::fix_keyword(&heck::AsSnakeCase(p.name.as_str()).to_string()),
                ty: rust_param_type(&p.type_name, dotted, Some(&hint))?,
            })
        })
        .collect::<Result<_>>()?;
    let ret = match m.returns.len() {
        0 => "()".to_string(),
        1 => {
            let hint = variant_name_for_return(&m.name, 0);
            rust_type(&m.returns[0].type_name, dotted, Some(&hint), false)?
        }
        _ => {
            let parts: Vec<_> = m
                .returns
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let hint = variant_name_for_return(&m.name, i);
                    rust_type(&r.type_name, dotted, Some(&hint), false)
                })
                .collect::<Result<_>>()?;
            format!("({})", parts.join(", "))
        }
    };
    Ok(ProxyMethod {
        name: crate::naming::Names::parse("x.Y").rust_method(&m.name),
        dbus_name: m.name.clone(),
        params,
        ret,
        no_reply: m.flags.iter().any(|f| f == "no_reply"),
    })
}

fn proxy_prop(dotted: &str, p: &crate::yaml::PropField) -> Result<ProxyProp> {
    let hint = variant_name_for_property(&p.name);
    Ok(ProxyProp {
        name: crate::naming::Names::parse("x.Y").rust_method(&p.name),
        dbus_name: p.name.clone(),
        ty: rust_type(&p.type_name, dotted, Some(&hint), false)?,
        setter: !p.flags.iter().any(|f| f == "readonly" || f == "const"),
        emits: crate::flags::emits_attr(&p.flags),
    })
}

fn proxy_signal(dotted: &str, s: &crate::yaml::Signal) -> Result<ProxySignal> {
    let params: Vec<ProxyParam> = s
        .properties
        .iter()
        .map(|p| {
            let hint = variant_name_for_signal_prop(&s.name, &p.name);
            Ok(ProxyParam {
                name: crate::naming::fix_keyword(&heck::AsSnakeCase(p.name.as_str()).to_string()),
                ty: rust_param_type(&p.type_name, dotted, Some(&hint))?,
            })
        })
        .collect::<Result<_>>()?;
    Ok(ProxySignal {
        name: crate::naming::Names::parse("x.Y").rust_method(&s.name),
        dbus_name: s.name.clone(),
        params,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_interface_renders() {
        let code = render_proxy("x.Y.Z", &Interface::default()).unwrap();
        assert!(code.contains("pub trait ZProxy"));
        let server =
            crate::gen_server::render_server("x.Y.Z", &Interface::default(), "ZServer").unwrap();
        assert!(server.contains("impl ZServer"));
        let common = crate::gen_common::render_common("x.Y.Z", &Interface::default()).unwrap();
        assert!(common.contains("INTERFACE_NAME"));
        assert!(!common.contains("Properties"));
    }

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
        let code = render_proxy("x.Y.Z", &iface).unwrap();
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
        let code = render_proxy("x.Y.Z", &iface).unwrap();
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
        let code = render_proxy("x.Y.Z", &iface).unwrap();
        assert!(code.contains("emits_changed_signal = \"const\""));
    }

    fn wide_method_fixture(params: usize, returns: usize) -> crate::yaml::Method {
        crate::yaml::Method {
            name: "Wide".into(),
            parameters: (0..params)
                .map(|i| crate::yaml::PropField {
                    name: format!("P{i}"),
                    type_name: "uint32".into(),
                    ..Default::default()
                })
                .collect(),
            returns: (0..returns)
                .map(|i| crate::yaml::ReturnField {
                    name: format!("R{i}"),
                    type_name: "uint32".into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn wide_method_uses_argument_struct() {
        let mut iface = Interface::default();
        iface.methods.push(wide_method_fixture(17, 1));
        let code = render_proxy("x.Y.Z", &iface).unwrap();
        // Emitted as an inherent method passing a named argument struct.
        assert!(code.contains("impl ZProxyProxy"));
        assert!(code.contains("let args = WideArgs"));
        assert!(code.contains("self.inner().call(\"Wide\", &args)"));
    }

    #[test]
    fn wide_method_with_multiple_returns_is_rejected() {
        let mut iface = Interface::default();
        iface.methods.push(wide_method_fixture(17, 2));
        let err = render_proxy("x.Y.Z", &iface).unwrap_err();
        assert!(format!("{err:?}").contains("Wide"));
    }

    #[test]
    fn wide_method_with_no_reply_is_rejected() {
        let mut m = wide_method_fixture(17, 0);
        m.flags = vec!["no_reply".into()];
        let mut iface = Interface::default();
        iface.methods.push(m);
        assert!(render_proxy("x.Y.Z", &iface).is_err());
    }
}
