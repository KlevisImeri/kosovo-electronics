//! Regenerate the Markdown directory from the same URLs the client uses.
use kosovo_electronics::stores::{Adapter, STORES};
fn main() {
    println!("# Kosovo electronics storefronts\n");
    println!(
        "The store name opens a sample search or the home page. Replace `{{q}}` with a URL-encoded query. All automatic requests use GET. These are public storefront routes and may change without notice.\n"
    );
    println!("| Shop | CLI ID | Source | Request template |");
    println!("|---|---|---|---|");
    for s in STORES {
        let source = match s.adapter {
            Adapter::Link if s.search.contains("{q}") => "Browser search",
            Adapter::Link => "Homepage",
            Adapter::Shopify | Adapter::Point => "JSON suggestions",
            _ => "HTML",
        };
        let query = match s.id {
            "75mall" => "HS65",
            "bmobile" | "promobile" | "darty" | "techgate" | "neptun" => "samsung",
            _ => "logitech",
        };
        println!(
            "| [{}]({}) | `{}` | {} | `{}` |",
            s.name,
            s.url(query, false),
            s.id,
            source,
            s.template(true)
        );
    }
}
