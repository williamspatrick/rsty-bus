# rsty-bus TODO

Goal: `zbus`+`tokio` async-only Rust replacement for the `sdbus++`
async bindings (`client` + `aserver`) from `sdbusplus`
(`../sdbusplus/tools/sdbusplus/`, `../phosphor-dbus-interfaces/yaml/`).
Sync `server.{hpp,cpp}` codegen is explicitly out of scope.

Input: `*.interface.yaml` / `*.errors.yaml` / (`*.events.yaml`).
Output: Rust crates/modules using `zbus` with `tokio`:
`#[proxy]` async client + `#[interface]` async server, shared
strongly-typed common types, errors) + Cargo/build integration replacing
`sdbus++-gen-meson` for the async outputs.

Reference docs: `../sdbusplus/docs/yaml/interface.md`,
`../sdbusplus/docs/yaml/error.md`,
`../sdbusplus/tools/sdbusplus/templates/*`.

## 0. Decisions (locked, validated by `cargo check` on full output)

- [x] `zbus` 5.x + `tokio` only (`zbus` with `feature = ["tokio"]`).
- [x] Async-only scope: `client` (`interface.client.hpp.mako` -> `#[proxy]`)
      + `aserver` (`interface.aserver.hpp.mako` + `method/property/signal.aserver.*`
      -> `#[zbus::interface]`). Sync `server.{hpp,cpp}` out of scope.
- [x] Strong type-safety: closed enums for top-level `variant[...]` (one Rust
      enum per site); nested variants stay open (`OwnedValue`) since D-Bus
      containers cannot nest named types.
- [x] Wire containers are `Vec` (`array`, `set`) and `HashMap` (`dict`):
      these are the only array/map types with the full
      `TryFrom<OwnedValue>`/`From<Value>`/`Serialize` impls the `#[proxy]`
      macros require. Set-uniqueness is documented, not type-enforced.
      OrderedDouble remains as a runtime helper for app-level ordering.
- [x] Unknown YAML types fail generation loudly instead of degrading to
      `OwnedValue`; surrounding whitespace in type strings is tolerated.
- [x] Unknown method/property flags fail generation (sdbusplus raises).
- [x] `size`/`ssize` -> `u64`/`i64`: `zvariant` lacks `Value` conversions for
      `usize`/`isize`.
- [x] Errors AND events as `#[derive(zbus::DBusError)]` types
      (`*.errors.yaml` + `*.events.yaml`). Registry JSON stays with
      `sdbusplus`.
- [x] Deliverable is a generated crate equivalent to
      `phosphor-dbus-interfaces` (all interfaces as Rust modules).
- [x] Codegen: library crate parses YAML with `serde_yaml`, renders with
      Askama templates (`crates/rsty-bus-codegen/templates/`).
- [x] CLI: `rsty-bus single --rootdir DIR {interface,error,event} {common,proxy,aserver,error} ITEM`
      and `rsty-bus crate --rootdir DIR --outdir DIR --name NAME`.
- [x] `unprivileged` / `hidden` / `deprecated` / `explicit`: warn on stderr,
      generate normally; `no_reply` maps to `#[zbus(no_reply)]`.
- [x] Enum representation: Rust `enum` + `serde` as fully-qualified
      `"iface.Enum.Value"` string; `Basic` (`'s'`) so enums work as `HashMap`
      keys; `Type`/`Result`/`Error`/`Option`/`Value` renamed `*Enum` to avoid
      collisions inside macro expansions.
- [x] Naming: `snake_case` fns/fields/modules with `#[zbus(name)]` defaults
      (D-Bus names are the YAML names), Rust keyword fixup (`type_` etc.).
- [x] Output layout: one `.rs` per YAML (`sensor/value.rs`,
      `common_errors.rs`, `common_events.rs`), `mod.rs` tree mirroring the
      YAML tree; `PATH_*`/`SERVICE_*` consts from `paths`/`service_names`
      (validated like sdbusplus). Interfaces shadowing a namespace
      (`A.Bar` + `A.Bar.Baz`) merge the leaf into the directory's `mod.rs`
      instead of being silently dropped; duplicate file mappings are a hard
      error. `associations` ignored (as in sdbusplus codegen).
