//! Common types for `com.example.AllTypes`.
pub const INTERFACE_NAME: &str = "com.example.AllTypes";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {

    Fixed,

    Variable,

}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {

            Self::Fixed => "com.example.AllTypes.Kind.Fixed",

            Self::Variable => "com.example.AllTypes.Kind.Variable",

        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {

            "com.example.AllTypes.Kind.Fixed" => Some(Self::Fixed),

            "com.example.AllTypes.Kind.Variable" => Some(Self::Variable),

            _ => None,
        }
    }
}

impl ::zbus::zvariant::Type for Kind {
    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Str;
}

impl ::zbus::zvariant::Basic for Kind {
    const SIGNATURE_CHAR: char = 's';
    const SIGNATURE_STR: &'static str = "s";
}

impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for Kind {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::Value<'a>) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {
        match v {
            ::zbus::zvariant::Value::Str(s) => Self::from_str(&s).ok_or(::zbus::zvariant::Error::IncorrectType),
            _ => Err(::zbus::zvariant::Error::IncorrectType),
        }
    }
}

impl ::std::convert::TryFrom<::zbus::zvariant::OwnedValue> for Kind {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::OwnedValue) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {
        let ve: ::zbus::zvariant::Value<'_> = v.into();
        <Self as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(ve)
    }
}

impl<'a> ::std::convert::From<Kind> for ::zbus::zvariant::Value<'a> {
    fn from(v: Kind) -> Self {
        Self::from(v.as_str().to_owned())
    }
}

impl ::std::convert::From<Kind> for ::zbus::zvariant::OwnedValue {
    fn from(v: Kind) -> Self {
        Self::try_from(::zbus::zvariant::Value::from(v)).expect("string converts")
    }
}

impl ::serde::Serialize for Kind {
    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> ::serde::Deserialize<'de> for Kind {
    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {
        let s = <::std::string::String as ::serde::Deserialize>::deserialize(d)?;
        Self::from_str(&s).ok_or_else(|| ::serde::de::Error::custom("invalid enum string"))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Other {

    Alpha,

    Beta,

}

impl Other {
    pub fn as_str(self) -> &'static str {
        match self {

            Self::Alpha => "com.example.AllTypes.Other.Alpha",

            Self::Beta => "com.example.AllTypes.Other.Beta",

        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {

            "com.example.AllTypes.Other.Alpha" => Some(Self::Alpha),

            "com.example.AllTypes.Other.Beta" => Some(Self::Beta),

            _ => None,
        }
    }
}

impl ::zbus::zvariant::Type for Other {
    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Str;
}

impl ::zbus::zvariant::Basic for Other {
    const SIGNATURE_CHAR: char = 's';
    const SIGNATURE_STR: &'static str = "s";
}

impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for Other {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::Value<'a>) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {
        match v {
            ::zbus::zvariant::Value::Str(s) => Self::from_str(&s).ok_or(::zbus::zvariant::Error::IncorrectType),
            _ => Err(::zbus::zvariant::Error::IncorrectType),
        }
    }
}

impl ::std::convert::TryFrom<::zbus::zvariant::OwnedValue> for Other {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::OwnedValue) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {
        let ve: ::zbus::zvariant::Value<'_> = v.into();
        <Self as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(ve)
    }
}

impl<'a> ::std::convert::From<Other> for ::zbus::zvariant::Value<'a> {
    fn from(v: Other) -> Self {
        Self::from(v.as_str().to_owned())
    }
}

impl ::std::convert::From<Other> for ::zbus::zvariant::OwnedValue {
    fn from(v: Other) -> Self {
        Self::try_from(::zbus::zvariant::Value::from(v)).expect("string converts")
    }
}

