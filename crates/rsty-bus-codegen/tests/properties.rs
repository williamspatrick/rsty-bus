//! Live one-shot `properties()` test against a hand-written server.
//!
//! The generated `AllTypesProxyExt::properties` must fetch every property in
//! a single round trip and map the result into `AllTypesProperties`.
//! Transport is a bus-less p2p Unix socket pair; no daemon needed.

#[rustfmt::skip]
#[allow(dead_code)]
#[path = "fixtures/alltypes_gen.rs"]
mod alltypes;

use alltypes::{AllTypesProperties, AllTypesProxyExt, AllTypesProxyProxy};

struct LiveAllTypes {
    pinged: std::sync::Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
}

#[zbus::interface(name = "com.example.AllTypes")]
impl LiveAllTypes {
    async fn transform(
        &self,
        _pair: (String, u32),
        _opts: Vec<String>,
    ) -> zbus::fdo::Result<(std::collections::HashMap<String, u64>, bool)> {
        Err(zbus::fdo::Error::NotSupported("unimplemented".into()))
    }

    async fn ping(&self) -> zbus::fdo::Result<()> {
        if let Some(tx) = self.pinged.lock().unwrap().take() {
            let _ = tx.send(());
        }
        Ok(())
    }

    #[zbus(name = "WideSum")]
    async fn wide_sum(&self, args: alltypes::WideSumArgs) -> zbus::fdo::Result<u64> {
        Ok([
            args.v00, args.v01, args.v02, args.v03, args.v04, args.v05, args.v06, args.v07,
            args.v08, args.v09, args.v10, args.v11, args.v12, args.v13, args.v14, args.v15,
            args.v16,
        ]
        .iter()
        .map(|&v| v as u64)
        .sum())
    }

    #[zbus(property)]
    async fn flag(&self) -> zbus::fdo::Result<bool> {
        Ok(true)
    }
    #[zbus(property)]
    async fn counter(&self) -> zbus::fdo::Result<u32> {
        Ok(42)
    }
    #[zbus(property)]
    async fn big(&self) -> zbus::fdo::Result<u64> {
        Ok(u64::MAX)
    }
    #[zbus(property)]
    async fn small(&self) -> zbus::fdo::Result<i16> {
        Ok(-7)
    }
    #[zbus(property)]
    async fn floor(&self) -> zbus::fdo::Result<i32> {
        Ok(i32::MIN)
    }
    #[zbus(property)]
    async fn ratio(&self) -> zbus::fdo::Result<f64> {
        Ok(0.5)
    }
    #[zbus(property)]
    async fn limit(&self) -> zbus::fdo::Result<f64> {
        Ok(f64::INFINITY)
    }
    #[zbus(property)]
    async fn label(&self) -> zbus::fdo::Result<String> {
        Ok("hi".to_string())
    }
    #[zbus(property)]
    async fn path(&self) -> zbus::fdo::Result<zbus::zvariant::OwnedObjectPath> {
        Ok(zbus::zvariant::OwnedObjectPath::try_from(alltypes::PATH_NAMESPACE_PATH).unwrap())
    }
    #[zbus(property)]
    async fn sig(&self) -> zbus::fdo::Result<zbus::zvariant::Signature> {
        Ok(zbus::zvariant::Signature::try_from("a{sv}").unwrap())
    }
    #[zbus(property)]
    async fn numbers(&self) -> zbus::fdo::Result<Vec<u32>> {
        Ok(vec![1, 2])
    }
    #[zbus(property)]
    async fn unique(&self) -> zbus::fdo::Result<Vec<String>> {
        Ok(vec!["a".to_string()])
    }
    #[zbus(property)]
    async fn lookup(&self) -> zbus::fdo::Result<std::collections::HashMap<String, u64>> {
        Ok(std::collections::HashMap::from([("k".to_string(), 1u64)]))
    }
    #[zbus(property)]
    async fn pair(&self) -> zbus::fdo::Result<(i32, String)> {
        Ok((7, "seven".to_string()))
    }
    #[zbus(property)]
    async fn choice(&self) -> zbus::fdo::Result<alltypes::ChoiceVariant> {
        Ok(alltypes::ChoiceVariant::Boolean(true))
    }
    #[zbus(property)]
    async fn mode(&self) -> zbus::fdo::Result<alltypes::ModeVariant> {
        Ok(alltypes::ModeVariant::Kind(alltypes::Kind::Fixed))
    }
    #[zbus(property)]
    async fn pick(&self) -> zbus::fdo::Result<alltypes::PickVariant> {
        Ok(alltypes::PickVariant::Set0(vec![alltypes::Kind::Variable]))
    }
    #[zbus(property)]
    async fn kind_prop(&self) -> zbus::fdo::Result<alltypes::Kind> {
        Ok(alltypes::Kind::Variable)
    }
    #[zbus(property)]
    async fn read_only_prop(&self) -> zbus::fdo::Result<u32> {
        Ok(1)
    }
    #[zbus(property)]
    async fn const_prop(&self) -> zbus::fdo::Result<String> {
        Ok("c".to_string())
    }
    #[zbus(property)]
    async fn stale_prop(&self) -> zbus::fdo::Result<u32> {
        Ok(2)
    }
    #[zbus(signal)]
    async fn changed(
        _emitter: &zbus::object_server::SignalEmitter<'_>,
        _new_value: u32,
        _label: String,
    ) -> zbus::Result<()>;
}

