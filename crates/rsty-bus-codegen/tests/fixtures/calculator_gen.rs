//! Common types for `com.example.Calculator`.
pub const INTERFACE_NAME: &str = "com.example.Calculator";

pub const DEFAULT_PRECISION: u32 = 2;


// Async proxy for `com.example.Calculator`.
#[::zbus::proxy(interface = "com.example.Calculator", assume_defaults = true)]
pub trait CalculatorProxy {

    #[zbus(name = "Add")]
    fn add(&self, a: i32, b: i32) -> ::zbus::Result<i32>;

    #[zbus(name = "Divide")]
    fn divide(&self, a: f64, b: f64) -> ::zbus::Result<f64>;


    #[zbus(name = "Precision", property)]
    fn precision(&self) -> ::zbus::Result<u32>;

    #[zbus(name = "Precision", property)]
    fn set_precision(&self, value: u32) -> ::zbus::Result<()>;


    #[zbus(name = "MACAddress", property)]
    fn mac_address(&self) -> ::zbus::Result<::std::string::String>;

    #[zbus(name = "MACAddress", property)]
    fn set_mac_address(&self, value: ::std::string::String) -> ::zbus::Result<()>;



    #[zbus(name = "Computed", signal)]
    fn computed(&self, quotient: f64) -> ::zbus::Result<()>;

}

pub struct CalculatorServer;
// Async server for `com.example.Calculator`.
#[::zbus::interface(name = "com.example.Calculator")]
impl CalculatorServer {

    #[zbus(name = "Add")]
    async fn add(&self, _a: i32, _b: i32) -> ::zbus::fdo::Result<i32> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }

    #[zbus(name = "Divide")]
    async fn divide(&self, _a: f64, _b: f64) -> ::zbus::fdo::Result<f64> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }


    #[zbus(name = "Precision", property)]
    async fn precision(&self) -> ::zbus::fdo::Result<u32> {
        Err(::zbus::fdo::Error::UnknownProperty("Precision".into()))
    }

    #[zbus(name = "MACAddress", property)]
    async fn mac_address(&self) -> ::zbus::fdo::Result<::std::string::String> {
        Err(::zbus::fdo::Error::UnknownProperty("MACAddress".into()))
    }


    #[zbus(name = "Precision", property)]
    async fn set_precision(&self, _value: u32) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }

    #[zbus(name = "MACAddress", property)]
    async fn set_mac_address(&self, _value: ::std::string::String) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }


    #[zbus(name = "Computed", signal)]
    async fn computed(emitter: &::zbus::object_server::SignalEmitter<'_>, quotient: f64) -> ::zbus::Result<()>;

}
