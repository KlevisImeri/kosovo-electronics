# Kosovo Electronics

Search electronics stores in Kosovo from a Rust CLI or library. Compare prices in euros, open the product pages, and keep your own record of what shops actually listed.

**[Store directory and search endpoints](STORES.md)** · 82 storefronts · 17 JSON APIs & suggestion feeds · 32 HTML searches · 33 manual & social sites

## Quick start

Install current stable Rust with Cargo. Run these commands from the repository root.

```sh
cargo run --locked -- search HS65 -s 75mall,shqipzone
cargo run --locked -- search "Cloud III" --exclude earbuds,wireless
cargo run --locked -- search "RTX 5070" --json
cargo run --locked -- links "iPhone 16" -s neptun,macinto,proit
cargo run --locked -- stores --json
```

To use the executable from any directory, run `cargo install --locked --path .` and then `kosovo-electronics search logitech`.

- **Search** sends the query to the selected stores. Omit `-s` to try every automated source. Prices are sorted low to high, before shipping. Each result links back to the store.
- **Narrow down results** with `--exclude` and comma-separated title fragments. By default each query word must appear in the title, ignoring case and folding Albanian ë and ç. 75Mall also searches descriptions because model numbers can appear only there. For sparse results try a brand, a model number, or Albanian terms such as `kufje` (headphones), `maus` (mouse) or `tastierë` (keyboard).
- **Check stock** on the product page. Explicitly sold-out listings are hidden unless you pass `--include-unavailable`. Unknown availability is labeled `check stock`. Verify the exact variant, condition, delivery and warranty before ordering.
- **Links** includes manual shops, Cloudflare-gated storefronts, and Instagram-only shops. Shops without a search URL open on their homepage or social profile; stores like Neptun, Macinto, PRO IT, E-Baa and Soltech open browser searches.
- **Stores** shows the public routes used. Use `--json` for both browser and automated endpoints. Manual and social shops have a null endpoint.

## Instagram and Facebook-only shops

Many local Kosovo mobile, gaming and laptop shops sell primarily through Instagram or Facebook pages (and WhatsApp/Viber) without a structured web catalog, often posting prices in images or replying in DMs. Direct scraping behind Meta login walls is intentionally not implemented. Instead:

- Verified social-only shops (such as Zone Mobile, RetroKosova, Smart Point Pejë and MobiShop Qera) are included in [STORES.md](STORES.md) as `Link` entries so they appear alongside web shops in `links` and `stores`.
- If a social shop adds a Shopify, WooCommerce or public web catalog link in its bio, it can be promoted to an automated adapter in [src/stores.rs](src/stores.rs).
- To search posts from a specific social-only shop quickly in a browser, query a web search engine with `site:instagram.com/<handle> <model>` or check its WhatsApp Business catalog when linked in its bio.
- For AI-assisted shopping and co-browsing Instagram, Facebook Marketplace, and manual storefronts in a shared browser with the user, see [AGENTS.md](AGENTS.md).

## Track a discount

```sh
cargo run --locked -- search HS65 -s 75mall --record prices.jsonl
# Repeat the same search on another day, then inspect your observations.
cargo run --locked -- history prices.jsonl
cargo run --locked -- history prices.jsonl --json
```

Each line stores one observation with Unix time in seconds, store ID, title, canonicalized product URL, price in euro cents, optional shop reference price and optional availability. JSONL logs are ignored by Git. History groups by store and URL and reports the latest observation, low, high and sample count. Only the listed sale price contributes to this range. A shop's crossed-out figure cannot establish that anyone paid it. There is no backfill or automatic scheduler.

## Using the Rust library

```rust
use kosovo_electronics::{client, search, stores::STORES};

fn main() -> anyhow::Result<()> {
    let http = client()?;
    let shop = STORES.iter().find(|s| s.id == "gjirafa50").unwrap();
    for item in search(&http, shop, "Cloud III")? {
        println!("{} cents  {}  {}", item.price_cents, item.title, item.url);
    }
    Ok(())
}
```

The library returns parsed offers before CLI filtering. The CLI writes JSON arrays to stdout and search diagnostics to stderr. Failures at individual shops leave other results usable. If every attempted request fails, the command exits with an error.

## Limits and maintenance

The directory is a starting point for Kosovo coverage. Each search fetches one page or a short suggestion list per shop, with at most five requests in flight. Shopify returns up to ten suggestions. Dynamic content, a new layout or a missing price can lead to skipped listings. A zero count does not prove a product is unavailable. Compare the store's own results with `links` if something looks wrong.

The client reads public storefronts without account credentials. Respect shop terms and rate limits. The integrations are unofficial. No purchasing or sign-in is performed.

1. Register a shop, its browser search and adapter in [src/stores.rs](src/stores.rs). Use `Link` if only manual browsing works.
2. For a new response shape, add parsing in [src/parse.rs](src/parse.rs) and a small synthetic example in [tests/adapters.rs](tests/adapters.rs). Keep monetary values in integer cents and unknown stock as `None`.
3. Run the checks below. The last command is optional and accesses live stores. Omit its store IDs to sample all automated integrations.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --example directory > STORES.md
cargo run --locked --example check_stores -- 75mall gjirafa50
```
