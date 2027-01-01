# Agent instructions for Kosovo Electronics

When helping the user find the best price on an electronics item in Kosovo (or expanding the store list), follow this workflow.

## 1. Search automated storefronts first

Run the CLI from the repository root across all automated JSON and HTML stores, trying common spelling variants and manufacturer SKUs if needed:

```sh
cargo run --locked -- search "<product>" --exclude wireless,earbuds
cargo run --locked -- search "<product>" --include-unavailable
```

Tips:
- Try Roman vs. Arabic numerals (e.g. `"Cloud III"` and `"Cloud 3"`), part numbers (e.g. `727A9AA`, `727A8AA`), and Albanian category terms (`kufje`, `maus`, `tastierë`, `monitor`, `laptop`, `karikues`).
- Keep advertised "original" crossed-out prices separate from real observed prices. Use `--record prices.jsonl` and `history prices.jsonl` when tracking drops over time.

## 2. Check manual & Cloudflare-gated web stores

Run `cargo run --locked -- links "<query>"` to get direct browser links for manual, SPA, Cloudflare-protected, and social-only shops (such as Neptun, Macinto, PRO IT, E-Baa, Xiaomi Store, iCore, Zgatar, and social shops).

## 3. Co-browse Instagram, Facebook & Marketplace with the user

Many Kosovo mobile, gaming, and laptop shops sell primarily through Instagram, Facebook pages, or Facebook Marketplace without a structured web catalog, often posting prices in images/stories or replying in DMs.

When the user asks you to look around on Instagram, Facebook, or sites that require a browser:

1. **Use the shared browser** (in T3 Code, `preview_status` -> `preview_open` -> `preview_snapshot` / `preview_act`) so the user can see the same tab and browse alongside you.
2. **Never bypass login walls or CAPTCHAs.** If Instagram, Facebook, or a Cloudflare shop asks for sign-in or human verification, pause and tell the user so they can sign in or verify directly in the shared browser, then continue once they say ready.
3. **Check bio links first.** On every Instagram or Facebook shop page you visit, inspect its bio / Linktree / website link. If it points to a public Shopify, WooCommerce, CS-Cart, or JSON storefront, add it as an automated adapter in `src/stores.rs` instead of keeping it manual.
4. **Visually inspect posts, highlights, and Marketplace listings.** Read prices from captions/images, verify condition (new vs. outlet vs. used), city, warranty, and exact model number before comparing against web stores.

## 4. Add newly discovered stores back to the repo

1. Register new web or social-only shops in `src/stores.rs` (use `Adapter::Link` for Cloudflare-gated or Instagram/Facebook-only shops).
2. Add parsing in `src/parse.rs` and a synthetic test fixture in `tests/adapters.rs` for any new automated format.
3. Regenerate `STORES.md`, update counts in `README.md`, and run:

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --example directory > STORES.md
cargo run --locked --example check_stores -- <new_store_ids>
```
