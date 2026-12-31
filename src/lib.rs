//! Read public Kosovo storefronts without credentials.
mod parse;
pub mod stores;
use anyhow::{Context, Result, ensure};
pub use parse::parse;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::{io::Read, time::Duration};
use stores::{Adapter, Store};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Offer {
    pub store: String,
    pub title: String,
    pub price_cents: u64,
    pub reference_cents: Option<u64>,
    pub available: Option<bool>,
    pub url: String,
}

pub fn client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent(concat!("kosovo-electronics/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(18))
        .gzip(true)
        .build()?)
}

/// Retrieves one page or one set of suggestions per query.
pub fn search(client: &Client, store: &Store, query: &str) -> Result<Vec<Offer>> {
    ensure!(
        store.adapter != Adapter::Link,
        "manual search only: {}",
        store.url(query, false)
    );
    ensure!(!query.trim().is_empty(), "empty query");
    let response = client
        .get(store.url(query, true))
        .send()?
        .error_for_status()?;
    let mut body = String::new();
    const MAX: u64 = 8 * 1024 * 1024;
    response
        .take(MAX + 1)
        .read_to_string(&mut body)
        .context("reading storefront")?;
    ensure!(body.len() as u64 <= MAX, "response exceeds 8 MiB");
    parse(store, &body)
}
