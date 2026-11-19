use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::Result;

#[derive(Debug, Default)]
pub struct Discovered {
    pub interfaces: Vec<String>,
    pub errors: Vec<String>,
    pub events: Vec<String>,
}

/// Walk `rootdir` for `*.interface.yaml` / `*.errors.yaml` / `*.events.yaml`.
pub fn discover(rootdir: &Path) -> Result<Discovered> {
    let mut out = Discovered::default();
    walk(rootdir, rootdir, &mut out)?;
    out.interfaces.sort();
    out.errors.sort();
    out.events.sort();
    Ok(out)
}

fn walk(root: &Path, dir: &Path, out: &mut Discovered) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            walk(root, &path, out)?;
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if let Some(dotted) = to_dotted(root, &path) {
                if name.ends_with(".interface.yaml") {
                    out.interfaces.push(dotted);
                } else if name.ends_with(".errors.yaml") {
                    out.errors.push(dotted);
                } else if name.ends_with(".events.yaml") {
                    out.events.push(dotted);
                }
            }
        }
    }
    Ok(())
}

fn to_dotted(root: &Path, file: &Path) -> Option<String> {
    let rel = file.strip_prefix(root).ok()?;
    let s = rel.to_str()?;
    for suffix in [".interface.yaml", ".errors.yaml", ".events.yaml"] {
        if let Some(stripped) = s.strip_suffix(suffix) {
            return Some(stripped.replace(['/', '\\'], "."));
        }
    }
    None
}

fn snake_path(dotted: &str) -> PathBuf {
    let mut p = PathBuf::new();
    let mut parts: Vec<String> = dotted
        .split('.')
        .map(crate::naming::module_segment)
        .collect();
    let leaf = parts.pop().unwrap_or_default();
    for part in parts {
        p.push(part);
    }
    p.push(format!("{leaf}.rs"));
    p
}

fn errors_file(dotted: &str) -> PathBuf {
    let mut parts: Vec<String> = dotted
        .split('.')
        .map(crate::naming::module_segment)
        .collect();
    let leaf = parts.pop().unwrap_or_default();
    let mut p = PathBuf::new();
    for part in parts {
        p.push(part);
    }
    p.push(format!("{leaf}_errors.rs"));
    p
}

fn events_file(dotted: &str) -> PathBuf {
    let mut parts: Vec<String> = dotted
        .split('.')
        .map(crate::naming::module_segment)
        .collect();
    let leaf = parts.pop().unwrap_or_default();
    let mut p = PathBuf::new();
    for part in parts {
        p.push(part);
    }
    p.push(format!("{leaf}_events.rs"));
    p
}

/// Generate a Cargo crate equivalent to `phosphor-dbus-interfaces`.
pub fn generate_crate(rootdir: &Path, outdir: &Path, crate_name: &str) -> Result<()> {
    let found = discover(rootdir)?;
    let srcdir = outdir.join("src");
    std::fs::create_dir_all(&srcdir)?;
    std::fs::write(
        outdir.join("Cargo.toml"),
        format!(
            "[package]\nname = \"{crate_name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nrsty-bus = {{ path = \"../rsty-bus\" }}\nserde = {{ version = \"1\", features = [\"derive\"] }}\nzbus = {{ version = \"5\", features = [\"tokio\"] }}\nzvariant = {{ version = \"5\" }}\n"
        ),
    )?;

    let mut modules: BTreeMap<PathBuf, BTreeSet<String>> = BTreeMap::new();
    let mut lib_mods: BTreeSet<String> = BTreeSet::new();

    for dotted in &found.interfaces {
        let rel = snake_path(dotted);
        let full = srcdir.join(&rel);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let (_, iface) = crate::yaml::load_interface(rootdir, dotted)?;
        for w in crate::flags::ignored(dotted, &iface) {
            eprintln!("rsty-bus: warning: {w}");
        }
        let struct_name = format!(
            "{}Server",
            heck::AsUpperCamelCase(dotted.rsplit('.').next().unwrap_or("Iface"))
        );
        let mut code = String::new();
        code.push_str(&crate::gen_common::render_common(dotted, &iface)?);
        code.push('\n');
        code.push_str(&crate::gen_proxy::render_proxy(dotted, &iface)?);
        code.push('\n');
        code.push_str(&format!("pub struct {struct_name};\n"));
        code.push_str(&crate::gen_server::render_server(
            dotted,
            &iface,
            &struct_name,
        )?);
        std::fs::write(&full, code)?;
        register(&mut modules, &mut lib_mods, &rel);
    }

    for dotted in &found.errors {
        let rel = errors_file(dotted);
        let full = srcdir.join(&rel);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let errors = crate::yaml::load_errors(rootdir, dotted).unwrap_or_default();
        std::fs::write(&full, crate::gen_error::render_errors(dotted, &errors))?;
        register(&mut modules, &mut lib_mods, &rel);
    }

    for dotted in &found.events {
        let rel = events_file(dotted);
        let full = srcdir.join(&rel);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let events = crate::yaml::load_events(rootdir, dotted).unwrap_or_default();
        std::fs::write(&full, crate::gen_error::render_events(dotted, &events))?;
        register(&mut modules, &mut lib_mods, &rel);
    }

    write_mod_tree(&srcdir, modules, lib_mods)?;
    Ok(())
}

