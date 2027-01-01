use crate::{
    Offer,
    stores::{Adapter, Adapter::*, Store},
};
use anyhow::{Result, bail, ensure};
use scraper::{ElementRef, Html, Selector};
use serde_json::Value;
use std::collections::HashSet;

/// Accept dot/comma decimals and properly grouped thousands. Never round a float.
fn cents(raw: &str) -> Option<u64> {
    let s: String = raw
        .trim()
        .trim_matches('€')
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let (whole, fraction) = match s.rsplit_once(['.', ',']) {
        Some((a, b)) if (1..=2).contains(&b.len()) => (a, b),
        _ => (s.as_str(), ""),
    };
    let mut digits = String::new();
    let mut groups = whole.split(['.', ',']);
    let first = groups.next()?;
    if first.is_empty() || (first.len() > 3 && first != whole) {
        return None;
    }
    digits.push_str(first);
    for part in groups {
        if part.len() != 3 {
            return None;
        }
        digits.push_str(part);
    }
    digits.push_str(fraction);
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits
        .parse::<u64>()
        .ok()?
        .checked_mul([100, 10, 1][fraction.len()])
}

fn amount(v: &Value) -> Option<u64> {
    if let Some(s) = v.as_str() {
        cents(s)
    } else if v.is_number() {
        cents(&v.to_string())
    } else {
        None
    }
}

fn offer(
    store: &Store,
    title: &str,
    href: &str,
    price: u64,
    reference: Option<u64>,
    available: Option<bool>,
) -> Option<Offer> {
    if price == 0 || title.trim().is_empty() || href.trim().is_empty() {
        return None;
    }
    let mut url = store.url("", false).join(href).ok()?;
    if url.scheme() != "https"
        || url.host_str()?.trim_start_matches("www.") != store.host.trim_start_matches("www.")
    {
        return None;
    }
    url.set_fragment(None);
    let params: Vec<_> = url
        .query_pairs()
        .filter(|(k, _)| !k.starts_with('_') && k != "return_to" && !k.starts_with("utm_"))
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    url.set_query(None);
    if !params.is_empty() {
        url.query_pairs_mut().extend_pairs(params);
    }
    Some(Offer {
        store: store.id.into(),
        title: title.split_whitespace().collect::<Vec<_>>().join(" "),
        url: url.into(),
        price_cents: price,
        reference_cents: reference.filter(|r| *r > price),
        available,
    })
}

fn json_offers(store: &Store, body: &str) -> Result<Vec<Offer>> {
    let doc: Value = serde_json::from_str(body)?;
    let path = match store.adapter {
        Point => "/items",
        Shopaz => "/data/products",
        Gorilla => "/data",
        _ => "/resources/results/products",
    };
    let rows = doc
        .pointer(path)
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow::anyhow!("missing {path}"))?;
    let out: Vec<_> = rows
        .iter()
        .filter_map(|row| match store.adapter {
            Point => offer(
                store,
                row["name"].as_str()?,
                &format!("/product.php?id={}", row["id"].as_u64()?),
                amount(&row["price"])?,
                amount(&row["old"]),
                None,
            ),
            Shopaz => {
                let qtys: Vec<_> = row["items"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|i| i["sellers"].as_array())
                    .flatten()
                    .filter_map(|s| s["commertialOffer"]["AvailableQuantity"].as_u64())
                    .collect();
                let available = (!qtys.is_empty()).then(|| qtys.iter().any(|&q| q > 0));
                offer(
                    store,
                    row["productName"].as_str()?,
                    row["link"].as_str()?,
                    amount(&row["priceRange"]["sellingPrice"]["lowPrice"])?,
                    amount(&row["priceRange"]["listPrice"]["highPrice"]),
                    available,
                )
            }
            Gorilla => offer(
                store,
                row["name"].as_str()?,
                &format!("/product/{}", row["slug"].as_str()?),
                amount(&row["finalPrice"])?,
                amount(&row["originalPrice"]),
                row["inStock"].as_u64().map(|n| n > 0),
            ),
            _ => offer(
                store,
                row["title"].as_str()?,
                row["url"].as_str()?,
                amount(&row["price"])?,
                amount(&row["compare_at_price_min"]),
                row["available"].as_bool(),
            ),
        })
        .collect();
    ensure!(
        rows.is_empty() || !out.is_empty(),
        "no valid prices in JSON results"
    );
    Ok(out)
}

