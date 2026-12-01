#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum {{ ty }} {
{% for v in values %}
    {{ v.camel }},
{% endfor %}
}

impl {{ ty }} {
    pub fn as_str(self) -> &'static str {
        match self {
{% for v in values %}
            Self::{{ v.camel }} => "{{ iface }}.{{ enum_name }}.{{ v.name }}",
{% endfor %}
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
{% for v in values %}
            "{{ iface }}.{{ enum_name }}.{{ v.name }}" => Some(Self::{{ v.camel }}),
{% endfor %}
            _ => None,
        }
    }
}

impl ::zbus::Type for {{ ty }} {
    const SIGNATURE: &'static ::zbus::Signature = &::zbus::Signature::Str;
}

impl ::zbus::Basic for {{ ty }} {
    const SIGNATURE_CHAR: char = 's';
    const SIGNATURE_STR: &'static str = "s";
}

impl<'a> ::std::convert::TryFrom<::zbus::Variant<'a>> for {{ ty }} {
    type Error = ::zbus::Error;
    fn try_from(v: ::zbus::Variant<'a>) -> ::std::result::Result<Self, ::zbus::Error> {
        match v {
            ::zbus::Variant::Str(s) => Self::from_str(&s).ok_or(::zbus::Error::IncorrectType),
            _ => Err(::zbus::Error::IncorrectType),
        }
    }
}

impl ::std::convert::TryFrom<::zbus::OwnedVariant> for {{ ty }} {
    type Error = ::zbus::Error;
    fn try_from(v: ::zbus::OwnedVariant) -> ::std::result::Result<Self, ::zbus::Error> {
        let ve: ::zbus::Variant<'_> = v.into();
        <Self as ::std::convert::TryFrom<::zbus::Variant<'_>>>::try_from(ve)
    }
}

impl<'a> ::std::convert::From<{{ ty }}> for ::zbus::Variant<'a> {
    fn from(v: {{ ty }}) -> Self {
        Self::from(v.as_str().to_owned())
    }
}

impl ::std::convert::From<{{ ty }}> for ::zbus::OwnedVariant {
    fn from(v: {{ ty }}) -> Self {
        Self::try_from(::zbus::Variant::from(v)).expect("string converts")
    }
}

impl ::serde::Serialize for {{ ty }} {
    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> ::serde::Deserialize<'de> for {{ ty }} {
    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {
        let s = <::std::string::String as ::serde::Deserialize>::deserialize(d)?;
        Self::from_str(&s).ok_or_else(|| ::serde::de::Error::custom("invalid enum string"))
    }
}
