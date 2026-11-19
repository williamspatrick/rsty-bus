//! End-to-end test for generated Calculator bindings.
//!
//! The server runs on one thread and the client on another, connected
//! peer-to-peer over a Unix socket pair, so no message bus is needed.

use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use futures_lite::StreamExt;

#[rustfmt::skip]
#[path = "fixtures/calculator_gen.rs"]
mod calculator;

use calculator::{
    CalculatorProperties, CalculatorProxyExt, CalculatorProxyProxy, CalculatorServer,
};

/// The checked-in bindings must match fresh generator output.
#[test]
fn generated_matches_fixture() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let (_, iface) =
        rsty_bus_codegen::yaml::load_interface(&root, "com.example.Calculator").unwrap();
    let expected = std::fs::read_to_string(root.join("calculator_gen.rs")).unwrap();
    let mut actual = String::new();
    actual.push_str(
        &rsty_bus_codegen::gen_common::render_common("com.example.Calculator", &iface).unwrap(),
    );
    actual.push('\n');
    actual.push_str(
        &rsty_bus_codegen::gen_proxy::render_proxy("com.example.Calculator", &iface).unwrap(),
    );
    actual.push('\n');
    actual.push_str("pub struct CalculatorServer;\n");
    actual.push_str(
        &rsty_bus_codegen::gen_server::render_server(
            "com.example.Calculator",
            &iface,
            "CalculatorServer",
        )
        .unwrap(),
    );
    assert_eq!(actual, expected);
}

struct Calculator {
    precision: Mutex<u32>,
    mac: Mutex<String>,
}

#[zbus::interface(name = "com.example.Calculator")]
impl Calculator {
    async fn add(&self, a: i32, b: i32) -> zbus::fdo::Result<i32> {
        Ok(a + b)
    }

    async fn divide(
        &self,
        #[zbus(signal_emitter)] emitter: zbus::object_server::SignalEmitter<'_>,
        a: f64,
        b: f64,
    ) -> zbus::fdo::Result<f64> {
        if b == 0.0 {
            return Err(zbus::fdo::Error::InvalidArgs("division by zero".into()));
        }
        let quotient = a / b;
        emitter.computed(quotient).await?;
        Ok(quotient)
    }

    #[zbus(property)]
    async fn precision(&self) -> zbus::fdo::Result<u32> {
        Ok(*self.precision.lock().unwrap())
    }

    #[zbus(property)]
    async fn set_precision(&self, value: u32) -> zbus::fdo::Result<()> {
        *self.precision.lock().unwrap() = value;
        Ok(())
    }

    #[zbus(name = "MACAddress", property)]
    async fn mac_address(&self) -> zbus::fdo::Result<String> {
        Ok(self.mac.lock().unwrap().clone())
    }

    #[zbus(name = "MACAddress", property)]
    async fn set_mac_address(&self, value: String) -> zbus::fdo::Result<()> {
        *self.mac.lock().unwrap() = value;
        Ok(())
    }

    #[zbus(name = "Mode", property)]
    async fn mode(&self) -> zbus::fdo::Result<calculator::ModeVariant> {
        Ok(calculator::ModeVariant::Rounding(calculator::Rounding::Up))
    }

    #[zbus(name = "History", property)]
    async fn history(&self) -> zbus::fdo::Result<calculator::HistoryVariant> {
        Ok(calculator::HistoryVariant::Set0(vec![
            calculator::Rounding::Down,
        ]))
    }

    #[zbus(signal)]
    async fn computed(
        emitter: &zbus::object_server::SignalEmitter<'_>,
        quotient: f64,
    ) -> zbus::Result<()>;
}

fn spawn<F, T>(f: F) -> std::thread::JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    std::thread::spawn(f)
}