impl ::serde::Serialize for Other {
    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> ::serde::Deserialize<'de> for Other {
    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {
        let s = <::std::string::String as ::serde::Deserialize>::deserialize(d)?;
        Self::from_str(&s).ok_or_else(|| ::serde::de::Error::custom("invalid enum string"))
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum ChoiceVariant {

    Boolean(bool),

    String(::std::string::String),

}

impl ::zbus::zvariant::Type for ChoiceVariant {
    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Variant;
}

impl ::std::convert::From<ChoiceVariant> for ::zbus::zvariant::OwnedValue {
    fn from(v: ChoiceVariant) -> Self {
        match v {

            ChoiceVariant::Boolean(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect("variant member converts"),

            ChoiceVariant::String(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect("variant member converts"),

        }
    }
}

impl<'a> ::std::convert::From<ChoiceVariant> for ::zbus::zvariant::Value<'a> {
    fn from(v: ChoiceVariant) -> Self {
        match v {

            ChoiceVariant::Boolean(x) => Self::from(x),

            ChoiceVariant::String(x) => Self::from(x),

        }
    }
}

impl ::serde::Serialize for ChoiceVariant {
    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {
        <::zbus::zvariant::OwnedValue as ::serde::Serialize>::serialize(&::zbus::zvariant::OwnedValue::from(self.clone()), s)
    }
}

impl<'de> ::serde::Deserialize<'de> for ChoiceVariant {
    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {
        let v = <::zbus::zvariant::OwnedValue as ::serde::Deserialize>::deserialize(d)?;
        <Self as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v).map_err(::serde::de::Error::custom)
    }
}

impl ::std::convert::TryFrom<::zbus::zvariant::OwnedValue> for ChoiceVariant {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::OwnedValue) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {

        if let ::std::result::Result::Ok(x) = <bool as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) { return ::std::result::Result::Ok(ChoiceVariant::Boolean(x)); }

        if let ::std::result::Result::Ok(x) = <::std::string::String as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) { return ::std::result::Result::Ok(ChoiceVariant::String(x)); }


        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)

    }
}

impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for ChoiceVariant {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::Value<'a>) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {

        if let ::std::result::Result::Ok(x) = <bool as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok(ChoiceVariant::Boolean(x)); }

        if let ::std::result::Result::Ok(x) = <::std::string::String as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok(ChoiceVariant::String(x)); }


        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)

    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum ModeVariant {

    Kind(Kind),

    Other(Other),

}

impl ::zbus::zvariant::Type for ModeVariant {
    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Variant;
}

impl ::std::convert::From<ModeVariant> for ::zbus::zvariant::OwnedValue {
    fn from(v: ModeVariant) -> Self {
        match v {

            ModeVariant::Kind(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect("variant member converts"),

            ModeVariant::Other(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect("variant member converts"),

        }
    }
}

impl<'a> ::std::convert::From<ModeVariant> for ::zbus::zvariant::Value<'a> {
    fn from(v: ModeVariant) -> Self {
        match v {

            ModeVariant::Kind(x) => Self::from(x),

            ModeVariant::Other(x) => Self::from(x),

        }
    }
}

impl ::serde::Serialize for ModeVariant {
    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {
        <::zbus::zvariant::OwnedValue as ::serde::Serialize>::serialize(&::zbus::zvariant::OwnedValue::from(self.clone()), s)
    }
}

impl<'de> ::serde::Deserialize<'de> for ModeVariant {
    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {
        let v = <::zbus::zvariant::OwnedValue as ::serde::Deserialize>::deserialize(d)?;
        <Self as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v).map_err(::serde::de::Error::custom)
    }
}

impl ::std::convert::TryFrom<::zbus::zvariant::OwnedValue> for ModeVariant {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::OwnedValue) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {

        if let ::std::result::Result::Ok(x) = <Kind as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) { return ::std::result::Result::Ok(ModeVariant::Kind(x)); }

        if let ::std::result::Result::Ok(x) = <Other as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) { return ::std::result::Result::Ok(ModeVariant::Other(x)); }


        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)

    }
}

impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for ModeVariant {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::Value<'a>) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {

        if let ::std::result::Result::Ok(x) = <Kind as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok(ModeVariant::Kind(x)); }

        if let ::std::result::Result::Ok(x) = <Other as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok(ModeVariant::Other(x)); }


        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)

    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum PickVariant {

    Set0(::std::vec::Vec<Kind>),

    String(::std::string::String),

}

impl ::zbus::zvariant::Type for PickVariant {
    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Variant;
}

impl ::std::convert::From<PickVariant> for ::zbus::zvariant::OwnedValue {
    fn from(v: PickVariant) -> Self {
        match v {

            PickVariant::Set0(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect("variant member converts"),

            PickVariant::String(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect("variant member converts"),

        }
    }
}

impl<'a> ::std::convert::From<PickVariant> for ::zbus::zvariant::Value<'a> {
    fn from(v: PickVariant) -> Self {
        match v {

            PickVariant::Set0(x) => Self::from(x),

            PickVariant::String(x) => Self::from(x),

        }
    }
}

impl ::serde::Serialize for PickVariant {
    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {
        <::zbus::zvariant::OwnedValue as ::serde::Serialize>::serialize(&::zbus::zvariant::OwnedValue::from(self.clone()), s)
    }
}

impl<'de> ::serde::Deserialize<'de> for PickVariant {
    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {
        let v = <::zbus::zvariant::OwnedValue as ::serde::Deserialize>::deserialize(d)?;
        <Self as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v).map_err(::serde::de::Error::custom)
    }
}

impl ::std::convert::TryFrom<::zbus::zvariant::OwnedValue> for PickVariant {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::OwnedValue) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {

        if let ::std::result::Result::Ok(x) = <::std::vec::Vec<Kind> as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) { return ::std::result::Result::Ok(PickVariant::Set0(x)); }

        if let ::std::result::Result::Ok(x) = <::std::string::String as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) { return ::std::result::Result::Ok(PickVariant::String(x)); }


        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)

    }
}

impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for PickVariant {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::Value<'a>) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {

        if let ::std::result::Result::Ok(x) = <::std::vec::Vec<Kind> as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok(PickVariant::Set0(x)); }

        if let ::std::result::Result::Ok(x) = <::std::string::String as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok(PickVariant::String(x)); }


        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)

    }
}
/// Named argument struct for a wide method: too many parameters for a tuple.
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize, ::zbus::zvariant::Type)]
pub struct WideSumArgs {

    pub v00: u32,

    pub v01: u32,

    pub v02: u32,

    pub v03: u32,

    pub v04: u32,

    pub v05: u32,

    pub v06: u32,

    pub v07: u32,

    pub v08: u32,

    pub v09: u32,

    pub v10: u32,

    pub v11: u32,

    pub v12: u32,

    pub v13: u32,

    pub v14: u32,

    pub v15: u32,

    pub v16: u32,

}
pub const DEFAULT_FLAG: bool = true;

pub const DEFAULT_COUNTER: u32 = 42;

pub const DEFAULT_BIG: u64 = u64::MAX;

pub const DEFAULT_SMALL: i16 = -7;

pub const DEFAULT_FLOOR: i32 = i32::MIN;

pub const DEFAULT_RATIO: f64 = 0.5;

pub const DEFAULT_LIMIT: f64 = f64::INFINITY;

pub const DEFAULT_LABEL: &str = "hi";

pub const DEFAULT_PATH: &str = "/com/example/fallback";

pub const DEFAULT_KIND_PROP: Kind = Kind::Fixed;

#[derive(Debug, Clone, PartialEq)]
pub struct AllTypesProperties {

    pub flag: bool,

    pub counter: u32,

    pub big: u64,

    pub small: i16,

    pub floor: i32,

    pub ratio: f64,

    pub limit: f64,

    pub label: ::std::string::String,

    pub path: ::zbus::zvariant::OwnedObjectPath,

    pub sig: ::zbus::zvariant::Signature,

    pub numbers: ::std::vec::Vec<u32>,

