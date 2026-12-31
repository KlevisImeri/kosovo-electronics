//! Optional network smoke test. Each automated shop gets one request.
use anyhow::Result;
use kosovo_electronics::{
    client, search,
    stores::{Adapter, STORES},
};

fn main() -> Result<()> {
    let http = client()?;
    let ids: Vec<String> = std::env::args().skip(1).collect();
    for group in STORES.chunks(5) {
        std::thread::scope(|scope| {
            for store in group {
                if store.adapter == Adapter::Link
                    || (!ids.is_empty() && !ids.iter().any(|s| s == store.id))
                {
                    continue;
                }
                let http = &http;
                scope.spawn(move || {
                    let q = match store.id {
                        "75mall" => "corsair",
                        "bmobile" | "promobile" | "darty" | "techgate" => "samsung",
                        "xcomputer" => "logitech",
                        _ if store.adapter == Adapter::Shopify => "logitech",
                        _ => "hyperx",
                    };
                    match search(http, store, q) {
                        Ok(items) => {
                            println!("{} {q} {} {:?}", store.id, items.len(), items.first())
                        }
                        Err(e) => println!("{} {q} ERROR {e:#}", store.id),
                    }
                });
            }
        });
    }
    Ok(())
}
