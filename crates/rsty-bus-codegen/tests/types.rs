//! Protocol tests: wire encoding for every YAML type mapping.
//!
//! The fixtures are checked-in generator output (see `golden_*`); the rest
//! exercises the generated types over real D-Bus encoding without a bus,
//! mirroring sdbusplus `test/message/*` and `test/gen/test_aserver_*`.

use std::collections::HashMap;

use zbus::zvariant::{self, Type, LE};

#[rustfmt::skip]
#[allow(dead_code)]
#[path = "fixtures/alltypes_gen.rs"]
mod alltypes;

#[rustfmt::skip]
#[allow(dead_code)]
#[path = "fixtures/alltypes_errors.rs"]
mod alltypes_errors;

#[rustfmt::skip]
#[allow(dead_code)]
#[path = "fixtures/alltypes_events.rs"]
mod alltypes_events;

use alltypes::{ChoiceVariant, Kind, ModeVariant, Other, PickVariant};

fn roundtrip<T>(v: T) -> T
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug + Type,
{
    let ctxt = zvariant::serialized::Context::new_dbus(LE, 0);
    let encoded = zvariant::to_bytes(ctxt, &v).unwrap();
    let (decoded, _): (T, usize) = encoded.deserialize().unwrap();
    assert_eq!(decoded, v);
    decoded
}

#[test]
fn generated_matches_fixture() {
    use std::path::Path;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let check = |kind: &str, process: &str, item: &str, file: &str| {
        let expected = std::fs::read_to_string(root.join(file)).unwrap();
        let actual = match (kind, process) {
            ("interface", "common") => {
                let (_, iface) = rsty_bus_codegen::yaml::load_interface(&root, item).unwrap();
                rsty_bus_codegen::gen_common::render_common(item, &iface).unwrap()
            }
            ("interface", "proxy") => {
                let (_, iface) = rsty_bus_codegen::yaml::load_interface(&root, item).unwrap();
                rsty_bus_codegen::gen_proxy::render_proxy(item, &iface).unwrap()
            }
            ("interface", "aserver") => {
                let (_, iface) = rsty_bus_codegen::yaml::load_interface(&root, item).unwrap();
                let struct_name = format!(
                    "{}Server",
                    heck::AsUpperCamelCase(item.rsplit('.').next().unwrap_or("Iface"))
                );
                let mut out = rsty_bus_codegen::gen_common::render_common(item, &iface).unwrap();
                out.push('\n');
                out.push_str(&rsty_bus_codegen::gen_proxy::render_proxy(item, &iface).unwrap());
                out.push('\n');
                out.push_str(&format!("pub struct {struct_name};\n"));
                out.push_str(
                    &rsty_bus_codegen::gen_server::render_server(item, &iface, &struct_name)
                        .unwrap(),
                );
                out
            }
            ("error", "error") => {
                let errors = rsty_bus_codegen::yaml::load_errors(&root, item).unwrap();
                rsty_bus_codegen::gen_error::render_errors(item, &errors)
            }
            ("event", "error") => {
                let events = rsty_bus_codegen::yaml::load_events(&root, item).unwrap();
                rsty_bus_codegen::gen_error::render_events(item, &events)
            }
            _ => unreachable!(),
        };
        assert_eq!(
            actual, expected,
            "{file} fixture diverged from generator output"
        );
    };
    check(
        "interface",
        "aserver",
        "com.example.AllTypes",
        "alltypes_gen.rs",
    );
    check(
        "error",
        "error",
        "com.example.AllTypes",
        "alltypes_errors.rs",
    );
    check(
        "event",
        "error",
        "com.example.AllTypes",
        "alltypes_events.rs",
    );
}

#[test]
fn scalar_signatures() {
    assert_eq!(u8::SIGNATURE, &zvariant::Signature::U8);
    assert_eq!(bool::SIGNATURE, &zvariant::Signature::Bool);
    assert_eq!(i16::SIGNATURE, &zvariant::Signature::I16);
    assert_eq!(u16::SIGNATURE, &zvariant::Signature::U16);
    assert_eq!(i32::SIGNATURE, &zvariant::Signature::I32);
    assert_eq!(u32::SIGNATURE, &zvariant::Signature::U32);
    assert_eq!(i64::SIGNATURE, &zvariant::Signature::I64);
    assert_eq!(u64::SIGNATURE, &zvariant::Signature::U64);
    assert_eq!(f64::SIGNATURE, &zvariant::Signature::F64);
    assert_eq!(String::SIGNATURE, &zvariant::Signature::Str);
    assert_eq!(
        zvariant::OwnedObjectPath::SIGNATURE,
        &zvariant::Signature::ObjectPath
    );
    assert_eq!(
        zvariant::Signature::SIGNATURE,
        &zvariant::Signature::Signature
    );
}