- [x] `unixfd`: params/signal args borrow as `Fd<'_>`; properties/returns use
      `OwnedFd`; `unixfd` inside `variant[...]` stays open (`OwnedValue`)
      since `OwnedFd` is neither `Clone` nor convertible.

## 1. Repo scaffolding

- [x] Rust workspace: `rsty-bus` (runtime helpers), `rsty-bus-codegen`
      (parser + generators + `rsty-bus` CLI).
- [x] `cargo fmt`, `clippy -D warnings`.
- [ ] CI skeleton.
- [ ] `README.md`: scope, non-goals, `zbus` version, example
      (`xyz.openbmc_project.Sensor.Value`, `Software.Update`).

## 2. YAML parser (port of `tools/sdbusplus/*.py`)

- [x] `interface.py`: `properties`, `methods`, `signals`, `enumerations`,
      `paths`, `service_names`, `associations` (parsed, associations unused).
- [x] `method.py` / `signal.py` / `property.py` / `enum.py` / `path.py` /
      `servicename.py`: struct definitions via `serde`.
- [x] Type parser port of `property.py::__type_tuple`: recursive
      `array[T]`, `dict[K,V]`, `set[T]`, `struct[...]`, `variant[...]`,
      `enum[...]` (incl. `self.` local refs).
- [x] `namedelement.py` port: namespace/class split, case conversions,
      Rust keyword fixup.
- [x] `error.py` + `event.py` port (errors AND events as `DBusError` types;
      registry output skipped).
- [ ] JSON Schema validation equivalent of `tools/sdbusplus/schemas/`.
- [x] Unit tests with fixtures from `../phosphor-dbus-interfaces/yaml/`.

## 3. Rust type mapping (strongly-typed, async-compatible)

Strong type-safety rule: every YAML type maps to one concrete Rust type;
no `HashMap<String, Value>`-style generic property bags in public API
except where D-Bus itself is untyped. Prefer generated enums/structs over
`zvariant::Value`.

- [x] Base map: `byte->u8`, `boolean->bool`, `int16->i16`, `uint16->u16`,
      `int32->i32`, `uint32->u32`, `int64->i64`, `uint64->u64`, `size->u64`,
      `ssize->i64`, `double->f64`, `string->String`,
      `object_path->OwnedObjectPath`, `signature->OwnedSignature`,
      `unixfd->OwnedFd` (returns/props), `unixfd->Fd<'_>` (params/signal args).
- [x] Containers: `array->Vec`, `set->Vec`, `dict->HashMap`, `struct->tuple`
      (wire: D-Bus array/dict/struct). Tuples are capped at 16 elements
      (serde/zvariant limit); wider methods use a generated `*Args` struct
      with a derived `Type` impl instead of tuple packing.
- [x] Top-level `variant[...]` -> closed generated enum with `Type`
      (`Variant` signature), `Serialize`/`Deserialize`, `From<Value>` /
      `From<OwnedValue>`, `TryFrom<OwnedValue>` and `TryFrom<Value>`
      (setters need the latter). Nested `variant` and `unixfd`-in-`variant`
      stay open (`OwnedValue` fallthrough). Duplicate member shapes
      disambiguated (`Int32`, `Int322`).
- [x] Special defaults as `pub const DEFAULT_*` (`bool`/ints/`u64::MAX`-style
      `maxint`, `f64::NAN`/`INFINITY`/`EPSILON`, `&str` strings, local-enum
      values). Complex defaults (containers, paths) have no const form.
- [x] Per-interface `<Iface>Properties` struct + `TryFrom<HashMap<String,
      OwnedValue>>` (missing keys fall back to YAML defaults, wrong types and
      missing keys error naming the property; unknown keys ignored) +
      `<Iface>ProxyExt::properties()` one-shot `GetAll`;
      `rsty_bus::unpack_interface` for `GetManagedObjects` fan-out.

## 4. Codegen templates (port of async `templates/*.mako` only)

Sync `interface.server.{hpp,cpp}.mako` + `property/method/signal.server.*`
are out of scope. Ports:

