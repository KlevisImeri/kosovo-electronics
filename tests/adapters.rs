use kosovo_electronics::{
    parse,
    stores::{Adapter, STORES, Store},
};
use std::collections::HashSet;

fn shop(id: &str) -> &'static Store {
    STORES.iter().find(|s| s.id == id).unwrap()
}

#[test]
fn unique_ids_and_encoded_parameters() {
    let mut ids = HashSet::new();
    for store in STORES {
        assert!(ids.insert(store.id));
        for api in [true, false] {
            let q = "Kufje të bardha + A&B #2";
            let u = store.url(q, api);
            assert_eq!(u.host_str(), Some(store.host));
            assert!(u.fragment().is_none());
            if store.search.contains("{q}") {
                let expected = if store.id == "neptun" {
                    q.replace(' ', "_")
                } else {
                    q.to_owned()
                };
                assert!(u.query_pairs().any(|(_, v)| v == expected), "{u}");
            } else {
                assert_eq!(store.adapter, Adapter::Link)
            }
        }
    }
}

#[test]
fn mall_cents_stock_and_reference_price() {
    let card = r#"<div class="ut2-gl__item"><a class="product-title" href="/white/">Headset</a>
        <span class="ty-price">€55<sup>50</sup></span><span class="ty-list-price" id="line_list_price_1">149<sup>90</sup></span>
        <span class="ty-qty-in-stock">Në stok</span></div>"#;
    let rows = parse(shop("75mall"), &card.repeat(2)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].price_cents, 5550);
    assert_eq!(rows[0].reference_cents, Some(14990));
    assert_eq!(rows[0].available, Some(true));
}
#[test]
fn json_suggestions_and_safe_links() {
    let data = r#"{"resources":{"results":{"products":[
        {"title":"Headset","url":"/products/abc?_pos=2&variant=42","price":"69.90","compare_at_price_min":"80","available":false},
        {"title":"Unrelated","url":"https://example.com/","price":"20"}
    ]}}}"#;
    let rows = parse(shop("xito"), data).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].url, "https://xitoshop.com/products/abc?variant=42");
    assert_eq!(rows[0].available, Some(false));
    assert_eq!(rows[0].price_cents, 6990);
    assert_eq!(rows[0].reference_cents, Some(8000));
    assert!(parse(shop("xito"), "{}").is_err());
}

#[test]
fn point_prices_are_euros_and_startech_uses_cents() {
    let rows = parse(
        shop("point"),
        r#"{"items":[{"id":12,"name":"Laptop","price":299.9,"old":350}]}"#,
    )
    .unwrap();
    assert_eq!(rows[0].price_cents, 29990);
    assert!(rows[0].url.ends_with("/product.php?id=12"));
    let rows=parse(shop("startech"),r#"<article data-card='{"name":"Laptop","slug":"test","price":29990,"compareAtPrice":35000}'></article>"#).unwrap();
    assert_eq!(rows[0].price_cents, 29990);
    assert_eq!(rows[0].reference_cents, Some(35000));
}

#[test]
fn shopaz_and_gorilla_json_apis() {
    let shopaz = r#"{"data":{"products":[{"productName":"Mouse","link":"/mouse/p","priceRange":{"sellingPrice":{"lowPrice":66.5},"listPrice":{"highPrice":80}},"items":[{"sellers":[{"commertialOffer":{"AvailableQuantity":0}},{"commertialOffer":{"AvailableQuantity":5}}]}]}]}}"#;
    let rows = parse(shop("shopaz"), shopaz).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].price_cents, 6650);
    assert_eq!(rows[0].reference_cents, Some(8000));
    assert_eq!(rows[0].available, Some(true));
    assert_eq!(rows[0].url, "https://shopaz.com/mouse/p");

    let gorilla = r#"{"data":[{"name":"Headset","slug":"headset-1","finalPrice":19.98,"originalPrice":29.99,"inStock":0}]}"#;
    let rows = parse(shop("gorillamall"), gorilla).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].price_cents, 1998);
    assert_eq!(rows[0].reference_cents, Some(2999));
    assert_eq!(rows[0].available, Some(false));
    assert_eq!(
        rows[0].url,
        "https://www.gorilla-mall.com/product/headset-1"
    );
}

