//! Storefront search URLs. `{q}` is a single encoded query parameter.
use serde::Serialize;
use url::Url;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Adapter {
    Shopify,
    Point,
    Gjirafa,
    Foleja,
    Mall75,
    Woo,
    Startech,
    Buton,
    Kubik,
    Aztech,
    Xcomputer,
    Darty,
    Bmobile,
    Promobile,
    Link,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Store {
    pub id: &'static str,
    pub name: &'static str,
    pub host: &'static str,
    pub search: &'static str,
    pub adapter: Adapter,
}

impl Store {
    pub fn template(&self, api: bool) -> String {
        let route = match (api, self.adapter) {
            (true, Adapter::Shopify) => {
                "/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10"
            }
            (true, Adapter::Point) => "/pc-api/index.php?p=/suggest&q={q}",
            _ => self.search,
        };
        format!("https://{}{route}", self.host)
    }

    pub fn url(&self, query: &str, api: bool) -> Url {
        let q = if self.id == "neptun" {
            query.replace(' ', "_")
        } else {
            query.to_owned()
        };
        let encoded: String = url::form_urlencoded::byte_serialize(q.as_bytes()).collect();
        Url::parse(&self.template(api).replace("{q}", &encoded)).expect("static store URL")
    }
}

use Adapter::*;
const SEARCH: &str = "/search?q={q}";
const WP: &str = "/?s={q}&post_type=product";

macro_rules! stores {
    ($($id:literal, $name:literal, $host:literal, $search:expr, $adapter:ident;)+) => {
        pub static STORES: &[Store] = &[$(Store {id:$id,name:$name,host:$host,search:$search,adapter:$adapter},)+];
    };
}

stores! {
    "75mall", "75Mall", "www.75mall.com", "/index.php?dispatch=products.search&search_performed=Y&pfull=Y&pname=Y&q={q}", Mall75;
    "aztech", "Aztech", "aztechonline.com", "/categorysearch?category=&term={q}", Aztech;
    "betatech", "Beta Tech", "betatech-ks.net", SEARCH, Shopify;
    "bmobile", "B Mobile", "www.b-mobile.shop", "/?query={q}", Bmobile;
    "buton", "Buton", "butonks.com", "/kerko/?q={q}", Buton;
    "dartech", "DarTech", "dartech-ks.com", SEARCH, Shopify;
    "darty", "Darty Kosova", "www.dartyks.com", SEARCH, Darty;
    "daystech", "DaysTech", "daystech-ks.com", WP, Woo;
    "foleja", "Foleja", "www.foleja.com", "/search?search={q}", Foleja;
    "gamestar", "Game Star", "gamestar-ks.com", WP, Woo;
    "gjirafa50", "Gjirafa50", "gjirafa50.com", SEARCH, Gjirafa;
    "gjirafamall", "GjirafaMall", "gjirafamall.com", SEARCH, Gjirafa;
    "kubik", "Kubik Mall", "www.kubikmall.com", "/kerko/?q={q}", Kubik;
    "macinto", "Macinto", "www.macintoks.com", SEARCH, Link;
    "mana", "Mana Mobile", "www.manamobilestore.com", "/", Link;
    "mobishopdrini", "Mobishop Drini", "www.mobishopdrini.com", "/", Link;
    "neptun", "Neptun Kosova", "www.neptun-ks.com", "/search-product-result.nspx?q={q}", Link;
    "point", "Point Computers", "point-computers.com", "/category?q={q}", Point;
    "proit", "PRO IT Computers", "www.proit-ks.com", SEARCH, Link;
    "promobile", "Pro Mobile", "www.promobile-ks.com", "/shop?search={q}", Promobile;
    "shqipzone", "Shqip Zone", "shqipzoneks.com", SEARCH, Shopify;
    "startech", "Startech24", "startech24.com", "/produktet?kerko={q}", Startech;
    "stuhia", "Stuhia Store", "www.stuhia.store", SEARCH, Shopify;
    "techgate", "TechGate", "techgate-ks.com", WP, Woo;
    "telika", "Telika", "telika.net", SEARCH, Shopify;
    "win", "Win KS", "win-ks.com", SEARCH, Shopify;
    "wishbytech", "WishByTech", "www.wishbytech.com", WP, Woo;
    "xcomputer", "X Computer Shop", "xcomputershop.com", SEARCH, Xcomputer;
    "xito", "Xito Computers", "xitoshop.com", SEARCH, Shopify;
}
