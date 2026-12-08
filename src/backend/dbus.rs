//! Atalhos de D-Bus usados pelos módulos do backend.

use std::collections::HashMap;

use zbus::proxy::{Builder, CacheProperties};
use zbus::{Connection, OwnedObjectPath, OwnedVariant, Proxy};

pub const NM: &str = "org.freedesktop.NetworkManager";
pub const NM_PATH: &str = "/org/freedesktop/NetworkManager";
pub const NM_SETTINGS_PATH: &str = "/org/freedesktop/NetworkManager/Settings";

pub async fn proxy<'a>(c: &Connection, dest: &'a str, path: &'a str, iface: &'a str) -> zbus::Result<Proxy<'a>> {
    Builder::<Proxy>::new(c)
        .destination(dest)
        .path(path)
        .interface(iface)
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

/// Igual a `proxy`, para um objeto cujo caminho veio de outra chamada.
pub async fn proxy_at(c: &Connection, dest: &'static str, path: OwnedObjectPath, iface: &'static str) -> zbus::Result<Proxy<'static>> {
    Builder::<Proxy>::new(c)
        .destination(dest)
        .path(path)
        .interface(iface)
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

pub type Properties =HashMap<String, OwnedVariant>;
pub type Managed = HashMap<OwnedObjectPath, HashMap<String, Properties>>;
/// `a{sa{sv}}`, as configurações de uma conexão do NetworkManager.
pub type ConnectionSettings = HashMap<String, Properties>;

pub async fn managed(c: &Connection, dest: &str, path: &str) -> zbus::Result<Managed> {
    proxy(c, dest, path, "org.freedesktop.DBus.ObjectManager").await?.call("GetManagedObjects", &()).await
}

pub fn prop<T: TryFrom<OwnedVariant>>(m: &Properties, k: &str) -> Option<T> {
    m.get(k).and_then(|v| T::try_from(v.clone()).ok())
}

pub fn root_path() -> OwnedObjectPath {
    OwnedObjectPath::try_from("/").expect("\"/\" é um caminho válido")
}

pub fn failure(message: &str) -> zbus::Error {
    zbus::Error::Failure(message.into())
}
