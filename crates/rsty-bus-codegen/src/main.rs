use std::path::PathBuf;

use anyhow::{bail, Result};
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Kind {
    Interface,
    Error,
    Event,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Process {
    Aserver,
    Proxy,
    Common,
    Error,
}

#[derive(Parser, Debug)]
struct Args {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    Single {
        #[arg(short, long, default_value = ".")]
        rootdir: PathBuf,
        kind: Kind,
        process: Process,
        item: String,
    },
    Crate {
        #[arg(short, long, default_value = ".")]
        rootdir: PathBuf,
        #[arg(short, long, default_value = "./generated")]
        outdir: PathBuf,
        #[arg(short, long, default_value = "phosphor-dbus-interfaces-rust")]
        name: String,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();
    match args.cmd {
        Cmd::Single {
            rootdir,
            kind,
            process,
            item,
        } => {
            let mut out = run_single(rootdir, kind, process, &item)?;
            if !out.ends_with('\n') {
                out.push('\n');
            }
            print!("{out}");
        }
        Cmd::Crate {
            rootdir,
            outdir,
            name,
        } => rsty_bus_codegen::gen_crate::generate_crate(&rootdir, &outdir, &name)?,
    }
    Ok(())
}

fn run_single(rootdir: PathBuf, kind: Kind, process: Process, item: &str) -> Result<String> {
    match (kind, process) {
        (Kind::Interface, _) => {
            let (_, iface) = rsty_bus_codegen::yaml::load_interface(&rootdir, item)?;
            for w in rsty_bus_codegen::flags::ignored(item, &iface) {
                eprintln!("rsty-bus: warning: {w}");
            }
            match process {
                Process::Common => Ok(rsty_bus_codegen::gen_common::render_common(item, &iface)?),
                Process::Proxy => Ok(rsty_bus_codegen::gen_proxy::render_proxy(item, &iface)?),
                Process::Aserver => {
                    let leaf = item.rsplit('.').next().unwrap_or("Iface");
                    if leaf.is_empty() {
                        bail!("invalid empty interface name");
                    }
                    let struct_name = format!("{}Server", heck::AsUpperCamelCase(leaf));
                    rsty_bus_codegen::naming::validate_rust_ident(&struct_name)?;
                    Ok(rsty_bus_codegen::gen_server::render_server(
                        item,
                        &iface,
                        &struct_name,
                    )?)
                }
                Process::Error => bail!("no error output for interfaces"),
            }
        }
        (Kind::Error, Process::Error) => {
            let errors = rsty_bus_codegen::yaml::load_errors(&rootdir, item)?;
            Ok(rsty_bus_codegen::gen_error::render_errors(item, &errors)?)
        }
        (Kind::Event, Process::Error) => {
            let events = rsty_bus_codegen::yaml::load_events(&rootdir, item)?;
            Ok(rsty_bus_codegen::gen_error::render_events(item, &events)?)
        }
        _ => bail!("unsupported combination"),
    }
}
