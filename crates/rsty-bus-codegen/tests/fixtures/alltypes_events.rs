// Events for `com.example.AllTypes`.
#[derive(Debug, ::zbus::DBusError)]
#[zbus(prefix = "com.example.AllTypes")]
pub enum Events {

    #[zbus(name = "LimitReached")]
    LimitReached(::std::string::String),

    #[zbus(name = "ThresholdCrossed")]
    ThresholdCrossed(::std::string::String),

}
