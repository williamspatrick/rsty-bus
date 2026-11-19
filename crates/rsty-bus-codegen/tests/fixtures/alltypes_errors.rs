// Errors for `com.example.AllTypes`.
#[derive(Debug, ::zbus::DBusError)]
#[zbus(prefix = "com.example.AllTypes.Error")]
pub enum Errors {

    #[zbus(name = "InvalidArgument")]
    InvalidArgument(::std::string::String),

    #[zbus(name = "TooBig")]
    TooBig(::std::string::String),

}