#[test]
fn calculator_e2e() {
    assert_eq!(calculator::INTERFACE_NAME, "com.example.Calculator");
    assert_eq!(calculator::DEFAULT_PRECISION, 2);

    let (p0, p1) = std::os::unix::net::UnixStream::pair().unwrap();
    p0.set_nonblocking(true).unwrap();
    p1.set_nonblocking(true).unwrap();
    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();

    // Server thread: real implementation plus the generated defaults.
    let server = spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async move {
                let p0 = tokio::net::UnixStream::from_std(p0).unwrap();
                let guid = zbus::Guid::generate();
                let conn = zbus::connection::Builder::unix_stream(p0)
                    .server(guid)
                    .unwrap()
                    .p2p()
                    .serve_at(
                        "/com/example/Calculator",
                        Calculator {
                            precision: Mutex::new(calculator::DEFAULT_PRECISION),
                            mac: Mutex::new("00:11:22:33:44:55".to_string()),
                        },
                    )
                    .unwrap()
                    .serve_at("/com/example/CalculatorDefaults", CalculatorServer)
                    .unwrap()
                    .build()
                    .await
                    .unwrap();
                ready_tx.send(()).unwrap();
                // Stay alive, dispatching, until the client is done.
                let _ = shutdown_rx.await;
                drop(conn);
            })
    });

    // Client thread: drive the generated proxy.
    let client = spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async move {
                let p1 = tokio::net::UnixStream::from_std(p1).unwrap();
                let conn = zbus::connection::Builder::unix_stream(p1)
                    .p2p()
                    .build()
                    .await
                    .unwrap();
                ready_rx.recv().unwrap();

                let proxy = CalculatorProxyProxy::builder(&conn)
                    .destination("com.example.Calculator")
                    .unwrap()
                    .path("/com/example/Calculator")
                    .unwrap()
                    .build()
                    .await
                    .unwrap();

                assert_eq!(proxy.add(2, 3).await.unwrap(), 5);

                let mut computed = proxy.receive_computed().await.unwrap();
                let quotient = proxy.divide(7.0, 2.0).await.unwrap();
                assert!((quotient - 3.5).abs() < 1e-9);
                let signal = tokio::time::timeout(Duration::from_secs(5), computed.next())
                    .await
                    .expect("signal timed out")
                    .expect("signal stream ended");
                assert!((signal.args().unwrap().quotient() - 3.5).abs() < 1e-9);

                assert!(proxy.divide(1.0, 0.0).await.is_err());

                assert_eq!(proxy.precision().await.unwrap(), 2);
                proxy.set_precision(4).await.unwrap();
                assert_eq!(proxy.precision().await.unwrap(), 4);

                // Acronym member keeps its exact D-Bus name on the wire.
                assert_eq!(proxy.mac_address().await.unwrap(), "00:11:22:33:44:55");
                let xml = zbus::fdo::IntrospectableProxy::builder(&conn)
                    .destination("com.example.Calculator")
                    .unwrap()
                    .path("/com/example/Calculator")
                    .unwrap()
                    .build()
                    .await
                    .unwrap()
                    .introspect()
                    .await
                    .unwrap();
                assert!(xml.contains("name=\"MACAddress\""));
                assert!(!xml.contains("MacAddress"));

                // One-shot properties fetch instead of N round trips.
                let all: CalculatorProperties = proxy.properties().await.unwrap();
                assert_eq!(all.precision, 4);
                assert_eq!(all.mac_address, "00:11:22:33:44:55");

                // Closed variant enums round-trip over the wire.
                match proxy.mode().await.unwrap() {
                    calculator::ModeVariant::Rounding(r) => {
                        assert_eq!(r, calculator::Rounding::Up)
                    }
                    other => panic!("unexpected mode: {other:?}"),
                }
                match proxy.history().await.unwrap() {
                    calculator::HistoryVariant::Set0(v) => {
                        assert_eq!(v, vec![calculator::Rounding::Down])
                    }
                    other => panic!("unexpected history: {other:?}"),
                }

                // The generated server defaults return errors.
                let defaults = CalculatorProxyProxy::builder(&conn)
                    .destination("com.example.Calculator")
                    .unwrap()
                    .path("/com/example/CalculatorDefaults")
                    .unwrap()
                    .build()
                    .await
                    .unwrap();
                let err = defaults.add(1, 1).await.unwrap_err();
                assert!(err.to_string().contains("NotSupported"));

                shutdown_tx.send(()).unwrap();
            })
    });

    server.join().unwrap();
    client.join().unwrap();
}
