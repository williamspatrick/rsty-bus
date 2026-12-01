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
    walk_depth(root, dir, out, 0)
}

fn walk_depth(root: &Path, dir: &Path, out: &mut Discovered, depth: usize) -> Result<()> {
    if depth > 32 {
        anyhow::bail!("directory depth exceeds limit: {}", dir.display());
    }
    if out.interfaces.len() + out.errors.len() + out.events.len() > 10000 {
        anyhow::bail!("too many YAML files under {}", root.display());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        // Do not follow symlinked directories: prevents loop DoS.
        let ft = entry.file_type()?;
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            walk_depth(root, &path, out, depth + 1)?;
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if let Some(dotted) = to_dotted(root, &path)? {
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

fn to_dotted(root: &Path, file: &Path) -> Result<Option<String>> {
    let rel = file
        .strip_prefix(root)
        .map_err(|_| anyhow::anyhow!("path escapes root"))?;
    let s = rel
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("non-UTF8 path: {}", rel.display()))?;
    for suffix in [".interface.yaml", ".errors.yaml", ".events.yaml"] {
        if let Some(stripped) = s.strip_suffix(suffix) {
            return Ok(Some(stripped.replace(['/', '\\'], ".")));
        }
    }
    Ok(None)
}

fn snake_path(dotted: &str) -> Result<PathBuf> {
    let mut p = PathBuf::new();
    let mut parts: Vec<String> = dotted
        .split('.')
        .map(crate::naming::checked_module_segment)
        .collect::<Result<Vec<_>>>()?;
    let leaf = parts.pop().unwrap_or_default();
    for part in parts {
        p.push(part);
    }
    p.push(format!("{leaf}.rs"));
    Ok(p)
}

fn errors_file(dotted: &str) -> Result<PathBuf> {
    let mut parts: Vec<String> = dotted
        .split('.')
        .map(crate::naming::checked_module_segment)
        .collect::<Result<Vec<_>>>()?;
    let leaf = parts.pop().unwrap_or_default();
    let mut p = PathBuf::new();
    for part in parts {
        p.push(part);
    }
    p.push(format!("{leaf}_errors.rs"));
    Ok(p)
}

fn events_file(dotted: &str) -> Result<PathBuf> {
    let mut parts: Vec<String> = dotted
        .split('.')
        .map(crate::naming::checked_module_segment)
        .collect::<Result<Vec<_>>>()?;
    let leaf = parts.pop().unwrap_or_default();
    let mut p = PathBuf::new();
    for part in parts {
        p.push(part);
    }
    p.push(format!("{leaf}_events.rs"));
    Ok(p)
}

fn validate_crate_name(name: &str) -> Result<()> {
    if name.is_empty() {
        anyhow::bail!("invalid empty crate name");
    }
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() => {}
        _ => anyhow::bail!("invalid crate name: {name}"),
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        anyhow::bail!("invalid crate name: {name}");
    }
    Ok(())
}

/// Generate a Cargo crate equivalent to `phosphor-dbus-interfaces`.
pub fn generate_crate(rootdir: &Path, outdir: &Path, crate_name: &str) -> Result<()> {
    validate_crate_name(crate_name)?;
    let found = discover(rootdir)?;
    let srcdir = outdir.join("src");
    std::fs::create_dir_all(&srcdir)?;
    let rsty_bus_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../rsty-bus");
    // Canonicalize at codegen build time when possible so the generated
    // manifest does not resolve `../rsty-bus` relative to an attacker
    // controlled `outdir` parent.
    let rsty_bus_dep = match rsty_bus_path.canonicalize() {
        Ok(p) => format!(
            "{{ path = {} }}",
            crate::naming::rust_string_literal(&p.to_string_lossy())
        ),
        Err(_) => format!(
            "{{ path = {} }}",
            crate::naming::rust_string_literal(&rsty_bus_path.to_string_lossy())
        ),
    };
    atomic_write(
        &outdir.join("Cargo.toml"),
        &format!(
            "[package]\nname = {}\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nrsty-bus = {}\nserde = {{ version = \"1\", features = [\"derive\"] }}\nzbus = {{ version = \"6\", features = [\"tokio\"] }}\n",
            crate::naming::rust_string_literal(crate_name),
            rsty_bus_dep,
        ),
    )?;

    // Render everything first so output collisions fail before writing.
    let mut files: BTreeMap<PathBuf, (String, String)> = BTreeMap::new();
    let mut add_file = |rel: PathBuf, dotted: &str, content: String| -> Result<()> {
        if let Some((other, _)) = files.insert(rel.clone(), (dotted.to_string(), content)) {
            anyhow::bail!(
                "interface name collision: {dotted} and {other} map to {}",
                rel.display()
            );
        }
        Ok(())
    };

    for dotted in &found.interfaces {
        let rel = snake_path(dotted)?;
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
        add_file(rel, dotted, code)?;
    }

    for dotted in &found.errors {
        let rel = errors_file(dotted)?;
        let errors = crate::yaml::load_errors(rootdir, dotted).unwrap_or_default();
        add_file(
            rel,
            dotted,
            crate::gen_error::render_errors(dotted, &errors)?,
        )?;
    }

    for dotted in &found.events {
        let rel = events_file(dotted)?;
        let events = crate::yaml::load_events(rootdir, dotted).unwrap_or_default();
        add_file(
            rel,
            dotted,
            crate::gen_error::render_events(dotted, &events)?,
        )?;
    }

    write_tree(&srcdir, files)?;
    Ok(())
}

/// Strip the trailing `.rs` to get the module path a file would occupy.
fn stem_path(rel: &Path) -> PathBuf {
    let mut p = rel.to_path_buf();
    p.set_extension("");
    p
}

/// Write all files plus the `mod.rs`/`lib.rs` tree.
///
/// A file `a/bar.rs` whose directory `a/bar/` also holds generated files
/// would lose the `mod bar` binding either way; instead the file's content
/// is merged to the front of `a/bar/mod.rs`. Module paths are unchanged, so
/// cross-references keep working and nothing is silently dropped.
fn write_tree(srcdir: &Path, files: BTreeMap<PathBuf, (String, String)>) -> Result<()> {
    let rels: Vec<PathBuf> = files.keys().cloned().collect();
    // Interface content absorbed into a directory's own `mod.rs`.
    let mut merged: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut plain: BTreeMap<PathBuf, (String, String)> = BTreeMap::new();
    for (rel, (dotted, content)) in files {
        let stem = stem_path(&rel);
        let shadowed = rels
            .iter()
            .any(|other| other != &rel && other.starts_with(&stem));
        if shadowed {
            if merged.insert(stem.clone(), content).is_some() {
                anyhow::bail!("duplicate module for {dotted}");
            }
        } else {
            plain.insert(rel, (dotted, content));
        }
    }

    for (rel, (_, content)) in &plain {
        let full = srcdir.join(rel);
        atomic_write(&full, content)?;
    }

    // Every directory holding generated files (plus merged ones) gets a
    // `mod.rs`; the crate root gets `lib.rs`.
    let mut dirs: BTreeSet<PathBuf> = BTreeSet::new();
    for rel in plain.keys() {
        let mut dir = rel.parent().map(Path::to_path_buf);
        while let Some(d) = dir {
            if d.as_os_str().is_empty() {
                break;
            }
            dirs.insert(d.clone());
            dir = d.parent().map(Path::to_path_buf);
        }
    }
    dirs.extend(merged.keys().cloned());

    for dir in &dirs {
        let mut content = String::new();
        if let Some(interface) = merged.get(dir) {
            content.push_str(interface);
            if !content.ends_with('\n') {
                content.push('\n');
            }
        }
        // Child files and child directories, sorted for determinism.
        let mut children: BTreeSet<String> = BTreeSet::new();
        for rel in plain.keys() {
            if rel.parent() == Some(dir.as_path()) {
                if let Some(stem) = rel.file_stem() {
                    children.insert(stem.to_string_lossy().into_owned());
                }
            }
        }
        for sub in &dirs {
            if let Ok(rest) = sub.strip_prefix(dir) {
                // Only direct children; deeper ones are declared by their
                // own mod.rs.
                let mut comps = rest.components();
                if let (Some(first), None) = (comps.next(), comps.next()) {
                    children.insert(first.as_os_str().to_string_lossy().into_owned());
                }
            }
        }
        for c in &children {
            crate::naming::validate_rust_ident(c)?;
            let as_file = dir.join(format!("{c}.rs"));
            let as_dir = dir.join(c);
            let is_dir = dirs.contains(&as_dir);
            let is_file = plain.contains_key(&as_file);
            if is_dir {
                content.push_str(&format!("#[path = \"{c}/mod.rs\"]\npub mod {c};\n"));
            } else if is_file {
                content.push_str(&format!("#[path = \"{c}.rs\"]\npub mod {c};\n"));
            }
        }
        let mod_rs = srcdir.join(dir).join("mod.rs");
        atomic_write(&mod_rs, &content)?;
    }

    let mut lib = String::new();
    lib.push_str("//! Generated crate equivalent to phosphor-dbus-interfaces.\n");
    if let Some(root_interface) = merged.get(&PathBuf::new()) {
        lib.push_str(root_interface);
        if !lib.ends_with('\n') {
            lib.push('\n');
        }
    }
    // Top-level modules: every first path component, whether it is a plain
    // file or a directory. (`register`/`insert_child` previously built this
    // incrementally; the two-pass layout computes it from final paths.)
    let mut tops: BTreeSet<String> = BTreeSet::new();
    for rel in plain.keys() {
        if let Some(first) = rel.components().next() {
            tops.insert(first.as_os_str().to_string_lossy().into_owned());
        }
    }
    for d in dirs
        .iter()
        .filter(|d| d.parent().is_none_or(|p| p.as_os_str().is_empty()))
    {
        if let Some(name) = d.file_name() {
            tops.insert(name.to_string_lossy().into_owned());
        }
    }
    for t in &tops {
        crate::naming::validate_rust_ident(t)?;
        let as_file = PathBuf::from(format!("{t}.rs"));
        let as_dir = PathBuf::from(t);
        if dirs.contains(&as_dir) {
            lib.push_str(&format!("#[path = \"{t}/mod.rs\"]\npub mod {t};\n"));
        } else if plain.contains_key(&as_file) {
            lib.push_str(&format!("pub mod {t};\n"));
        }
    }
    atomic_write(&srcdir.join("lib.rs"), &lib)?;
    Ok(())
}

fn reject_symlink_output(path: &Path) -> Result<()> {
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            anyhow::bail!("refusing to write through symlink: {}", path.display());
        }
    }
    Ok(())
}

