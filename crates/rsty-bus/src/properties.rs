//! Helpers for batch property reads (`GetAll`, `GetManagedObjects`).

use std::collections::HashMap;

use zbus::OwnedVariant;

/// Extract one interface's properties from a `GetManagedObjects` result and
/// map them into the generated `Properties` struct.
///
/// This is the `GetAll`-without-extra-round-trips path: fetch the managed
/// objects once, then unpack each interface of interest locally.
pub fn unpack_interface<T>(
    objects: &zbus::fdo::ManagedObjects,
    path: &str,
    interface: &str,
) -> Result<T, zbus::Error>
where
    T: TryFrom<HashMap<String, OwnedVariant>, Error = zbus::Error>,
{
    let ifaces = objects
        .iter()
        .find(|(p, _)| p.as_str() == path)
        .map(|(_, v)| v)
        .ok_or_else(|| zbus::Error::Failure(format!("managed objects missing path `{path}`")))?;
    let props = ifaces
        .iter()
        .find(|(k, _)| k.as_str() == interface)
        .map(|(_, v)| v.clone())
        .ok_or_else(|| {
            zbus::Error::Failure(format!("path `{path}` missing interface `{interface}`"))
        })?;
    T::try_from(props)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::names::{InterfaceName, OwnedInterfaceName};
    use zbus::{ObjectPath, OwnedObjectPath, Variant};

    fn sample(
    ) -> HashMap<OwnedObjectPath, HashMap<OwnedInterfaceName, HashMap<String, OwnedVariant>>> {
        let mut props = HashMap::new();
        props.insert(
            "Value".to_string(),
            OwnedVariant::try_from(Variant::F64(3.5)).unwrap(),
        );
        let mut ifaces = HashMap::new();
        ifaces.insert(
            OwnedInterfaceName::from(InterfaceName::try_from("com.example.Sensor").unwrap()),
            props,
        );
        let mut objects = HashMap::new();
        objects.insert(
            OwnedObjectPath::try_from("/com/example/sensor0").unwrap(),
            ifaces,
        );
        objects
    }

    #[derive(Debug, PartialEq)]
    struct SensorProps {
        value: f64,
    }

    impl TryFrom<HashMap<String, OwnedVariant>> for SensorProps {
        type Error = zbus::Error;
        fn try_from(map: HashMap<String, OwnedVariant>) -> Result<Self, Self::Error> {
            let v = map.get("Value").ok_or(zbus::Error::IncorrectType)?;
            let value = f64::try_from(v.clone())?;
            Ok(Self { value })
        }
    }

    #[test]
    fn unpacks_interface() {
        let objects = sample();
        let path = ObjectPath::try_from("/com/example/sensor0").unwrap();
        let props: SensorProps =
            unpack_interface(&objects, path.as_str(), "com.example.Sensor").unwrap();
        assert_eq!(props.value, 3.5);
    }

    #[test]
    fn missing_path_or_interface_errors() {
        let objects = sample();
        assert!(unpack_interface::<SensorProps>(
            &objects,
            "/com/example/nope",
            "com.example.Sensor"
        )
        .is_err());
        assert!(unpack_interface::<SensorProps>(
            &objects,
            "/com/example/sensor0",
            "com.example.Nope"
        )
        .is_err());
    }
}