#[test]
fn scalar_roundtrips() {
    roundtrip(true);
    roundtrip(42u32);
    roundtrip(u64::MAX);
    roundtrip(-7i16);
    roundtrip(i32::MIN);
    roundtrip(0.5f64);
    roundtrip(f64::INFINITY);
    roundtrip("hi".to_string());
    roundtrip(zvariant::OwnedObjectPath::try_from("/com/example").unwrap());
    roundtrip(zvariant::Signature::try_from("a{sv}").unwrap());
    let nan = roundtrip_nan();
    assert!(nan.is_nan());
}

fn roundtrip_nan() -> f64 {
    let ctxt = zvariant::serialized::Context::new_dbus(LE, 0);
    let encoded = zvariant::to_bytes(ctxt, &f64::NAN).unwrap();
    let (decoded, _): (f64, usize) = encoded.deserialize().unwrap();
    decoded
}

#[test]
fn container_signatures_and_roundtrips() {
    assert_eq!(<Vec<u32>>::SIGNATURE.to_string(), "au");
    assert_eq!(<HashMap<String, u64>>::SIGNATURE.to_string(), "a{st}");
    assert_eq!(<(i32, String)>::SIGNATURE.to_string(), "(is)");

    roundtrip(vec![1u32, 2, 3]);
    roundtrip(HashMap::from([("a".to_string(), 1u64)]));
    roundtrip((7i32, "seven".to_string()));
}

#[test]
fn enum_wire_form() {
    use std::convert::TryFrom;
    assert_eq!(Kind::SIGNATURE, &zvariant::Signature::Str);
    assert_eq!(Kind::Fixed.as_str(), "com.example.AllTypes.Kind.Fixed");
    assert_eq!(
        Kind::from_str("com.example.AllTypes.Kind.Variable"),
        Some(Kind::Variable)
    );
    assert_eq!(Kind::from_str("bogus"), None);

    roundtrip(Kind::Fixed);

    // Invalid strings are rejected on the wire too.
    let ctxt = zvariant::serialized::Context::new_dbus(LE, 0);
    let encoded = zvariant::to_bytes(ctxt, &"bogus".to_string()).unwrap();
    assert!(encoded.deserialize::<Kind>().is_err());
    assert!(Kind::try_from(zvariant::Value::new("bogus")).is_err());
}

#[test]
fn variant_enums_roundtrip() {
    use std::convert::TryFrom;
    assert_eq!(ModeVariant::SIGNATURE, &zvariant::Signature::Variant);
    assert_eq!(ChoiceVariant::SIGNATURE, &zvariant::Signature::Variant);

    roundtrip(ModeVariant::Kind(Kind::Fixed));
    roundtrip(ModeVariant::Other(Other::Beta));
    roundtrip(PickVariant::Set0(vec![Kind::Fixed, Kind::Variable]));
    roundtrip(ChoiceVariant::Boolean(true));
    roundtrip(ChoiceVariant::String("x".to_string()));

    // Wrong member type is rejected.
    assert!(ModeVariant::try_from(zvariant::Value::new(42u8)).is_err());
}

#[test]
fn defaults_match_yaml() {
    #[allow(clippy::assertions_on_constants)]
    {
        assert!(alltypes::DEFAULT_FLAG);
    }
    assert_eq!(alltypes::DEFAULT_COUNTER, 42u32);
    assert_eq!(alltypes::DEFAULT_BIG, u64::MAX);
    assert_eq!(alltypes::DEFAULT_SMALL, -7i16);
    assert_eq!(alltypes::DEFAULT_FLOOR, i32::MIN);
    assert_eq!(alltypes::DEFAULT_RATIO, 0.5f64);
    assert_eq!(alltypes::DEFAULT_LIMIT, f64::INFINITY);
    assert_eq!(alltypes::DEFAULT_LABEL, "hi");
    assert_eq!(alltypes::DEFAULT_KIND_PROP, Kind::Fixed);
}

#[test]
fn error_names_are_fqdn() {
    use zbus::DBusError;
    let e = alltypes_errors::Errors::TooBig("x".to_string());
    assert_eq!(e.name().to_string(), "com.example.AllTypes.Error.TooBig");
    let e = alltypes_errors::Errors::InvalidArgument("y".to_string());
    assert_eq!(
        e.name().to_string(),
        "com.example.AllTypes.Error.InvalidArgument"
    );
    let e = alltypes_events::Events::ThresholdCrossed("z".to_string());
    assert_eq!(
        e.name().to_string(),
        "com.example.AllTypes.ThresholdCrossed"
    );
}
