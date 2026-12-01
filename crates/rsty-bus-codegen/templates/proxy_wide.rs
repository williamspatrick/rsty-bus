// Wide methods bypass the `#[proxy]` macro, which packs call arguments
// into a tuple (limited to {{ max_arity }}-element tuples), and pass a
// named argument struct instead.
impl {{ proxy_struct }}<'_> {
{% for m in methods %}
    /// Wide methods bypass the tuple limit by passing a named argument struct.
    #[allow(clippy::too_many_arguments)]
    pub async fn {{ m.name }}(&self{% for p in m.params %}, {{ p.name }}: {{ p.ty }}{% endfor %}) -> ::zbus::Result<{{ m.ret }}> {
        let args = {{ m.struct_name }} {
{% for p in m.params %}
            {{ p.name }},
{% endfor %}
        };
        self.inner().call("{{ m.dbus_name }}", &args).await
    }
{% endfor %}
}

