/// Named argument struct for a wide method: too many parameters for a tuple.
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize, ::zbus::Type)]
pub struct {{ name }} {
{% for f in fields %}
    pub {{ f.rust_name }}: {{ f.ty }},
{% endfor %}
}
