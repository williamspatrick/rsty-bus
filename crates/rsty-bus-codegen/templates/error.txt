// {{ kind }} for `{{ dotted }}`.
#[derive(Debug, ::zbus::DBusError)]
#[zbus(prefix = "{{ prefix }}")]
pub enum {{ type_name }} {
{% for e in errors %}
    #[zbus(name = "{{ e.name }}")]
    {{ e.variant }}(::std::string::String),
{% endfor %}
}