    pub unique: ::std::vec::Vec<::std::string::String>,

    pub lookup: ::std::collections::HashMap<::std::string::String, u64>,

    pub pair: (i32, ::std::string::String),

    pub choice: ChoiceVariant,

    pub mode: ModeVariant,

    pub pick: PickVariant,

    pub kind_prop: Kind,

    pub read_only_prop: u32,

    pub const_prop: ::std::string::String,

    pub stale_prop: u32,

}

impl ::std::convert::TryFrom<::std::collections::HashMap<::std::string::String, ::zbus::zvariant::OwnedValue>> for AllTypesProperties {
    type Error = ::zbus::zvariant::Error;
    fn try_from(map: ::std::collections::HashMap<::std::string::String, ::zbus::zvariant::OwnedValue>) -> ::std::result::Result<Self, Self::Error> {
        Ok(Self {

            flag: match map.get("Flag") {
                Some(v) => <bool as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Flag': {e}")))?,
                None => DEFAULT_FLAG,
            },

            counter: match map.get("Counter") {
                Some(v) => <u32 as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Counter': {e}")))?,
                None => DEFAULT_COUNTER,
            },

            big: match map.get("Big") {
                Some(v) => <u64 as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Big': {e}")))?,
                None => DEFAULT_BIG,
            },

            small: match map.get("Small") {
                Some(v) => <i16 as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Small': {e}")))?,
                None => DEFAULT_SMALL,
            },

            floor: match map.get("Floor") {
                Some(v) => <i32 as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Floor': {e}")))?,
                None => DEFAULT_FLOOR,
            },

            ratio: match map.get("Ratio") {
                Some(v) => <f64 as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Ratio': {e}")))?,
                None => DEFAULT_RATIO,
            },

            limit: match map.get("Limit") {
                Some(v) => <f64 as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Limit': {e}")))?,
                None => DEFAULT_LIMIT,
            },

            label: match map.get("Label") {
                Some(v) => <::std::string::String as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Label': {e}")))?,
                None => DEFAULT_LABEL.to_owned(),
            },

            path: match map.get("Path") {
                Some(v) => <::zbus::zvariant::OwnedObjectPath as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Path': {e}")))?,
                None => match ::zbus::zvariant::OwnedObjectPath::try_from(DEFAULT_PATH) { Ok(v) => v, Err(_) => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'Path': invalid default"))) },
            },

            sig: match map.get("Sig") {
                Some(v) => <::zbus::zvariant::Signature as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Sig': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'Sig': missing"))),
            },

            numbers: match map.get("Numbers") {
                Some(v) => <::std::vec::Vec<u32> as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Numbers': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'Numbers': missing"))),
            },

            unique: match map.get("Unique") {
                Some(v) => <::std::vec::Vec<::std::string::String> as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Unique': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'Unique': missing"))),
            },

            lookup: match map.get("Lookup") {
                Some(v) => <::std::collections::HashMap<::std::string::String, u64> as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Lookup': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'Lookup': missing"))),
            },

            pair: match map.get("Pair") {
                Some(v) => <(i32, ::std::string::String) as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Pair': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'Pair': missing"))),
            },

            choice: match map.get("Choice") {
                Some(v) => <ChoiceVariant as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Choice': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'Choice': missing"))),
            },

            mode: match map.get("Mode") {
                Some(v) => <ModeVariant as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Mode': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'Mode': missing"))),
            },

            pick: match map.get("Pick") {
                Some(v) => <PickVariant as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Pick': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'Pick': missing"))),
            },

            kind_prop: match map.get("KindProp") {
                Some(v) => <Kind as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'KindProp': {e}")))?,
                None => DEFAULT_KIND_PROP,
            },

            read_only_prop: match map.get("ReadOnlyProp") {
                Some(v) => <u32 as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'ReadOnlyProp': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'ReadOnlyProp': missing"))),
            },

            const_prop: match map.get("ConstProp") {
                Some(v) => <::std::string::String as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'ConstProp': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'ConstProp': missing"))),
            },

            stale_prop: match map.get("StaleProp") {
                Some(v) => <u32 as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'StaleProp': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'StaleProp': missing"))),
            },

        })
    }
}
pub const PATH_NAMESPACE_PATH: &str = "/com/example/all";

pub const PATH_NAMESPACE_PATH_ITEM: &str = "item";

pub const SERVICE_NAME: &str = "com.example.All";


// Async proxy for `com.example.AllTypes`.
#[::zbus::proxy(interface = "com.example.AllTypes", assume_defaults = true)]
pub trait AllTypesProxy {

