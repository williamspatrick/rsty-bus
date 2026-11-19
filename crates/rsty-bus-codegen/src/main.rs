use std::path::PathBuf;

use anyhow::{bail, Result};
use clap::{Parser, ValueEnum};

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
    #[arg(short, long, default_value = ".")]
    rootdir: PathBuf,
    kind: Kind,
    process: Process,
    item: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let code = run(args.rootdir, args.kind, args.process, &args.item)?;
    print!("{code}");
    Ok(())
}

fn run(rootdir: PathBuf, kind: Kind, process: Process, item: &str) -> Result<String> {
    match (kind, process) {
        (Kind::Interface, Process::Common) => {
            let (_, iface) = rsty_bus_codegen::yaml::load_interface(&rootdir, item)?;
            Ok(rsty_bus_codegen::gen_common::render_common(item, &iface))
        }
        (Kind::Interface, Process::Proxy) => {
            let (_, iface) = rsty_bus_codegen::yaml::load_interface(&rootdir, item)?;
            Ok(rsty_bus_codegen::gen_proxy::render_proxy(item, &iface))
        }
        (Kind::Interface, Process::Aserver) => {
            let (_, iface) = rsty_bus_codegen::yaml::load_interface(&rootdir, item)?;
            let struct_name = format!(
                "{}Server",
                heck::AsUpperCamelCase(item.rsplit('.').next().unwrap_or("Iface"))
            );
            Ok(rsty_bus_codegen::gen_server::render_server(
                item,
                &iface,
                &struct_name,
            ))
        }
        (Kind::Error, Process::Error) => {
            let errors = rsty_bus_codegen::yaml::load_errors(&rootdir, item)?;
            Ok(rsty_bus_codegen::gen_error::render_errors(item, &errors))
        }
        (Kind::Event, Process::Error) => {
            let events = rsty_bus_codegen::yaml::load_events(&rootdir, item)?;
            Ok(rsty_bus_codegen::gen_error::render_events(item, &events))
        }
        _ => bail!("unsupported combination"),
    }
}
