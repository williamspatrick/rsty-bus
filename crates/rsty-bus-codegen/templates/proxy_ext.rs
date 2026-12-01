/// Static dispatch only, so `async fn` in this generated trait is fine.
#[allow(async_fn_in_trait)]
pub trait {{ trait_name }} {
    /// Fetch all properties in a single round trip.
    async fn properties(&self) -> ::zbus::Result<{{ props_struct }}>;
}

impl {{ trait_name }} for {{ proxy_struct }}<'_> {
    async fn properties(&self) -> ::zbus::Result<{{ props_struct }}> {
        let inner = self.inner();
        let map = ::zbus::fdo::PropertiesProxy::builder(inner.connection())
            .destination(inner.destination().to_owned())
            .path(inner.path().to_owned())
            .build()
            .await?
            .get_all(inner.interface().clone())
            .await?;
        {{ props_struct }}::try_from(map)
    }
}