    #[zbus(name = "Transform")]
    fn transform(&self, pair: (::std::string::String, u32), opts: ::std::vec::Vec<::std::string::String>) -> ::zbus::Result<(::std::collections::HashMap<::std::string::String, u64>, bool)>;

    #[zbus(name = "Ping", no_reply)]
    fn ping(&self) -> ::zbus::Result<()>;

    #[zbus(name = "Reset")]
    fn reset(&self) -> ::zbus::Result<()>;


    #[zbus(name = "Flag", property)]
    fn flag(&self) -> ::zbus::Result<bool>;

    #[zbus(name = "Flag", property)]
    fn set_flag(&self, value: bool) -> ::zbus::Result<()>;


    #[zbus(name = "Counter", property)]
    fn counter(&self) -> ::zbus::Result<u32>;

    #[zbus(name = "Counter", property)]
    fn set_counter(&self, value: u32) -> ::zbus::Result<()>;


    #[zbus(name = "Big", property)]
    fn big(&self) -> ::zbus::Result<u64>;

    #[zbus(name = "Big", property)]
    fn set_big(&self, value: u64) -> ::zbus::Result<()>;


    #[zbus(name = "Small", property)]
    fn small(&self) -> ::zbus::Result<i16>;

    #[zbus(name = "Small", property)]
    fn set_small(&self, value: i16) -> ::zbus::Result<()>;


    #[zbus(name = "Floor", property)]
    fn floor(&self) -> ::zbus::Result<i32>;

    #[zbus(name = "Floor", property)]
    fn set_floor(&self, value: i32) -> ::zbus::Result<()>;


    #[zbus(name = "Ratio", property)]
    fn ratio(&self) -> ::zbus::Result<f64>;

    #[zbus(name = "Ratio", property)]
    fn set_ratio(&self, value: f64) -> ::zbus::Result<()>;


    #[zbus(name = "Limit", property)]
    fn limit(&self) -> ::zbus::Result<f64>;

    #[zbus(name = "Limit", property)]
    fn set_limit(&self, value: f64) -> ::zbus::Result<()>;


    #[zbus(name = "Label", property)]
    fn label(&self) -> ::zbus::Result<::std::string::String>;

    #[zbus(name = "Label", property)]
    fn set_label(&self, value: ::std::string::String) -> ::zbus::Result<()>;


    #[zbus(name = "Path", property)]
    fn path(&self) -> ::zbus::Result<::zbus::zvariant::OwnedObjectPath>;

    #[zbus(name = "Path", property)]
    fn set_path(&self, value: ::zbus::zvariant::OwnedObjectPath) -> ::zbus::Result<()>;


    #[zbus(name = "Sig", property)]
    fn sig(&self) -> ::zbus::Result<::zbus::zvariant::Signature>;

    #[zbus(name = "Sig", property)]
    fn set_sig(&self, value: ::zbus::zvariant::Signature) -> ::zbus::Result<()>;


    #[zbus(name = "Numbers", property)]
    fn numbers(&self) -> ::zbus::Result<::std::vec::Vec<u32>>;

    #[zbus(name = "Numbers", property)]
    fn set_numbers(&self, value: ::std::vec::Vec<u32>) -> ::zbus::Result<()>;


