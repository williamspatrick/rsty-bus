//! Common types for `com.example.Calculator`.
pub const INTERFACE_NAME: &str = "com.example.Calculator";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rounding {

    Up,

    Down,

}

impl Rounding {
    pub fn as_str(self) -> &'static str {
        match self {

            Self::Up => "com.example.Calculator.Rounding.Up",

            Self::Down => "com.example.Calculator.Rounding.Down",

        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {

            "com.example.Calculator.Rounding.Up" => Some(Self::Up),

            "com.example.Calculator.Rounding.Down" => Some(Self::Down),

            _ => None,
        }
    }
}

impl ::zbus::zvariant::Type for Rounding {
    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Str;
}

impl ::zbus::zvariant::Basic for Rounding {
    const SIGNATURE_CHAR: char = 's';
    const SIGNATURE_STR: &'static str = "s";
}

impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for Rounding {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::Value<'a>) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {
        match v {
            ::zbus::zvariant::Value::Str(s) => Self::from_str(&s).ok_or(::zbus::zvariant::Error::IncorrectType),
            _ => Err(::zbus::zvariant::Error::IncorrectType),
        }
    }
}

impl ::std::convert::TryFrom<::zbus::zvariant::OwnedValue> for Rounding {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::OwnedValue) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {
        let ve: ::zbus::zvariant::Value<'_> = v.into();
        <Self as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(ve)
    }
}

impl<'a> ::std::convert::From<Rounding> for ::zbus::zvariant::Value<'a> {
    fn from(v: Rounding) -> Self {
        Self::from(v.as_str().to_owned())
    }
}

impl ::std::convert::From<Rounding> for ::zbus::zvariant::OwnedValue {
    fn from(v: Rounding) -> Self {
        Self::try_from(::zbus::zvariant::Value::from(v)).expect("string converts")
    }
}

impl ::serde::Serialize for Rounding {
    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> ::serde::Deserialize<'de> for Rounding {
    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {
        let s = <::std::string::String as ::serde::Deserialize>::deserialize(d)?;
        Self::from_str(&s).ok_or_else(|| ::serde::de::Error::custom("invalid enum string"))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Notation {

    Fixed,

    Scientific,

}

impl Notation {
    pub fn as_str(self) -> &'static str {
        match self {

            Self::Fixed => "com.example.Calculator.Notation.Fixed",

            Self::Scientific => "com.example.Calculator.Notation.Scientific",

        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {

            "com.example.Calculator.Notation.Fixed" => Some(Self::Fixed),

            "com.example.Calculator.Notation.Scientific" => Some(Self::Scientific),

            _ => None,
        }
    }
}

impl ::zbus::zvariant::Type for Notation {
    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Str;
}

impl ::zbus::zvariant::Basic for Notation {
    const SIGNATURE_CHAR: char = 's';
    const SIGNATURE_STR: &'static str = "s";
}

impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for Notation {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::Value<'a>) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {
        match v {
            ::zbus::zvariant::Value::Str(s) => Self::from_str(&s).ok_or(::zbus::zvariant::Error::IncorrectType),
            _ => Err(::zbus::zvariant::Error::IncorrectType),
        }
    }
}

impl ::std::convert::TryFrom<::zbus::zvariant::OwnedValue> for Notation {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::OwnedValue) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {
        let ve: ::zbus::zvariant::Value<'_> = v.into();
        <Self as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(ve)
    }
}

impl<'a> ::std::convert::From<Notation> for ::zbus::zvariant::Value<'a> {
    fn from(v: Notation) -> Self {
        Self::from(v.as_str().to_owned())
    }
}

impl ::std::convert::From<Notation> for ::zbus::zvariant::OwnedValue {
    fn from(v: Notation) -> Self {
        Self::try_from(::zbus::zvariant::Value::from(v)).expect("string converts")
    }
}

