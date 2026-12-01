// Async proxy for `{{ dotted }}`.
#[::zbus::proxy(interface = "{{ dotted }}", assume_defaults = true)]
pub trait {{ trait_name }} {
{% for m in methods %}
    #[zbus(name = "{{ m.dbus_name }}"{% if m.no_reply %}, no_reply{% endif %})]
    fn {{ m.name }}(&self{% for p in m.params %}, {{ p.name }}: {{ p.ty }}{% endfor %}) -> ::zbus::Result<{{ m.ret }}>;
{% endfor %}
{% for p in props %}
    #[zbus(name = "{{ p.dbus_name }}", property{{ p.emits }})]
    fn {{ p.name }}(&self) -> ::zbus::Result<{{ p.ty }}>;
{% if p.setter %}
    #[zbus(name = "{{ p.dbus_name }}", property)]
    fn set_{{ p.name }}(&self, value: {{ p.ty }}) -> ::zbus::Result<()>;
{% endif %}
{% endfor %}
{% for s in signals %}
    #[zbus(name = "{{ s.dbus_name }}", signal)]
    fn {{ s.name }}(&self{% for p in s.params %}, {{ p.name }}: {{ p.ty }}{% endfor %}) -> ::zbus::Result<()>;
{% endfor %}
}

