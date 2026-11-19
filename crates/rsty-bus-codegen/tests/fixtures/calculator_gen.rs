//! Common types for `com.example.Calculator`.
pub const INTERFACE_NAME: &str = "com.example.Calculator";

pub const DEFAULT_PRECISION: u32 = 2;


// Async proxy for `com.example.Calculator`.
#[::zbus::proxy(interface = "com.example.Calculator", assume_defaults = true)]
pub trait CalculatorProxy {


    fn add(&self, a: i32, b: i32) -> ::zbus::Result<i32>;


    fn divide(&self, a: f64, b: f64) -> ::zbus::Result<f64>;


    #[zbus(property)]
    fn precision(&self) -> ::zbus::Result<u32>;

    #[zbus(property)]
    fn set_precision(&self, value: u32) -> ::zbus::Result<()>;



    #[zbus(signal)]
    fn computed(&self, quotient: f64) -> ::zbus::Result<()>;

}

pub struct CalculatorServer;
// Async server for `com.example.Calculator`.
#[::zbus::interface(name = "com.example.Calculator")]
impl CalculatorServer {

    async fn add(&self, _a: i32, _b: i32) -> ::zbus::fdo::Result<i32> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }

    async fn divide(&self, _a: f64, _b: f64) -> ::zbus::fdo::Result<f64> {
        Err(::zbus::fdo::Error::NotSupported("not implemented".into()))
    }


    #[zbus(property)]
    async fn precision(&self) -> ::zbus::fdo::Result<u32> {
        Err(::zbus::fdo::Error::UnknownProperty("Precision".into()))
    }


    #[zbus(property)]
    async fn set_precision(&self, _value: u32) -> ::zbus::fdo::Result<()> {
        Err(::zbus::fdo::Error::PropertyReadOnly("ReadOnly".into()))
    }


    #[zbus(signal)]
    async fn computed(emitter: &::zbus::object_server::SignalEmitter<'_>, quotient: f64) -> ::zbus::Result<()>;

}