impl ::serde::Serialize for Notation {
    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> ::serde::Deserialize<'de> for Notation {
    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {
        let s = <::std::string::String as ::serde::Deserialize>::deserialize(d)?;
        Self::from_str(&s).ok_or_else(|| ::serde::de::Error::custom("invalid enum string"))
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum ModeVariant {

    Rounding(Rounding),

    Notation(Notation),

}

impl ::zbus::zvariant::Type for ModeVariant {
    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Variant;
}

impl ::std::convert::From<ModeVariant> for ::zbus::zvariant::OwnedValue {
    fn from(v: ModeVariant) -> Self {
        match v {

            ModeVariant::Rounding(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect("variant member converts"),

            ModeVariant::Notation(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect("variant member converts"),

        }
    }
}

impl<'a> ::std::convert::From<ModeVariant> for ::zbus::zvariant::Value<'a> {
    fn from(v: ModeVariant) -> Self {
        match v {

            ModeVariant::Rounding(x) => Self::from(x),

            ModeVariant::Notation(x) => Self::from(x),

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

        if let ::std::result::Result::Ok(x) = <Rounding as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) { return ::std::result::Result::Ok(ModeVariant::Rounding(x)); }

        if let ::std::result::Result::Ok(x) = <Notation as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) { return ::std::result::Result::Ok(ModeVariant::Notation(x)); }


        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)

    }
}

impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for ModeVariant {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::Value<'a>) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {

        if let ::std::result::Result::Ok(x) = <Rounding as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok(ModeVariant::Rounding(x)); }

        if let ::std::result::Result::Ok(x) = <Notation as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok(ModeVariant::Notation(x)); }


        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)

    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum HistoryVariant {

    Set0(::std::vec::Vec<Rounding>),

    Notation(Notation),

}

impl ::zbus::zvariant::Type for HistoryVariant {
    const SIGNATURE: &'static ::zbus::zvariant::Signature = &::zbus::zvariant::Signature::Variant;
}

impl ::std::convert::From<HistoryVariant> for ::zbus::zvariant::OwnedValue {
    fn from(v: HistoryVariant) -> Self {
        match v {

            HistoryVariant::Set0(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect("variant member converts"),

            HistoryVariant::Notation(x) => Self::try_from(::zbus::zvariant::Value::from(x)).expect("variant member converts"),

        }
    }
}

impl<'a> ::std::convert::From<HistoryVariant> for ::zbus::zvariant::Value<'a> {
    fn from(v: HistoryVariant) -> Self {
        match v {

            HistoryVariant::Set0(x) => Self::from(x),

            HistoryVariant::Notation(x) => Self::from(x),

        }
    }
}

impl ::serde::Serialize for HistoryVariant {
    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {
        <::zbus::zvariant::OwnedValue as ::serde::Serialize>::serialize(&::zbus::zvariant::OwnedValue::from(self.clone()), s)
    }
}

impl<'de> ::serde::Deserialize<'de> for HistoryVariant {
    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {
        let v = <::zbus::zvariant::OwnedValue as ::serde::Deserialize>::deserialize(d)?;
        <Self as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v).map_err(::serde::de::Error::custom)
    }
}

impl ::std::convert::TryFrom<::zbus::zvariant::OwnedValue> for HistoryVariant {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::OwnedValue) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {

        if let ::std::result::Result::Ok(x) = <::std::vec::Vec<Rounding> as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) { return ::std::result::Result::Ok(HistoryVariant::Set0(x)); }

        if let ::std::result::Result::Ok(x) = <Notation as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()) { return ::std::result::Result::Ok(HistoryVariant::Notation(x)); }


        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)

    }
}

impl<'a> ::std::convert::TryFrom<::zbus::zvariant::Value<'a>> for HistoryVariant {
    type Error = ::zbus::zvariant::Error;
    fn try_from(v: ::zbus::zvariant::Value<'a>) -> ::std::result::Result<Self, ::zbus::zvariant::Error> {

        if let ::std::result::Result::Ok(x) = <::std::vec::Vec<Rounding> as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok(HistoryVariant::Set0(x)); }

        if let ::std::result::Result::Ok(x) = <Notation as ::std::convert::TryFrom<::zbus::zvariant::Value<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok(HistoryVariant::Notation(x)); }


        ::std::result::Result::Err(::zbus::zvariant::Error::IncorrectType)

    }
}
pub const DEFAULT_PRECISION: u32 = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct CalculatorProperties {

    pub precision: u32,

    pub mac_address: ::std::string::String,

    pub mode: ModeVariant,

    pub history: HistoryVariant,

}

impl ::std::convert::TryFrom<::std::collections::HashMap<::std::string::String, ::zbus::zvariant::OwnedValue>> for CalculatorProperties {
    type Error = ::zbus::zvariant::Error;
    fn try_from(map: ::std::collections::HashMap<::std::string::String, ::zbus::zvariant::OwnedValue>) -> ::std::result::Result<Self, Self::Error> {
        Ok(Self {

            precision: match map.get("Precision") {
                Some(v) => <u32 as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Precision': {e}")))?,
                None => DEFAULT_PRECISION,
            },

            mac_address: match map.get("MACAddress") {
                Some(v) => <::std::string::String as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'MACAddress': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'MACAddress': missing"))),
            },

            mode: match map.get("Mode") {
                Some(v) => <ModeVariant as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'Mode': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'Mode': missing"))),
            },

            history: match map.get("History") {
                Some(v) => <HistoryVariant as ::std::convert::TryFrom<::zbus::zvariant::OwnedValue>>::try_from(v.clone()).map_err(|e| ::zbus::zvariant::Error::Message(::std::format!("property 'History': {e}")))?,
                None => return ::std::result::Result::Err(::zbus::zvariant::Error::Message(::std::string::String::from("property 'History': missing"))),
            },

        })
    }
}