fn css(selector: &str) -> Selector {
    Selector::parse(selector).expect("static CSS selector")
}
fn text(el: ElementRef<'_>) -> String {
    el.text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn price(el: ElementRef<'_>) -> Option<u64> {
    // Some shops put cents in a separate superscript without a decimal point.
    if let Some(tail) = el.select(&css("sup, .decimal-rounded-price")).next() {
        let raw: String = el.text().collect::<String>().split_whitespace().collect();
        let frac = text(tail);
        let whole = raw.trim_matches('€').strip_suffix(&frac)?;
        return cents(&format!("{whole}.{frac}"));
    }
    cents(&text(el))
}

// Card, title, current price, struck-through price. Links are on the title or card.
fn selectors(adapter: Adapter) -> [&'static str; 4] {
    match adapter {
        Gjirafa => [
            ".product-grid .product-item[data-productid]",
            ".product-title a",
            ".price:not(.old-price)",
            ".old-price",
        ],
        Foleja => [
            ".product-box",
            "a.product-name",
            ".whole-original-price",
            ".list-price-price",
        ],
        Mall75 => [
            ".ut2-gl__item",
            "a.product-title",
            ".ty-price",
            ".ty-list-price[id^=line_list_price]",
        ],
        Woo => [
            ".products .product:not(.product-category), .wd-product.type-product, .search-item.type-product, .etheme-product-grid-item.type-product",
            "h2 a, h3 a, a.woocommerce-loop-product__link[title], a.ast-loop-product__link",
            ".price ins .amount, .price > .amount, .m-neuron-product__price ins .amount, .m-neuron-product__price--inner > .amount",
            ".price del .amount, .m-neuron-product__price del .amount",
        ],
        Buton => [
            ".ty-grid-list__item",
            "a.product-title",
            ".ty-price-num",
            ".ty-strike",
        ],
        Kubik => [
            "article.product-card",
            "h3 a",
            ".price-block__current",
            "del",
        ],
        Darty => [
            "a.search-card",
            ".search-card__name",
            ".price-tag__new, .price-tag__current, .price-tag:not(:has(s))",
            ".price-tag__old",
        ],
        Xcomputer => [
            "article.lux-card",
            "h3 a",
            "div.tabular-nums:not(.line-through)",
            ".line-through",
        ],
        Bmobile => [
            "article",
            "h3 a",
            "span.tabular-nums:not(.line-through)",
            ".line-through",
        ],
        Promobile => ["a.product-card", ".product-name", ".product-price", ".old"],
        Aztech => [
            ".shared-product-card",
            ".title-container a",
            ".special-price, .product-price:not(:has(.special-price)) > .regular-price",
            ".regular-price",
        ],
        Startech => ["article[data-card]", "h3 a", "span", "s"],
        Electrofox => [
            ".card.box-hover.card-fill",
            "a.product-title-text",
            ".my-2 span.price",
            ".my-2 s",
        ],
        Pulse => [
            ".item-article",
            ".article-title a",
            ".article-price .new-price, .article-price:not(:has(.old-price))",
            ".article-price .old-price",
        ],
        Diamond => [
            "article.pcard",
            "a.pcard-title",
            ".pcard-pr-row b",
            "s.pcard-was",
        ],
        Teknotik => [
            "article.tkd-card",
            "a.tkd-name",
            ".tkd-price b",
            ".tkd-price del",
        ],
        Techcom => [
            "li:has(a[href^='/product/'])",
            "a[href^='/product/']",
            "a[href^='/product/']",
            "del",
        ],
        _ => unreachable!(),
    }
}

fn html_offers(store: &Store, body: &str) -> Result<Vec<Offer>> {
    let doc = Html::parse_document(body);
    let inner;
    let doc = if store.adapter == Aztech {
        let template = doc
            .select(&css("#search-template"))
            .next()
            .ok_or_else(|| anyhow::anyhow!("missing search template"))?;
        inner = Html::parse_fragment(&template.text().collect::<String>());
        &inner
    } else if store.adapter == Techcom {
        let fallback = doc
            .select(&css("noscript"))
            .map(|el| el.text().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        inner = Html::parse_fragment(&fallback);
        &inner
    } else {
        &doc
    };
    let [cards, titles, prices, refs] = selectors(store.adapter).map(css);
    let mut out = Vec::new();
    let mut count = 0;
    for card in doc.select(&cards) {
        count += 1;
        if store.adapter == Startech {
            let data: Value = serde_json::from_str(card.attr("data-card").unwrap_or_default())?;
            if let (Some(title), Some(slug), Some(price)) = (
                data["name"].as_str(),
                data["slug"].as_str(),
                data["price"].as_u64(),
            ) {
                let available = if text(card).to_lowercase().contains("nuk ka në stok") {
                    Some(false)
                } else {
                    None
                };
                out.extend(offer(
                    store,
                    title,
                    &format!("/produkti/{slug}"),
                    price,
                    data["compareAtPrice"].as_u64(),
                    available,
                ));
            }
            continue;
        }
        let Some(title) = card.select(&titles).next() else {
            continue;
        };
        let Some(href) = title.attr("href").or_else(|| card.attr("href")) else {
            continue;
        };
        let Some(current) = card.select(&prices).next() else {
            continue;
        };
        let value = if store.adapter == Promobile {
            current.text().find_map(|s| {
                s.contains('€')
                    .then(|| cents(s))
                    .flatten()
                    .filter(|_| !card.select(&refs).any(|el| text(el) == s.trim()))
            })
        } else if store.adapter == Techcom {
            text(card).strip_prefix(&text(title)).and_then(|rest| {
                cents(rest.trim_start_matches(|c: char| c == ',' || c.is_whitespace()))
            })
        } else {
            price(current)
        };
        let Some(value) = value else { continue };
        let reference = card.select(&refs).next().and_then(price);
        let status = match store.adapter {
            Mall75 if card.select(&css(".ty-qty-in-stock")).next().is_some() => Some(true),
            Mall75 if card.select(&css(".ty-qty-out-of-stock")).next().is_some() => Some(false),
            Woo if card.value().classes().any(|c| c == "outofstock") => Some(false),
            Woo if card.value().classes().any(|c| c == "instock") => Some(true),
            Aztech => card
                .select(&css("product-card-actions"))
                .next()
                .and_then(|el| el.attr(":is-saleable")?.parse().ok()),
            Xcomputer if text(card).contains("Në stok") => Some(true),
            _ => None,
        };
        out.extend(offer(store, &text(title), href, value, reference, status))
    }
    ensure!(
        count == 0 || !out.is_empty(),
        "found {count} cards but could not parse any prices"
    );
    Ok(out)
}

pub fn parse(store: &Store, body: &str) -> Result<Vec<Offer>> {
    let mut rows = match store.adapter {
        Link => bail!("this store has a manual link only"),
        Shopify | Point | Shopaz | Gorilla => json_offers(store, body)?,
        _ => html_offers(store, body)?,
    };
    let mut seen = HashSet::new();
    rows.retain(|row| seen.insert(row.url.clone()));
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::cents;
    #[test]
    fn currency_formats() {
        for s in ["1.249,99 €", "€1,249.99", "1249.99"] {
            assert_eq!(cents(s), Some(124999))
        }
        for s in [
            "",
            "unknown",
            "€79.99 €149.90",
            "100.1.1",
            "-5",
            "9999999999999999999999",
        ] {
            assert_eq!(cents(s), None)
        }
    }
}
