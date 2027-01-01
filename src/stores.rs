//! Storefront search URLs. `{q}` is a single encoded query parameter.
use serde::Serialize;
use url::Url;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Adapter {
    Shopify,
    Point,
    Shopaz,
    Gorilla,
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
    Electrofox,
    Pulse,
    Diamond,
    Teknotik,
    Techcom,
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
            (true, Adapter::Shopaz) => "/api/search?query={q}",
            (true, Adapter::Gorilla) => "/api/products?search={q}",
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
const CSCART: &str = "/index.php?dispatch=products.search&search_performed=Y&pfull=Y&pname=Y&q={q}";

macro_rules! stores {
    ($($id:literal, $name:literal, $host:literal, $search:expr, $adapter:ident;)+) => {
        pub static STORES: &[Store] = &[$(Store {id:$id,name:$name,host:$host,search:$search,adapter:$adapter},)+];
    };
}

stores! {
    "75mall", "75Mall", "www.75mall.com", CSCART, Mall75;
    "albus", "Albus Online", "albusonline.com", "/", Link;
    "arta", "Arta Comm", "arta-ks.com", SEARCH, Shopify;
    "aztech", "Aztech", "aztechonline.com", "/categorysearch?category=&term={q}", Aztech;
    "bermaxx", "Bermaxx", "bermaxx.com", WP, Link;
    "besacenter", "Besa Center", "www.besa-center.com", "/", Link;
    "betatech", "Beta Tech", "betatech-ks.net", SEARCH, Shopify;
    "blejmire", "Blejmire", "blejmire.com", "/", Link;
    "bmobile", "B Mobile", "www.b-mobile.shop", "/?query={q}", Bmobile;
    "buton", "Buton", "butonks.com", "/kerko/?q={q}", Buton;
    "dartech", "DarTech", "dartech-ks.com", SEARCH, Shopify;
    "darty", "Darty Kosova", "www.dartyks.com", SEARCH, Darty;
    "daystech", "DaysTech", "daystech-ks.com", WP, Woo;
    "designplus", "DesignPlus / TechPlus", "www.designplus-ks.com", "/", Link;
    "ebaa", "E-Baa", "e-baa.com", "/products?search={q}", Link;
    "egs", "EGS Laptops", "egs-ks.com", SEARCH, Shopify;
    "electrofox", "Electrofox", "electrofox-ks.com", "/shop/?searchKeywords={q}", Electrofox;
    "etc", "ETC", "etc-ks.com", "/", Link;
    "foleja", "Foleja", "www.foleja.com", "/search?search={q}", Foleja;
    "gajtani", "MobiShop Gajtani", "www.gajtanishop.com", "/", Link;
    "gamestar", "Game Star", "gamestar-ks.com", WP, Woo;
    "gjirafa50", "Gjirafa50", "gjirafa50.com", SEARCH, Gjirafa;
    "gjirafamall", "GjirafaMall", "gjirafamall.com", SEARCH, Gjirafa;
    "gorillamall", "Gorilla Mall", "www.gorilla-mall.com", SEARCH, Gorilla;
    "hightech", "HighTech Kosova", "hightechkosova.com", WP, Woo;
    "hutini", "Hutini", "hutini.com", WP, Woo;
    "ias", "IAS", "ias-ks.com", "/", Link;
    "icore", "iCore", "icore.shop", "/", Link;
    "igjirafa", "iGjirafa", "igjirafa.com", SEARCH, Gjirafa;
    "infotech", "Infotech", "infotech-ks.com", CSCART, Mall75;
    "ipko", "IPKO eShop", "eshop.ipko.com", "/", Link;
    "itd", "ITD Prishtinë", "itd-ks.com", "/", Link;
    "kejes", "Kejes Online", "kejesonline.com", WP, Woo;
    "kibernetika", "Kibernetika", "kibernetika.online", WP, Woo;
    "kosovamall", "KosovaMall", "kosovamall.shop", SEARCH, Shopify;
    "kosprod", "Kosprod", "kosprod.com", WP, Woo;
    "kubik", "Kubik Mall", "www.kubikmall.com", "/kerko/?q={q}", Kubik;
    "loging", "Loging Electronics", "www.loging-ks.com", "/", Link;
    "macinto", "Macinto", "www.macintoks.com", SEARCH, Link;
    "mana", "Mana Mobile", "www.manamobilestore.com", "/", Link;
    "mbg", "MBG", "www.mbg-ks.com", WP, Link;
    "melodiapx", "Melodia PX", "melodiapx.com", "/", Link;
    "memu24", "Memu24", "memu24.com", "/search", Link;
    "minimax", "Minimax KS", "minimax-ks.com", SEARCH, Shopify;
    "mobibini", "Mobibini Service", "mobibini.com", "/produktet", Link;
    "mobifita", "MobiShop Fita", "www.mobifita.com", SEARCH, Shopify;
    "mobishopdiamond", "Mobishop Diamond", "mobishopdiamond.com", "/produktet?q={q}", Diamond;
    "mobishopdrini", "Mobishop Drini", "www.mobishopdrini.com", "/", Link;
    "mobishopqera", "MobiShop Qera", "qeralinks.site", "/", Link;
    "neptun", "Neptun Kosova", "www.neptun-ks.com", "/search-product-result.nspx?q={q}", Link;
    "pccomp", "PC Comp", "pc-ks.net", "/", Link;
    "pluscomputers", "Plus Computers", "pluscomputers-ks.com", "/", Link;
    "point", "Point Computers", "point-computers.com", "/category?q={q}", Point;
    "proit", "PRO IT Computers", "www.proit-ks.com", SEARCH, Link;
    "promobile", "Pro Mobile", "www.promobile-ks.com", "/shop?search={q}", Promobile;
    "prs", "PRO IT Solutions", "prs-ks.com", "/", Link;
    "pulse", "Pulse Electronics", "pulse-ks.com", "/Platform/Articles/Search?q={q}", Pulse;
    "retrokosova", "RetroKosova", "www.instagram.com", "/retrokosova/", Link;
    "rimida", "Rimida", "rimida.com", WP, Woo;
    "rmall", "R-Mall", "rmall.shop", WP, Woo;
    "shopaz", "ShopAZ", "shopaz.com", "/al/search?q={q}", Shopaz;
    "shporta", "Shporta", "shporta.shop", WP, Woo;
    "shqipzone", "Shqip Zone", "shqipzoneks.com", SEARCH, Shopify;
    "smartpointpeje", "Smart Point Pejë", "www.instagram.com", "/smartpointpeje/", Link;
    "soltech", "Soltech", "soltech-ks.com", SEARCH, Link;
    "sonata", "Sonata Music Store", "sonatamusicstore.com", WP, Woo;
    "startech", "Startech24", "startech24.com", "/produktet?kerko={q}", Startech;
    "stuhia", "Stuhia Store", "www.stuhia.store", SEARCH, Shopify;
    "techcom", "Techcom", "techcom-ks.com", "/catalog?q={q}", Techcom;
    "techgate", "TechGate", "techgate-ks.com", WP, Woo;
    "techkosova", "TechKosova", "www.techkosova.com", SEARCH, Shopify;
    "teknotik", "Teknotik", "teknotik-ks.com", WP, Teknotik;
    "telefoniyt", "TelefoniYT", "telefoniyt.com", "/market", Link;
    "telika", "Telika", "telika.net", SEARCH, Shopify;
    "tipton", "Tipton Electronics", "tipton-ks.com", SEARCH, Shopify;
    "win", "Win KS", "win-ks.com", SEARCH, Shopify;
    "wishbytech", "WishByTech", "www.wishbytech.com", WP, Woo;
    "xcomputer", "X Computer Shop", "xcomputershop.com", SEARCH, Xcomputer;
    "xiaomistore", "Xiaomi Store Kosova", "www.xiaomistoreks.com", "/products", Link;
    "xito", "Xito Computers", "xitoshop.com", SEARCH, Shopify;
    "zgatar", "Zgatar Electronics", "www.zgatar.com", "/", Link;
    "zonemobile", "Zone Mobile", "www.instagram.com", "/zoneprishtine/", Link;
}
