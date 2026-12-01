// Async server for `{{ dotted }}`.
#[::zbus::interface(name = "{{ dotted }}")]
impl {{ struct_name }} {
{% for m in methods %}
    #[zbus(name = "{{ m.dbus_name }}"{% if m.has_out %}, out_args("{{ m.out_args_joined }}"){% endif %})]
    async fn {{ m.name }}(&self{% for p in m.params %}, _{{ p.name }}: {{ p.ty }}{% endfor %}) -> ::zbus::fdo::Result<{{ m.ret }}> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }
{% endfor %}
{% for m in wide_methods %}
    #[zbus(name = "{{ m.dbus_name }}")]
    async fn {{ m.name }}(&self, _args: {{ m.struct_name }}) -> ::zbus::fdo::Result<{{ m.ret }}> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }
{% endfor %}
{% for p in getters %}
    #[zbus(name = "{{ p.dbus_name }}", property{{ p.emits }})]
    async fn {{ p.name }}(&self) -> ::zbus::fdo::Result<{{ p.ty }}> {
        Err(::zbus::fdo::Error::UnknownProperty("{{ p.dbus_name }}".into()))
    }
{% endfor %}
{% for p in setters %}
    #[zbus(name = "{{ p.dbus_name }}", property)]
    async fn set_{{ p.name }}(&self, _value: {{ p.ty }}) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }
{% endfor %}
{% for s in signals %}
    #[zbus(name = "{{ s.dbus_name }}", signal)]
    async fn {{ s.name }}(emitter: &::zbus::object_server::SignalEmitter<'_>{% for p in s.params %}, {{ p.name }}: {{ p.ty }}{% endfor %}) -> ::zbus::Result<()>;
{% endfor %}
}