fn register(
    modules: &mut BTreeMap<PathBuf, BTreeSet<String>>,
    lib_mods: &mut BTreeSet<String>,
    rel: &Path,
) {
    let mut comps: Vec<String> = rel
        .parent()
        .map(|p| {
            p.components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    let file_stem = rel
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    if comps.is_empty() {
        lib_mods.insert(file_stem);
        return;
    }
    let top = comps.remove(0);
    lib_mods.insert(top.clone());
    let mut dir = PathBuf::from(&top);
    insert_child(modules, &dir, &comps, &file_stem);
    let mut acc = PathBuf::from(&top);
    for c in &comps {
        acc.push(c);
        dir = acc.clone();
    }
    let _ = dir;
}

fn insert_child(
    modules: &mut BTreeMap<PathBuf, BTreeSet<String>>,
    dir: &Path,
    rest: &[String],
    leaf: &str,
) {
    if rest.is_empty() {
        modules
            .entry(dir.to_path_buf())
            .or_default()
            .insert(leaf.to_string());
        return;
    }
    modules
        .entry(dir.to_path_buf())
        .or_default()
        .insert(rest[0].clone());
    let mut next = dir.to_path_buf();
    next.push(&rest[0]);
    insert_child(modules, &next, &rest[1..], leaf);
}

fn write_mod_tree(
    srcdir: &Path,
    modules: BTreeMap<PathBuf, BTreeSet<String>>,
    lib_mods: BTreeSet<String>,
) -> Result<()> {
    let mut lib = String::new();
    lib.push_str("//! Generated crate equivalent to phosphor-dbus-interfaces.\n");
    for m in &lib_mods {
        if has_children(&modules, &PathBuf::from(m)) {
            lib.push_str(&format!("#[path = \"{m}/mod.rs\"]\npub mod {m};\n"));
        } else {
            lib.push_str(&format!("pub mod {m};\n"));
        }
    }
    std::fs::write(srcdir.join("lib.rs"), lib)?;

    for (dir, children) in &modules {
        let mod_rs = srcdir.join(dir).join("mod.rs");
        if let Some(parent) = mod_rs.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut content = String::new();
        for c in children {
            let child_path = dir.join(format!("{c}.rs"));
            let child_full = srcdir.join(&child_path);
            if child_full.exists() {
                content.push_str(&format!("#[path = \"{c}.rs\"]\npub mod {c};\n"));
            } else {
                content.push_str(&format!("#[path = \"{c}/mod.rs\"]\npub mod {c};\n"));
            }
        }
        std::fs::write(&mod_rs, content)?;
    }
    Ok(())
}

fn has_children(modules: &BTreeMap<PathBuf, BTreeSet<String>>, dir: &Path) -> bool {
    modules.contains_key(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_known_interfaces() {
        let root =
            Path::new("/home/apwillia/local/sync/openbmc-sources/phosphor-dbus-interfaces/yaml");
        let d = discover(root).unwrap();
        assert!(d
            .interfaces
            .iter()
            .any(|i| i == "xyz.openbmc_project.Sensor.Value"));
        assert!(d.errors.iter().any(|e| e == "xyz.openbmc_project.Common"));
        assert!(!d.interfaces.is_empty());
    }

    #[test]
    fn snake_paths() {
        assert_eq!(
            snake_path("xyz.openbmc_project.Sensor.Value"),
            PathBuf::from("xyz/openbmc_project/sensor/value.rs")
        );
        assert_eq!(
            errors_file("xyz.openbmc_project.Common"),
            PathBuf::from("xyz/openbmc_project/common_errors.rs")
        );
    }

    #[test]
    fn generates_small_crate() {
        let root =
            Path::new("/home/apwillia/local/sync/openbmc-sources/phosphor-dbus-interfaces/yaml");
        let out = std::env::temp_dir().join(format!("rsty-bus-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        generate_crate(root, &out.join("gen"), "test-gen").unwrap();
        assert!(out.join("gen/src/lib.rs").exists());
        assert!(out
            .join("gen/src/xyz/openbmc_project/sensor/value.rs")
            .exists());
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn threshold_uses_renamed_key_enums() {
        let root =
            Path::new("/home/apwillia/local/sync/openbmc-sources/phosphor-dbus-interfaces/yaml");
        let (_, iface) =
            crate::yaml::load_interface(root, "xyz.openbmc_project.Common.Threshold").unwrap();
        let proxy =
            crate::gen_proxy::render_proxy("xyz.openbmc_project.Common.Threshold", &iface).unwrap();
        assert!(proxy.contains("HashMap<TypeEnum,"));
        let common =
            crate::gen_common::render_common("xyz.openbmc_project.Common.Threshold", &iface)
                .unwrap();
        assert!(common.contains("pub enum TypeEnum"));
        assert!(common.contains("impl ::zbus::zvariant::Basic for TypeEnum"));
    }

    #[test]
    fn virtual_media_fd_variant_stays_open() {
        let root =
            Path::new("/home/apwillia/local/sync/openbmc-sources/phosphor-dbus-interfaces/yaml");
        let (_, iface) =
            crate::yaml::load_interface(root, "xyz.openbmc_project.VirtualMedia.Legacy").unwrap();
        let common =
            crate::gen_common::render_common("xyz.openbmc_project.VirtualMedia.Legacy", &iface)
                .unwrap();
        assert!(common.contains("MountFileDescriptorVariant"));
        assert!(common.contains("OwnedValue"));
    }

    #[test]
    fn update_method_uses_borrowed_fd() {
        let root =
            Path::new("/home/apwillia/local/sync/openbmc-sources/phosphor-dbus-interfaces/yaml");
        let (_, iface) =
            crate::yaml::load_interface(root, "xyz.openbmc_project.Software.Update").unwrap();
        let proxy =
            crate::gen_proxy::render_proxy("xyz.openbmc_project.Software.Update", &iface).unwrap();
        assert!(proxy.contains("Fd<'_>"));
    }
}