    #[zbus(name = "Unique", property)]
    fn unique(&self) -> ::zbus::Result<::std::vec::Vec<::std::string::String>>;

    #[zbus(name = "Unique", property)]
    fn set_unique(&self, value: ::std::vec::Vec<::std::string::String>) -> ::zbus::Result<()>;


    #[zbus(name = "Lookup", property)]
    fn lookup(&self) -> ::zbus::Result<::std::collections::HashMap<::std::string::String, u64>>;

    #[zbus(name = "Lookup", property)]
    fn set_lookup(&self, value: ::std::collections::HashMap<::std::string::String, u64>) -> ::zbus::Result<()>;


    #[zbus(name = "Pair", property)]
    fn pair(&self) -> ::zbus::Result<(i32, ::std::string::String)>;

    #[zbus(name = "Pair", property)]
    fn set_pair(&self, value: (i32, ::std::string::String)) -> ::zbus::Result<()>;


    #[zbus(name = "Choice", property)]
    fn choice(&self) -> ::zbus::Result<ChoiceVariant>;

    #[zbus(name = "Choice", property)]
    fn set_choice(&self, value: ChoiceVariant) -> ::zbus::Result<()>;


    #[zbus(name = "Mode", property)]
    fn mode(&self) -> ::zbus::Result<ModeVariant>;

    #[zbus(name = "Mode", property)]
    fn set_mode(&self, value: ModeVariant) -> ::zbus::Result<()>;


    #[zbus(name = "Pick", property)]
    fn pick(&self) -> ::zbus::Result<PickVariant>;

    #[zbus(name = "Pick", property)]
    fn set_pick(&self, value: PickVariant) -> ::zbus::Result<()>;


    #[zbus(name = "KindProp", property)]
    fn kind_prop(&self) -> ::zbus::Result<Kind>;

    #[zbus(name = "KindProp", property)]
    fn set_kind_prop(&self, value: Kind) -> ::zbus::Result<()>;


    #[zbus(name = "ReadOnlyProp", property)]
    fn read_only_prop(&self) -> ::zbus::Result<u32>;


    #[zbus(name = "ConstProp", property(emits_changed_signal = "const"))]
    fn const_prop(&self) -> ::zbus::Result<::std::string::String>;


    #[zbus(name = "StaleProp", property(emits_changed_signal = "invalidates"))]
    fn stale_prop(&self) -> ::zbus::Result<u32>;

    #[zbus(name = "StaleProp", property)]
    fn set_stale_prop(&self, value: u32) -> ::zbus::Result<()>;



    #[zbus(name = "Changed", signal)]
    fn changed(&self, new_value: u32, label: ::std::string::String) -> ::zbus::Result<()>;

}
// Wide methods bypass the `#[proxy]` macro, which packs call arguments
// into a tuple (limited to 16-element tuples), and pass a
// named argument struct instead.
impl AllTypesProxyProxy<'_> {

    /// Wide methods bypass the tuple limit by passing a named argument struct.
    #[allow(clippy::too_many_arguments)]
    pub async fn wide_sum(&self, v00: u32, v01: u32, v02: u32, v03: u32, v04: u32, v05: u32, v06: u32, v07: u32, v08: u32, v09: u32, v10: u32, v11: u32, v12: u32, v13: u32, v14: u32, v15: u32, v16: u32) -> ::zbus::Result<u64> {
        let args = WideSumArgs {

            v00,

            v01,

            v02,

            v03,

            v04,

            v05,

            v06,

            v07,

            v08,

            v09,

            v10,

            v11,

            v12,

            v13,

            v14,

            v15,

            v16,

        };
        self.inner().call("WideSum", &args).await
    }

}
/// Static dispatch only, so `async fn` in this generated trait is fine.
#[allow(async_fn_in_trait)]
pub trait AllTypesProxyExt {
    /// Fetch all properties in a single round trip.
    async fn properties(&self) -> ::zbus::Result<AllTypesProperties>;
}