// Async proxy for `com.example.Calculator`.
#[::zbus::proxy(interface = "com.example.Calculator", assume_defaults = true)]
pub trait CalculatorProxy {

    #[zbus(name = "Add")]
    fn add(&self, a: i32, b: i32) -> ::zbus::Result<i32>;

    #[zbus(name = "Divide")]
    fn divide(&self, a: f64, b: f64) -> ::zbus::Result<f64>;


    #[zbus(name = "Precision", property)]
    fn precision(&self) -> ::zbus::Result<u32>;

    #[zbus(name = "Precision", property)]
    fn set_precision(&self, value: u32) -> ::zbus::Result<()>;


    #[zbus(name = "MACAddress", property)]
    fn mac_address(&self) -> ::zbus::Result<::std::string::String>;

    #[zbus(name = "MACAddress", property)]
    fn set_mac_address(&self, value: ::std::string::String) -> ::zbus::Result<()>;


    #[zbus(name = "Mode", property)]
    fn mode(&self) -> ::zbus::Result<ModeVariant>;

    #[zbus(name = "Mode", property)]
    fn set_mode(&self, value: ModeVariant) -> ::zbus::Result<()>;


    #[zbus(name = "History", property)]
    fn history(&self) -> ::zbus::Result<HistoryVariant>;

    #[zbus(name = "History", property)]
    fn set_history(&self, value: HistoryVariant) -> ::zbus::Result<()>;



    #[zbus(name = "Computed", signal)]
    fn computed(&self, quotient: f64) -> ::zbus::Result<()>;

}
/// Static dispatch only, so `async fn` in this generated trait is fine.
#[allow(async_fn_in_trait)]
pub trait CalculatorProxyExt {
    /// Fetch all properties in a single round trip.
    async fn properties(&self) -> ::zbus::Result<CalculatorProperties>;
}

impl CalculatorProxyExt for CalculatorProxyProxy<'_> {
    async fn properties(&self) -> ::zbus::Result<CalculatorProperties> {
        let inner = self.inner();
        let map = ::zbus::fdo::PropertiesProxy::builder(inner.connection())
            .destination(inner.destination().to_owned())?
            .path(inner.path().to_owned())?
            .build()
            .await?
            .get_all(inner.interface().clone())
            .await?;
        CalculatorProperties::try_from(map).map_err(::zbus::Error::from)
    }
}

pub struct CalculatorServer;
// Async server for `com.example.Calculator`.
#[::zbus::interface(name = "com.example.Calculator")]
impl CalculatorServer {

    #[zbus(name = "Add")]
    async fn add(&self, _a: i32, _b: i32) -> ::zbus::fdo::Result<i32> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }

    #[zbus(name = "Divide")]
    async fn divide(&self, _a: f64, _b: f64) -> ::zbus::fdo::Result<f64> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }



    #[zbus(name = "Precision", property)]
    async fn precision(&self) -> ::zbus::fdo::Result<u32> {
        Err(::zbus::fdo::Error::UnknownProperty("Precision".into()))
    }

    #[zbus(name = "MACAddress", property)]
    async fn mac_address(&self) -> ::zbus::fdo::Result<::std::string::String> {
        Err(::zbus::fdo::Error::UnknownProperty("MACAddress".into()))
    }

    #[zbus(name = "Mode", property)]
    async fn mode(&self) -> ::zbus::fdo::Result<ModeVariant> {
        Err(::zbus::fdo::Error::UnknownProperty("Mode".into()))
    }

    #[zbus(name = "History", property)]
    async fn history(&self) -> ::zbus::fdo::Result<HistoryVariant> {
        Err(::zbus::fdo::Error::UnknownProperty("History".into()))
    }


    #[zbus(name = "Precision", property)]
    async fn set_precision(&self, _value: u32) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "MACAddress", property)]
    async fn set_mac_address(&self, _value: ::std::string::String) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "Mode", property)]
    async fn set_mode(&self, _value: ModeVariant) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "History", property)]
    async fn set_history(&self, _value: HistoryVariant) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }


    #[zbus(name = "Computed", signal)]
    async fn computed(emitter: &::zbus::object_server::SignalEmitter<'_>, quotient: f64) -> ::zbus::Result<()>;

}