fn atomic_write(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
        reject_symlink_output(parent)?;
    }
    reject_symlink_output(path)?;
    // Write to a temp file in the same directory then rename for atomicity.
    let tmp = path.with_extension("tmp");
    reject_symlink_output(&tmp)?;
    std::fs::write(&tmp, content)?;
    reject_symlink_output(&tmp)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phosphor_test_root() -> Option<std::path::PathBuf> {
        if let Some(dir) = std::option_env!("PHOSPHOR_YAML_DIR") {
            let p = std::path::PathBuf::from(dir);
            if p.is_dir() {
                return Some(p);
            }
            eprintln!("skipping: phosphor YAML not found at {}", p.display());
            return None;
        }
        let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../phosphor-dbus-interfaces/yaml");
        if !p.is_dir() {
            eprintln!("skipping: phosphor YAML not found at {}", p.display());
            return None;
        }
        Some(p)
    }

    #[test]
    fn discovers_known_interfaces() {
        let Some(root) = phosphor_test_root() else {
            return;
        };
        let root = &root;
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
            snake_path("xyz.openbmc_project.Sensor.Value").unwrap(),
            PathBuf::from("xyz/openbmc_project/sensor/value.rs")
        );
        assert_eq!(
            errors_file("xyz.openbmc_project.Common").unwrap(),
            PathBuf::from("xyz/openbmc_project/common_errors.rs")
        );
        assert!(snake_path("bad name!").is_err());
    }

    #[test]
    fn generates_small_crate() {
        let Some(root) = phosphor_test_root() else {
            return;
        };
        let root = &root;
        let out = std::env::temp_dir().join(format!("rsty-bus-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        generate_crate(root, &out.join("gen"), "test-gen").unwrap();
        assert!(out.join("gen/src/lib.rs").exists());
        assert!(out
            .join("gen/src/xyz/openbmc_project/sensor/value.rs")
            .exists());
        // No interface may be silently dropped from the module tree.
        assert_fully_linked(&out.join("gen/src"));
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn threshold_uses_renamed_key_enums() {
        let Some(root) = phosphor_test_root() else {
            return;
        };
        let root = &root;
        let (_, iface) =
            crate::yaml::load_interface(root, "xyz.openbmc_project.Common.Threshold").unwrap();
        let proxy =
            crate::gen_proxy::render_proxy("xyz.openbmc_project.Common.Threshold", &iface).unwrap();
        assert!(proxy.contains("HashMap<TypeEnum,"));
        let common =
            crate::gen_common::render_common("xyz.openbmc_project.Common.Threshold", &iface)
                .unwrap();
        assert!(common.contains("pub enum TypeEnum"));
        assert!(common.contains("impl ::zbus::Basic for TypeEnum"));
    }

    #[test]
    fn virtual_media_fd_variant_stays_open() {
        let Some(root) = phosphor_test_root() else {
            return;
        };
        let root = &root;
        let (_, iface) =
            crate::yaml::load_interface(root, "xyz.openbmc_project.VirtualMedia.Legacy").unwrap();
        let common =
            crate::gen_common::render_common("xyz.openbmc_project.VirtualMedia.Legacy", &iface)
                .unwrap();
        assert!(common.contains("MountFileDescriptorVariant"));
        assert!(common.contains("OwnedVariant"));
    }

    #[test]
    fn update_method_uses_borrowed_fd() {
        let Some(root) = phosphor_test_root() else {
            return;
        };
        let root = &root;
        let (_, iface) =
            crate::yaml::load_interface(root, "xyz.openbmc_project.Software.Update").unwrap();
        let proxy =
            crate::gen_proxy::render_proxy("xyz.openbmc_project.Software.Update", &iface).unwrap();
        assert!(proxy.contains("Fd<'_>"));
    }

    /// Every generated `.rs` file must be reachable from `lib.rs` through
    /// `#[path]` declarations; otherwise an interface is silently dropped.
    fn assert_fully_linked(srcdir: &Path) {
        use std::collections::BTreeSet;
        let all: BTreeSet<PathBuf> = walk_rs_files(srcdir).into_iter().collect();
        let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
        let mut stack = vec![PathBuf::from("lib.rs")];
        while let Some(f) = stack.pop() {
            if !seen.insert(f.clone()) {
                continue;
            }
            let text = std::fs::read_to_string(srcdir.join(&f)).unwrap_or_default();
            for line in text.lines() {
                let line = line.trim();
                // `#[path = "..."]` is always immediately followed by its
                // `pub mod ...;` line; the path alone determines reachability.
                if let Some(rest) = line.strip_prefix("#[path = \"") {
                    if let Some(end) = rest.find("\"]") {
                        let parent = f.parent().unwrap_or(Path::new(""));
                        stack.push(parent.join(PathBuf::from(&rest[..end])));
                    }
                }
            }
        }
        assert_eq!(
            seen, all,
            "unreachable generated files: {all:?} vs {seen:?}"
        );
    }

    fn walk_rs_files(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            let entries = std::fs::read_dir(&d).unwrap();
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|e| e == "rs") {
                    out.push(p.strip_prefix(dir).unwrap().to_path_buf());
                }
            }
        }
        out
    }

    fn write_yaml(root: &Path, rel: &str) {
        let full = root.join(rel);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(&full, "description: test\n").unwrap();
    }

    #[test]
    fn shadowed_interface_merges_into_parent_mod() {
        let root = std::env::temp_dir().join(format!("rsty-bus-shadow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // `A.Bar` (file `a/bar.rs`) shadowed by `A.Bar.Baz` (dir `a/bar/`).
        write_yaml(&root, "A/Bar.interface.yaml");
        write_yaml(&root, "A/Bar/Baz.interface.yaml");
        // A control that must stay a plain file.
        write_yaml(&root, "A/Qux.interface.yaml");
        let out = root.join("out");
        generate_crate(&root, &out, "shadow-test").unwrap();
        let src = out.join("src");
        // The shadowed interface lives in the directory's own mod.rs...
        let merged = std::fs::read_to_string(src.join("a/bar/mod.rs")).unwrap();
        assert!(merged.contains("\"A.Bar\""), "{merged}");
        // ...alongside the child module, and no orphan file remains.
        assert!(merged.contains("pub mod baz"), "{merged}");
        assert!(!src.join("a/bar.rs").exists());
        assert!(src.join("a/qux.rs").exists());
        assert_fully_linked(&src);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn duplicate_output_path_fails() {
        let root = std::env::temp_dir().join(format!("rsty-bus-dupe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // `T.Foo` and `T.FOO` map to the same snake-cased module.
        write_yaml(&root, "T/Foo.interface.yaml");
        write_yaml(&root, "T/FOO.interface.yaml");
        let out = root.join("out");
        let err = generate_crate(&root, &out, "dupe-test").unwrap_err();
        let msg = format!("{err:?}");
        assert!(msg.contains("T.Foo") && msg.contains("T.FOO"), "{msg}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