impl AllTypesProxyExt for AllTypesProxyProxy<'_> {
    async fn properties(&self) -> ::zbus::Result<AllTypesProperties> {
        let inner = self.inner();
        let map = ::zbus::fdo::PropertiesProxy::builder(inner.connection())
            .destination(inner.destination().to_owned())?
            .path(inner.path().to_owned())?
            .build()
            .await?
            .get_all(inner.interface().clone())
            .await?;
        AllTypesProperties::try_from(map).map_err(::zbus::Error::from)
    }
}

pub struct AllTypesServer;
// Async server for `com.example.AllTypes`.
#[::zbus::interface(name = "com.example.AllTypes")]
impl AllTypesServer {

    #[zbus(name = "Transform", out_args("Table", "Ok"))]
    async fn transform(&self, _pair: (::std::string::String, u32), _opts: ::std::vec::Vec<::std::string::String>) -> ::zbus::fdo::Result<(::std::collections::HashMap<::std::string::String, u64>, bool)> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }

    #[zbus(name = "Ping")]
    async fn ping(&self) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }

    #[zbus(name = "Reset")]
    async fn reset(&self) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }


    #[zbus(name = "WideSum")]
    async fn wide_sum(&self, _args: WideSumArgs) -> ::zbus::fdo::Result<u64> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }


    #[zbus(name = "Flag", property)]
    async fn flag(&self) -> ::zbus::fdo::Result<bool> {
        Err(::zbus::fdo::Error::UnknownProperty("Flag".into()))
    }

    #[zbus(name = "Counter", property)]
    async fn counter(&self) -> ::zbus::fdo::Result<u32> {
        Err(::zbus::fdo::Error::UnknownProperty("Counter".into()))
    }

    #[zbus(name = "Big", property)]
    async fn big(&self) -> ::zbus::fdo::Result<u64> {
        Err(::zbus::fdo::Error::UnknownProperty("Big".into()))
    }

    #[zbus(name = "Small", property)]
    async fn small(&self) -> ::zbus::fdo::Result<i16> {
        Err(::zbus::fdo::Error::UnknownProperty("Small".into()))
    }

    #[zbus(name = "Floor", property)]
    async fn floor(&self) -> ::zbus::fdo::Result<i32> {
        Err(::zbus::fdo::Error::UnknownProperty("Floor".into()))
    }

    #[zbus(name = "Ratio", property)]
    async fn ratio(&self) -> ::zbus::fdo::Result<f64> {
        Err(::zbus::fdo::Error::UnknownProperty("Ratio".into()))
    }

    #[zbus(name = "Limit", property)]
    async fn limit(&self) -> ::zbus::fdo::Result<f64> {
        Err(::zbus::fdo::Error::UnknownProperty("Limit".into()))
    }

    #[zbus(name = "Label", property)]
    async fn label(&self) -> ::zbus::fdo::Result<::std::string::String> {
        Err(::zbus::fdo::Error::UnknownProperty("Label".into()))
    }

    #[zbus(name = "Path", property)]
    async fn path(&self) -> ::zbus::fdo::Result<::zbus::zvariant::OwnedObjectPath> {
        Err(::zbus::fdo::Error::UnknownProperty("Path".into()))
    }

    #[zbus(name = "Sig", property)]
    async fn sig(&self) -> ::zbus::fdo::Result<::zbus::zvariant::Signature> {
        Err(::zbus::fdo::Error::UnknownProperty("Sig".into()))
    }

    #[zbus(name = "Numbers", property)]
    async fn numbers(&self) -> ::zbus::fdo::Result<::std::vec::Vec<u32>> {
        Err(::zbus::fdo::Error::UnknownProperty("Numbers".into()))
    }

    #[zbus(name = "Unique", property)]
    async fn unique(&self) -> ::zbus::fdo::Result<::std::vec::Vec<::std::string::String>> {
        Err(::zbus::fdo::Error::UnknownProperty("Unique".into()))
    }

    #[zbus(name = "Lookup", property)]
    async fn lookup(&self) -> ::zbus::fdo::Result<::std::collections::HashMap<::std::string::String, u64>> {
        Err(::zbus::fdo::Error::UnknownProperty("Lookup".into()))
    }

    #[zbus(name = "Pair", property)]
    async fn pair(&self) -> ::zbus::fdo::Result<(i32, ::std::string::String)> {
        Err(::zbus::fdo::Error::UnknownProperty("Pair".into()))
    }

    #[zbus(name = "Choice", property)]
    async fn choice(&self) -> ::zbus::fdo::Result<ChoiceVariant> {
        Err(::zbus::fdo::Error::UnknownProperty("Choice".into()))
    }

    #[zbus(name = "Mode", property)]
    async fn mode(&self) -> ::zbus::fdo::Result<ModeVariant> {
        Err(::zbus::fdo::Error::UnknownProperty("Mode".into()))
    }

    #[zbus(name = "Pick", property)]
    async fn pick(&self) -> ::zbus::fdo::Result<PickVariant> {
        Err(::zbus::fdo::Error::UnknownProperty("Pick".into()))
    }

    #[zbus(name = "KindProp", property)]
    async fn kind_prop(&self) -> ::zbus::fdo::Result<Kind> {
        Err(::zbus::fdo::Error::UnknownProperty("KindProp".into()))
    }

    #[zbus(name = "ReadOnlyProp", property)]
    async fn read_only_prop(&self) -> ::zbus::fdo::Result<u32> {
        Err(::zbus::fdo::Error::UnknownProperty("ReadOnlyProp".into()))
    }

    #[zbus(name = "ConstProp", property(emits_changed_signal = "const"))]
    async fn const_prop(&self) -> ::zbus::fdo::Result<::std::string::String> {
        Err(::zbus::fdo::Error::UnknownProperty("ConstProp".into()))
    }

    #[zbus(name = "StaleProp", property(emits_changed_signal = "invalidates"))]
    async fn stale_prop(&self) -> ::zbus::fdo::Result<u32> {
        Err(::zbus::fdo::Error::UnknownProperty("StaleProp".into()))
    }


    #[zbus(name = "Flag", property)]
    async fn set_flag(&self, _value: bool) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Counter", property)]
    async fn set_counter(&self, _value: u32) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Big", property)]
    async fn set_big(&self, _value: u64) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Small", property)]
    async fn set_small(&self, _value: i16) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Floor", property)]
    async fn set_floor(&self, _value: i32) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Ratio", property)]
    async fn set_ratio(&self, _value: f64) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Limit", property)]
    async fn set_limit(&self, _value: f64) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Label", property)]
    async fn set_label(&self, _value: ::std::string::String) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Path", property)]
    async fn set_path(&self, _value: ::zbus::zvariant::OwnedObjectPath) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Sig", property)]
    async fn set_sig(&self, _value: ::zbus::zvariant::Signature) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Numbers", property)]
    async fn set_numbers(&self, _value: ::std::vec::Vec<u32>) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Unique", property)]
    async fn set_unique(&self, _value: ::std::vec::Vec<::std::string::String>) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Lookup", property)]
    async fn set_lookup(&self, _value: ::std::collections::HashMap<::std::string::String, u64>) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Pair", property)]
    async fn set_pair(&self, _value: (i32, ::std::string::String)) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Choice", property)]
    async fn set_choice(&self, _value: ChoiceVariant) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Mode", property)]
    async fn set_mode(&self, _value: ModeVariant) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Pick", property)]
    async fn set_pick(&self, _value: PickVariant) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "KindProp", property)]
    async fn set_kind_prop(&self, _value: Kind) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "StaleProp", property)]
    async fn set_stale_prop(&self, _value: u32) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }


    #[zbus(name = "Changed", signal)]
    async fn changed(emitter: &::zbus::object_server::SignalEmitter<'_>, new_value: u32, label: ::std::string::String) -> ::zbus::Result<()>;

}
