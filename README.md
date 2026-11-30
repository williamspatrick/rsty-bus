# rsty-bus

Tokio-based async Rust generator for OpenBMC D-Bus interfaces, using `zbus` 5.
A Rust replacement for the async (`client` + `aserver`) outputs of `sdbus++`
from `sdbusplus`, driven by the same `phosphor-dbus-interfaces` YAML files.

## Scope

- Input: `*.interface.yaml`, `*.errors.yaml`, `*.events.yaml`.
- Output: a Cargo crate with one module per YAML: shared types + enums,
  `#[zbus::proxy]` async client, `#[zbus::interface]` async server,
  `#[derive(zbus::DBusError)]` error/event types.
- Sync C++ server bindings, Redfish registry JSON, and Markdown docs are
  explicitly out of scope (registry/docs stay with `sdbusplus`).

## Usage

```sh
# One item to stdout
cargo run -p rsty-bus-codegen -- single --rootdir ../phosphor-dbus-interfaces/yaml \
    interface proxy xyz.openbmc_project.Sensor.Value

# Whole crate
cargo run -p rsty-bus-codegen -- crate --rootdir ../phosphor-dbus-interfaces/yaml \
    --outdir ./generated --name phosphor-dbus-interfaces-rust
```

## Type mapping

| YAML | Rust |
|---|---|
| `byte`, `boolean`, `int16`..`uint64` | `u8`, `bool`, `i16`..`u64` |
| `size`, `ssize` | `u64`, `i64` (`zvariant` lacks `usize` conversions) |
| `double` | `f64` |
| `string` | `String` |
| `object_path`, `signature` | `OwnedObjectPath`, `zbus::zvariant::Signature` |
| `unixfd` | `Fd<'_>` (params), `OwnedFd` (props/returns), open in variants |
| `array[T]`, `set[T]` | `Vec<T>` |
| `dict[K,V]` | `HashMap<K, V>` |
| `struct[..]` | tuple |
| `enum[..]` | generated enum, D-Bus string `"iface.Enum.Value"`, `Basic` (`'s'`) |
| top-level `variant[..]` | generated closed enum; nested stays `OwnedValue` |

Each interface also emits `PATH_*` / `SERVICE_*` string consts from its
`paths`/`service_names` YAML (`PATH_NAMESPACE_PATH`,
`PATH_NAMESPACE_PATH_ITEM`, `SERVICE_NAME`, …), validated the way sdbusplus
validates them. `PropertiesProxy`-style batch reads are generated as
`<Iface>Properties` + `<Iface>ProxyExt::properties()` (one `GetAll` round
trip), with `rsty_bus::unpack_interface` for `GetManagedObjects` fan-out.

Deviations from the C++ generator, forced by `zbus` trait bounds:
`set` is `Vec` (no uniqueness enforcement), `dict` is `HashMap`,
`size`/`ssize` are fixed-width. Enums named `Type`/`Result`/`Error`/
`Option`/`Value` are emitted as `*Enum`. See `TODO.md` for details.

## Tests

```sh
cargo test  # unit tests
cargo test -p rsty-bus-codegen --test e2e  # Calculator client/server on
    # separate threads over a bus-less p2p Unix socket pair, plus a golden
    # test pinning generator output for the fixture interface
```

## Batched properties

Each interface also generates a `<Iface>Properties` struct plus
`TryFrom<HashMap<String, OwnedValue>>` (missing keys fall back to YAML
defaults, wrong types error), and a `<Iface>ProxyExt::properties()` method
that fetches everything in one `GetAll` round trip instead of N per-property
calls. For `GetManagedObjects` fan-out, `rsty_bus::unpack_interface` maps one
interface's entry into the same struct:

```rust
let managed = object_manager_proxy.get_managed_objects().await?;
let props: ValueProperties =
    rsty_bus::unpack_interface(&managed, "/xyz/openbmc_project/sensors/temperature/outlet", "xyz.openbmc_project.Sensor.Value")?;
```
