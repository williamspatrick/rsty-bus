#[derive(Debug, Clone, PartialEq)]
pub enum {{ name }} {
{% for c in cases %}
    {{ c.case }}({{ c.ty }}),
{% endfor %}
}

impl ::zbus::Type for {{ name }} {
    const SIGNATURE: &'static ::zbus::Signature = &::zbus::Signature::Variant;
}

impl ::std::convert::From<{{ name }}> for ::zbus::OwnedVariant {
    fn from(v: {{ name }}) -> Self {
        match v {
{% for c in cases %}
            {{ name }}::{{ c.case }}(x) => Self::try_from(::zbus::Variant::from(x)).expect("variant member converts"),
{% endfor %}
        }
    }
}

impl<'a> ::std::convert::From<{{ name }}> for ::zbus::Variant<'a> {
    fn from(v: {{ name }}) -> Self {
        match v {
{% for c in cases %}
            {{ name }}::{{ c.case }}(x) => Self::from(x),
{% endfor %}
        }
    }
}

impl ::serde::Serialize for {{ name }} {
    fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::std::result::Result<S::Ok, S::Error> {
        <::zbus::OwnedVariant as ::serde::Serialize>::serialize(&::zbus::OwnedVariant::from(self.clone()), s)
    }
}

impl<'de> ::serde::Deserialize<'de> for {{ name }} {
    fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::std::result::Result<Self, D::Error> {
        let v = <::zbus::OwnedVariant as ::serde::Deserialize>::deserialize(d)?;
        <Self as ::std::convert::TryFrom<::zbus::OwnedVariant>>::try_from(v).map_err(::serde::de::Error::custom)
    }
}

impl ::std::convert::TryFrom<::zbus::OwnedVariant> for {{ name }} {
    type Error = ::zbus::Error;
    fn try_from(v: ::zbus::OwnedVariant) -> ::std::result::Result<Self, ::zbus::Error> {
{% for c in closed %}
        if let ::std::result::Result::Ok(x) = <{{ c.ty }} as ::std::convert::TryFrom<::zbus::OwnedVariant>>::try_from(v.clone()) { return ::std::result::Result::Ok({{ name }}::{{ c.case }}(x)); }
{% endfor %}
{% if has_open %}
        ::std::result::Result::Ok({{ name }}::{{ open_case }}(v))
{% else %}
        ::std::result::Result::Err(::zbus::Error::IncorrectType)
{% endif %}
    }
}

impl<'a> ::std::convert::TryFrom<::zbus::Variant<'a>> for {{ name }} {
    type Error = ::zbus::Error;
    fn try_from(v: ::zbus::Variant<'a>) -> ::std::result::Result<Self, ::zbus::Error> {
{% for c in closed %}
        if let ::std::result::Result::Ok(x) = <{{ c.ty }} as ::std::convert::TryFrom<::zbus::Variant<'_>>>::try_from(v.clone()) { return ::std::result::Result::Ok({{ name }}::{{ c.case }}(x)); }
{% endfor %}
{% if has_open %}
        ::std::result::Result::Ok({{ name }}::{{ open_case }}(::zbus::OwnedVariant::try_from(v)?))
{% else %}
        ::std::result::Result::Err(::zbus::Error::IncorrectType)
{% endif %}
    }
}
