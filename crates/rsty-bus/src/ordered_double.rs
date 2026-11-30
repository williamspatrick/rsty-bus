use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use zbus::{OwnedVariant, Type, Variant};

/// Total-order wrapper for `f64` for use in `BTreeSet`/`BTreeMap`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OrderedDouble(pub f64);

impl OrderedDouble {
    pub fn new(v: f64) -> Self {
        Self(v)
    }

    pub fn into_inner(self) -> f64 {
        self.0
    }
}

impl From<f64> for OrderedDouble {
    fn from(v: f64) -> Self {
        Self(v)
    }
}

impl From<OrderedDouble> for f64 {
    fn from(v: OrderedDouble) -> Self {
        v.0
    }
}

impl PartialEq for OrderedDouble {
    fn eq(&self, other: &Self) -> bool {
        self.0.total_cmp(&other.0) == Ordering::Equal
    }
}

impl Eq for OrderedDouble {}

impl PartialOrd for OrderedDouble {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OrderedDouble {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl std::hash::Hash for OrderedDouble {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.to_bits().hash(state)
    }
}

impl Type for OrderedDouble {
    const SIGNATURE: &'static zbus::Signature = &zbus::Signature::F64;
}

impl From<OrderedDouble> for Variant<'_> {
    fn from(v: OrderedDouble) -> Self {
        Variant::F64(v.0)
    }
}

impl<'v> TryFrom<Variant<'v>> for OrderedDouble {
    type Error = zbus::Error;
    fn try_from(v: Variant<'v>) -> Result<Self, Self::Error> {
        match v {
            Variant::F64(f) => Ok(Self(f)),
            _ => Err(zbus::Error::IncorrectType),
        }
    }
}

impl TryFrom<OwnedVariant> for OrderedDouble {
    type Error = zbus::Error;
    fn try_from(v: OwnedVariant) -> Result<Self, Self::Error> {
        let ve: Variant<'_> = v.into();
        Self::try_from(ve)
    }
}

impl From<OrderedDouble> for OwnedVariant {
    fn from(v: OrderedDouble) -> Self {
        OwnedVariant::try_from(Variant::F64(v.0)).expect("f64 converts to OwnedVariant")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn total_order_sorts_nan_deterministically() {
        let mut s = BTreeSet::new();
        s.insert(OrderedDouble(f64::NAN));
        s.insert(OrderedDouble(1.0));
        s.insert(OrderedDouble(f64::NEG_INFINITY));
        assert_eq!(s.len(), 3);
        let v: Vec<f64> = s.into_iter().map(|d| d.0).collect();
        assert_eq!(v[0], f64::NEG_INFINITY);
        assert_eq!(v[1], 1.0);
        assert!(v[2].is_nan());
    }

    #[test]
    fn nan_equals_nan_under_total_order() {
        assert_eq!(OrderedDouble(f64::NAN), OrderedDouble(f64::NAN));
    }

    #[test]
    fn zero_ordering() {
        assert!(OrderedDouble(-0.0) < OrderedDouble(0.0));
    }

    #[test]
    fn roundtrip_value() {
        let v = Variant::F64(2.5);
        let o = OrderedDouble::try_from(v).unwrap();
        assert_eq!(o.0, 2.5);
        let back = Variant::from(o);
        assert_eq!(back, Variant::F64(2.5));
    }

    #[test]
    fn wrong_type_errors() {
        let v = Variant::Str("x".into());
        assert!(OrderedDouble::try_from(v).is_err());
    }

    #[test]
    fn signature_is_f64() {
        assert_eq!(OrderedDouble::SIGNATURE, &zbus::Signature::F64);
    }
}