- [x] `common`: interface-name const, enums (+ string conversions, `Type`,
      `Basic`, serde, `TryFrom`) + closed variant enums + `PATH_*` /
      `SERVICE_*` consts (validated like sdbusplus).
- [x] Async server: `#[zbus::interface(...)]` impl with `async` methods,
      property get/set honoring `readonly`/`const`, typed signals via
      `SignalEmitter`. Default bodies return `NotSupported`/`UnknownProperty`.
      Explicit `#[zbus(name = "..")]` on every member.
- [x] Async client/proxy: `#[proxy(...)]` trait with property getters/setters,
      signals, and explicit `#[zbus(name = "..")]` on every member so acronyms
      (`MACAddress`, `FRU`, …) keep exact D-Bus names. `tokio`-only.
- [x] Errors + events: `#[derive(zbus::DBusError)]` enums. Typed method-error
      mapping (`method.errors` -> `Result<T, E>`) deferred.
- [ ] `markdown`: deferred.

## 5. CLI + generated crate (port of `sdbus++` + `sdbus++-gen-meson`)

Deliverable: a generated crate equivalent to `phosphor-dbus-interfaces`
(all YAML interfaces as Rust modules with `proxy` + `aserver` + `common`
+ error/event types), consumable via Cargo.

- [x] `rsty-bus` CLI with `single` and `crate` subcommands (see §0).
- [x] Bulk validation: `discover` parses every YAML under
      `../phosphor-dbus-interfaces/yaml/`; generated full crate passes
      `cargo check` with zero errors and zero warnings.
- [ ] Behavioral round-trip over a test bus (needs session bus in CI).
- [ ] Document Meson/BitBake story: generated crate + Cargo dependency as
      replacement for `phosphor-dbus-interfaces/meson.build`.
      Registry install stays with sdbusplus.

## 6. Parity + validation

- [x] Bulk-parse every YAML under `../phosphor-dbus-interfaces/yaml/`; zero
      parse failures (`gen_crate::tests::discovers_known_interfaces`,
      full-crate generation test).
- [x] Generate + `cargo check` all interfaces: zero errors, zero warnings.
- [x] Live loopback e2e (`tests/e2e.rs`, `com.example.Calculator` fixture):
      generated proxy drives methods, property get/set, and a signal against
      a live server on a separate thread over bus-less p2p; generated server
      defaults verified to return errors; acronym D-Bus names verified in
      introspection XML; one-shot `properties()` fetch asserted.
- [x] Live `properties()` round-trip (`tests/properties.rs`,
      `com.example.AllTypes` fixture): hand-written valued server, generated
      ext trait, all 19 properties asserted in one call.
- [x] Protocol matrix (`tests/types.rs`, `com.example.AllTypes` fixture):
      golden output pins; every YAML scalar/container type round-trips over
      real D-Bus encoding with signatures asserted; invalid enums rejected;
      `DEFAULT_*` consts match YAML; `DBusError` names verified
      (`{iface}.Error.{Name}` for errors, `{iface}.{Name}` for events).
- [x] Co-path serving (`tests/multi_iface.rs`): two generated interfaces on
      one path; introspection lists both; dispatch reaches the right one.
- [ ] C++ interop (Rust server <-> C++ client); `unpack_properties`-style
      property-map alias; interface-added/removed emission helpers; `JSON`
      (non-goal); `ObjectManager` helper (generic zbus path, untested).
- [ ] Behavioral tests against `sdbusplus` C++ bindings where feasible
      (Rust server <-> C++ client and vice versa).
- [ ] `associations`, `paths::segments`, multi-`service_names`: verify with
      `Sensor/Value`, `ObjectMapper`.

## 7. Docs / examples

- [ ] Worked example: implement + call `Sensor.Value` with generated server +
      proxy over a test bus.
- [ ] `README.md`: scope, non-goals, `zbus` version, codegen commands.
- [x] Explicit non-goals: sync `server.{hpp,cpp}` bindings, registry JSON,
      `markdown`, blocking APIs.

## Open questions

None — all Phase-0 decisions locked.