#[test]
fn html_price_formats() {
    let cases = [
        (
            "foleja",
            r#"<div class="product-box"><a class="product-name" href="/p">P</a><span class="whole-original-price">€79<span class="decimal-rounded-price">50</span></span></div>"#,
        ),
        (
            "gjirafa50",
            r#"<div class="product-grid"><div class="product-item" data-productid="8"><div class="product-title"><a href="/p">P</a></div><span class="price old-price">100 €</span><span class="price">79.50 €</span></div></div>"#,
        ),
        (
            "gamestar",
            r#"<ul class="products"><li class="product outofstock"><h2><a href="/p">P</a></h2><div class="price"><del><span class="amount">95 €</span></del><ins><span class="amount">79,50€</span></ins></div></li></ul>"#,
        ),
        (
            "aztech",
            r#"<script id="search-template" type="text/x-template"><div class="shared-product-card"><div class="title-container"><a href="/p">P</a></div><div class="product-price"><span class="regular-price">90</span><span class="special-price">79.5</span></div></div></script>"#,
        ),
        (
            "promobile",
            r#"<a class="product-card" href="/p"><span class="product-name">P</span><div class="product-price"><span class="old">90 €</span><div>79.50 €<span>-12%</span></div></div></a>"#,
        ),
        (
            "buton",
            r#"<div class="ty-grid-list__item"><a class="product-title" href="/p">P</a><span class="ty-price-num">79.50 €</span></div>"#,
        ),
        (
            "kubik",
            r#"<article class="product-card"><h3><a href="/p">P</a></h3><span class="price-block__current">79.50</span></article>"#,
        ),
        (
            "bmobile",
            r#"<article><h3><a href="/p">P</a></h3><span class="tabular-nums">79,50 €</span></article>"#,
        ),
        (
            "xcomputer",
            r#"<article class="lux-card"><h3><a href="/p">P</a></h3><div class="tabular-nums">79,50 €</div></article>"#,
        ),
        (
            "darty",
            r#"<a class="search-card" href="/p"><span class="search-card__name">P</span><span class="price-tag"><s>99€</s><span class="price-tag__new">79,50€</span></span></a>"#,
        ),
        (
            "electrofox",
            r#"<div class="card box-hover card-fill"><a class="product-title-text" href="/p">P</a><div class="my-2"><span class="price">79.50</span> € <s>99.00 €</s></div></div>"#,
        ),
        (
            "pulse",
            r#"<div class="item-article"><h3 class="article-title"><a href="/p">P</a></h3><p class="article-price"><span class="old-price">99€</span><span class="new-price">79.50€</span></p></div>"#,
        ),
        (
            "mobishopdiamond",
            r#"<article class="pcard"><a class="pcard-title" href="/p">P</a><div class="pcard-pr"><span class="pcard-pr-row"><b>79,50 €</b></span><s class="pcard-was">99,00 €</s></div></article>"#,
        ),
        (
            "teknotik",
            r#"<article class="tkd-card"><a class="tkd-name" href="/p">P</a><div class="tkd-price"><b>79,50 €</b><span><del>99,00 €</del></span></div></article>"#,
        ),
        (
            "techcom",
            r#"<noscript><ul><li><a href="/product/9">P</a>, 79.50 €</li></ul></noscript>"#,
        ),
        (
            "sonata",
            r#"<ul class="products"><li class="product instock"><a class="ast-loop-product__link" href="/p"><h2>P</h2></a><span class="price"><del><span class="amount">€99.00</span></del><ins><span class="amount">€79.50</span></ins></span></li></ul>"#,
        ),
        (
            "hightech",
            r#"<div class="products"><article class="product instock"><h3><a href="/p">P</a></h3><span class="m-neuron-product__price"><span class="m-neuron-product__price--inner"><span class="amount">79.50 €</span></span></span></article></div>"#,
        ),
        (
            "kejes",
            r#"<div class="search-item type-product outofstock"><h3><a href="/p">P</a></h3><span class="price"><span class="amount">79.50 €</span></span></div>"#,
        ),
        (
            "hutini",
            r#"<div class="etheme-product-grid-item type-product instock"><h2><a href="/p">P</a></h2><span class="price"><span class="amount">79.50 €</span></span></div>"#,
        ),
    ];
    for (id, body) in cases {
        let rows = parse(shop(id), body).unwrap();
        assert_eq!(rows[0].price_cents, 7950, "{id}");
        if id == "gamestar" {
            assert_eq!(rows[0].available, Some(false))
        }
    }
}
