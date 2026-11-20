//! Two generated interfaces served on one object path.
//!
//! Mirrors sdbusplus `test_aserver_multiple_interfaces`: dispatch must reach
//! the right interface, and introspection must list both. Uses the checked-in
//! Calculator and AllTypes bindings; no bus needed (p2p Unix socket pair).

#[rustfmt::skip]
#[allow(dead_code)]
#[path = "fixtures/calculator_gen.rs"]
mod calculator;

#[rustfmt::skip]
#[allow(dead_code)]
#[path = "fixtures/alltypes_gen.rs"]
mod alltypes;

use calculator::CalculatorServer;

#[test]
fn multiple_interfaces_one_path() {
    let (p0, p1) = std::os::unix::net::UnixStream::pair().unwrap();
    p0.set_nonblocking(true).unwrap();
    p1.set_nonblocking(true).unwrap();
    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();

    let server = std::thread::spawn(move || {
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
                    .serve_at("/multi", CalculatorServer)
                    .unwrap()
                    .serve_at("/multi", alltypes::AllTypesServer)
                    .unwrap()
                    .build()
                    .await
                    .unwrap();
                ready_tx.send(()).unwrap();
                let _ = shutdown_rx.await;
                drop(conn);
            })
    });

    let client = std::thread::spawn(move || {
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

                // Introspection lists both interfaces on the one path.
                let xml = zbus::fdo::IntrospectableProxy::builder(&conn)
                    .destination("com.example.Calculator")
                    .unwrap()
                    .path("/multi")
                    .unwrap()
                    .build()
                    .await
                    .unwrap()
                    .introspect()
                    .await
                    .unwrap();
                // Introspection lists both interfaces on the one path,
                // with their generated member names.
                assert!(xml.contains("name=\"com.example.Calculator\""));
                assert!(xml.contains("name=\"com.example.AllTypes\""));
                assert!(xml.contains("name=\"Add\""));
                assert!(xml.contains("name=\"Precision\""));
                assert!(xml.contains("name=\"Lookup\""));
                assert!(xml.contains("name=\"MACAddress\""));
                assert!(!xml.contains("MacAddress"));

                // Dispatch reaches the right generated default on each iface.
                let calc = calculator::CalculatorProxyProxy::builder(&conn)
                    .destination("com.example.Calculator")
                    .unwrap()
                    .path("/multi")
                    .unwrap()
                    .build()
                    .await
                    .unwrap();
                let err = calc.add(1, 2).await.unwrap_err();
                assert!(err.to_string().contains("NotSupported"));

                let types = alltypes::AllTypesProxyProxy::builder(&conn)
                    .destination("com.example.AllTypes")
                    .unwrap()
                    .path("/multi")
                    .unwrap()
                    .build()
                    .await
                    .unwrap();
                let err = types.counter().await.unwrap_err();
                assert!(err.to_string().contains("UnknownProperty"));
                let err = types
                    .transform((String::new(), 0), vec![])
                    .await
                    .unwrap_err();
                assert!(err.to_string().contains("NotSupported"));

                // Wide method: 17 args bypass tuple packing on the wire.
                // The default body rejects *after* decoding, proving the
                // Structure round-tripped intact.
                let err = types
                    .wide_sum(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16)
                    .await
                    .unwrap_err();
                assert!(err.to_string().contains("NotSupported"));

                shutdown_tx.send(()).unwrap();
            })
    });

    server.join().unwrap();
    client.join().unwrap();
}
