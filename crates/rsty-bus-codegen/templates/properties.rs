#[derive(Debug, Clone, PartialEq)]
pub struct {{ name }} {
{% for f in fields %}
    pub {{ f.rust_name }}: {{ f.ty }},
{% endfor %}
}

impl ::std::convert::TryFrom<::std::collections::HashMap<::std::string::String, ::zbus::OwnedVariant>> for {{ name }} {
    type Error = ::zbus::Error;
    fn try_from(map: ::std::collections::HashMap<::std::string::String, ::zbus::OwnedVariant>) -> ::std::result::Result<Self, Self::Error> {
        Ok(Self {
{% for f in fields %}
            {{ f.rust_name }}: match map.get("{{ f.dbus_name }}") {
                Some(v) => <{{ f.ty }} as ::std::convert::TryFrom<::zbus::OwnedVariant>>::try_from(v.clone()).map_err(|e| ::zbus::Error::Failure(::std::format!("property '{{ f.dbus_name }}': {e}")))?,
                None => {{ f.missing }},
            },
{% endfor %}
        })
    }
}