#[test]
fn properties_single_round_trip() {
    let (p0, p1) = std::os::unix::net::UnixStream::pair().unwrap();
    p0.set_nonblocking(true).unwrap();
    p1.set_nonblocking(true).unwrap();
    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let (pinged_tx, pinged_rx) = tokio::sync::oneshot::channel::<()>();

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
                    .serve_at(
                        alltypes::PATH_NAMESPACE_PATH,
                        LiveAllTypes {
                            pinged: std::sync::Mutex::new(Some(pinged_tx)),
                        },
                    )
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

                let proxy = AllTypesProxyProxy::builder(&conn)
                    .destination(alltypes::SERVICE_NAME)
                    .unwrap()
                    .path(alltypes::PATH_NAMESPACE_PATH)
                    .unwrap()
                    .build()
                    .await
                    .unwrap();
                let props: AllTypesProperties = proxy.properties().await.unwrap();
                assert!(props.flag);
                assert_eq!(props.counter, 42);
                assert_eq!(props.big, u64::MAX);
                assert_eq!(props.small, -7);
                assert_eq!(props.floor, i32::MIN);
                assert_eq!(props.ratio, 0.5);
                assert_eq!(props.limit, f64::INFINITY);
                assert_eq!(props.label, "hi");
                assert_eq!(props.path.as_str(), alltypes::PATH_NAMESPACE_PATH);
                assert_eq!(props.sig.to_string(), "a{sv}");
                assert_eq!(props.numbers, vec![1u32, 2u32]);
                assert_eq!(props.unique, vec!["a".to_string()]);
                assert_eq!(props.lookup.get("k"), Some(&1u64));
                assert_eq!(props.pair, (7i32, "seven".to_string()));
                assert_eq!(props.choice, alltypes::ChoiceVariant::Boolean(true));
                assert_eq!(
                    props.mode,
                    alltypes::ModeVariant::Kind(alltypes::Kind::Fixed)
                );
                assert_eq!(
                    props.pick,
                    alltypes::PickVariant::Set0(vec![alltypes::Kind::Variable])
                );
                assert_eq!(props.kind_prop, alltypes::Kind::Variable);
                assert_eq!(props.read_only_prop, 1);
                assert_eq!(props.const_prop, "c");
                assert_eq!(props.stale_prop, 2);

                // No-reply method: fire and forget; the server side
                // signals actual execution through the channel.
                proxy.ping().await.unwrap();
                tokio::time::timeout(std::time::Duration::from_secs(5), pinged_rx)
                    .await
                    .expect("ping was not dispatched")
                    .unwrap();

                // Wide method: 17 params bypass tuple packing.
                let total = proxy
                    .wide_sum(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16)
                    .await
                    .unwrap();
                assert_eq!(total, (0u32..17).map(u64::from).sum::<u64>());

                shutdown_tx.send(()).unwrap();
            })
    });

    server.join().unwrap();
    client.join().unwrap();
}
