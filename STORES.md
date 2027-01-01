# Kosovo electronics storefronts

The store name opens a sample search, social profile, or home page. Replace `{q}` with a URL-encoded query. All automatic requests use GET. These are public storefront routes and may change without notice.

| Shop | CLI ID | Source | Request template |
|---|---|---|---|
| [75Mall](https://www.75mall.com/index.php?dispatch=products.search&search_performed=Y&pfull=Y&pname=Y&q=HS65) | `75mall` | HTML | `https://www.75mall.com/index.php?dispatch=products.search&search_performed=Y&pfull=Y&pname=Y&q={q}` |
| [Albus Online](https://albusonline.com/) | `albus` | Homepage | `https://albusonline.com/` |
| [Arta Comm](https://arta-ks.com/search?q=beko) | `arta` | JSON suggestions | `https://arta-ks.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Aztech](https://aztechonline.com/categorysearch?category=&term=logitech) | `aztech` | HTML | `https://aztechonline.com/categorysearch?category=&term={q}` |
| [Bermaxx](https://bermaxx.com/?s=logitech&post_type=product) | `bermaxx` | Browser search | `https://bermaxx.com/?s={q}&post_type=product` |
| [Besa Center](https://www.besa-center.com/) | `besacenter` | Homepage | `https://www.besa-center.com/` |
| [Beta Tech](https://betatech-ks.net/search?q=logitech) | `betatech` | JSON suggestions | `https://betatech-ks.net/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Blejmire](https://blejmire.com/) | `blejmire` | Homepage | `https://blejmire.com/` |
| [B Mobile](https://www.b-mobile.shop/?query=samsung) | `bmobile` | HTML | `https://www.b-mobile.shop/?query={q}` |
| [Buton](https://butonks.com/kerko/?q=logitech) | `buton` | HTML | `https://butonks.com/kerko/?q={q}` |
| [DarTech](https://dartech-ks.com/search?q=logitech) | `dartech` | JSON suggestions | `https://dartech-ks.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Darty Kosova](https://www.dartyks.com/search?q=samsung) | `darty` | HTML | `https://www.dartyks.com/search?q={q}` |
| [DaysTech](https://daystech-ks.com/?s=logitech&post_type=product) | `daystech` | HTML | `https://daystech-ks.com/?s={q}&post_type=product` |
| [DesignPlus / TechPlus](https://www.designplus-ks.com/) | `designplus` | Homepage | `https://www.designplus-ks.com/` |
| [E-Baa](https://e-baa.com/products?search=logitech) | `ebaa` | Browser search | `https://e-baa.com/products?search={q}` |
| [EGS Laptops](https://egs-ks.com/search?q=laptop) | `egs` | JSON suggestions | `https://egs-ks.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Electrofox](https://electrofox-ks.com/shop/?searchKeywords=logitech) | `electrofox` | HTML | `https://electrofox-ks.com/shop/?searchKeywords={q}` |
| [ETC](https://etc-ks.com/) | `etc` | Homepage | `https://etc-ks.com/` |
| [Foleja](https://www.foleja.com/search?search=logitech) | `foleja` | HTML | `https://www.foleja.com/search?search={q}` |
| [MobiShop Gajtani](https://www.gajtanishop.com/) | `gajtani` | Homepage | `https://www.gajtanishop.com/` |
| [Game Star](https://gamestar-ks.com/?s=logitech&post_type=product) | `gamestar` | HTML | `https://gamestar-ks.com/?s={q}&post_type=product` |
| [Gjirafa50](https://gjirafa50.com/search?q=logitech) | `gjirafa50` | HTML | `https://gjirafa50.com/search?q={q}` |
| [GjirafaMall](https://gjirafamall.com/search?q=logitech) | `gjirafamall` | HTML | `https://gjirafamall.com/search?q={q}` |
| [Gorilla Mall](https://www.gorilla-mall.com/search?q=kufje) | `gorillamall` | JSON API | `https://www.gorilla-mall.com/api/products?search={q}` |
| [HighTech Kosova](https://hightechkosova.com/?s=laptop&post_type=product) | `hightech` | HTML | `https://hightechkosova.com/?s={q}&post_type=product` |
| [Hutini](https://hutini.com/?s=laptop&post_type=product) | `hutini` | HTML | `https://hutini.com/?s={q}&post_type=product` |
| [IAS](https://ias-ks.com/) | `ias` | Homepage | `https://ias-ks.com/` |
| [iCore](https://icore.shop/) | `icore` | Homepage | `https://icore.shop/` |
| [iGjirafa](https://igjirafa.com/search?q=macbook) | `igjirafa` | HTML | `https://igjirafa.com/search?q={q}` |
| [Infotech](https://infotech-ks.com/index.php?dispatch=products.search&search_performed=Y&pfull=Y&pname=Y&q=logitech) | `infotech` | HTML | `https://infotech-ks.com/index.php?dispatch=products.search&search_performed=Y&pfull=Y&pname=Y&q={q}` |
| [IPKO eShop](https://eshop.ipko.com/) | `ipko` | Homepage | `https://eshop.ipko.com/` |
| [ITD Prishtinë](https://itd-ks.com/) | `itd` | Homepage | `https://itd-ks.com/` |
| [Kejes Online](https://kejesonline.com/?s=macbook&post_type=product) | `kejes` | HTML | `https://kejesonline.com/?s={q}&post_type=product` |
| [Kibernetika](https://kibernetika.online/?s=laptop&post_type=product) | `kibernetika` | HTML | `https://kibernetika.online/?s={q}&post_type=product` |
| [KosovaMall](https://kosovamall.shop/search?q=kufje) | `kosovamall` | JSON suggestions | `https://kosovamall.shop/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Kosprod](https://kosprod.com/?s=kufje&post_type=product) | `kosprod` | HTML | `https://kosprod.com/?s={q}&post_type=product` |
| [Kubik Mall](https://www.kubikmall.com/kerko/?q=logitech) | `kubik` | HTML | `https://www.kubikmall.com/kerko/?q={q}` |
| [Loging Electronics](https://www.loging-ks.com/) | `loging` | Homepage | `https://www.loging-ks.com/` |
| [Macinto](https://www.macintoks.com/search?q=logitech) | `macinto` | Browser search | `https://www.macintoks.com/search?q={q}` |
| [Mana Mobile](https://www.manamobilestore.com/) | `mana` | Homepage | `https://www.manamobilestore.com/` |
| [MBG](https://www.mbg-ks.com/?s=logitech&post_type=product) | `mbg` | Browser search | `https://www.mbg-ks.com/?s={q}&post_type=product` |
| [Melodia PX](https://melodiapx.com/) | `melodiapx` | Homepage | `https://melodiapx.com/` |
| [Memu24](https://memu24.com/search) | `memu24` | Homepage | `https://memu24.com/search` |
| [Minimax KS](https://minimax-ks.com/search?q=tv) | `minimax` | JSON suggestions | `https://minimax-ks.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Mobibini Service](https://mobibini.com/produktet) | `mobibini` | Homepage | `https://mobibini.com/produktet` |
| [MobiShop Fita](https://www.mobifita.com/search?q=iphone) | `mobifita` | JSON suggestions | `https://www.mobifita.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Mobishop Diamond](https://mobishopdiamond.com/produktet?q=iphone) | `mobishopdiamond` | HTML | `https://mobishopdiamond.com/produktet?q={q}` |
| [Mobishop Drini](https://www.mobishopdrini.com/) | `mobishopdrini` | Homepage | `https://www.mobishopdrini.com/` |
| [MobiShop Qera](https://qeralinks.site/) | `mobishopqera` | Homepage | `https://qeralinks.site/` |
| [Neptun Kosova](https://www.neptun-ks.com/search-product-result.nspx?q=samsung) | `neptun` | Browser search | `https://www.neptun-ks.com/search-product-result.nspx?q={q}` |
| [PC Comp](https://pc-ks.net/) | `pccomp` | Homepage | `https://pc-ks.net/` |
| [Plus Computers](https://pluscomputers-ks.com/) | `pluscomputers` | Homepage | `https://pluscomputers-ks.com/` |
| [Point Computers](https://point-computers.com/category?q=logitech) | `point` | JSON suggestions | `https://point-computers.com/pc-api/index.php?p=/suggest&q={q}` |
| [PRO IT Computers](https://www.proit-ks.com/search?q=logitech) | `proit` | Browser search | `https://www.proit-ks.com/search?q={q}` |
| [Pro Mobile](https://www.promobile-ks.com/shop?search=samsung) | `promobile` | HTML | `https://www.promobile-ks.com/shop?search={q}` |
| [PRO IT Solutions](https://prs-ks.com/) | `prs` | Homepage | `https://prs-ks.com/` |
| [Pulse Electronics](https://pulse-ks.com/Platform/Articles/Search?q=laptop) | `pulse` | HTML | `https://pulse-ks.com/Platform/Articles/Search?q={q}` |
| [RetroKosova](https://www.instagram.com/retrokosova/) | `retrokosova` | Instagram | `https://www.instagram.com/retrokosova/` |
| [Rimida](https://rimida.com/?s=tv&post_type=product) | `rimida` | HTML | `https://rimida.com/?s={q}&post_type=product` |
| [R-Mall](https://rmall.shop/?s=kufje&post_type=product) | `rmall` | HTML | `https://rmall.shop/?s={q}&post_type=product` |
| [ShopAZ](https://shopaz.com/al/search?q=logitech) | `shopaz` | JSON API | `https://shopaz.com/api/search?query={q}` |
| [Shporta](https://shporta.shop/?s=kufje&post_type=product) | `shporta` | HTML | `https://shporta.shop/?s={q}&post_type=product` |
| [Shqip Zone](https://shqipzoneks.com/search?q=logitech) | `shqipzone` | JSON suggestions | `https://shqipzoneks.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Smart Point Pejë](https://www.instagram.com/smartpointpeje/) | `smartpointpeje` | Instagram | `https://www.instagram.com/smartpointpeje/` |
| [Soltech](https://soltech-ks.com/search?q=logitech) | `soltech` | Browser search | `https://soltech-ks.com/search?q={q}` |
| [Sonata Music Store](https://sonatamusicstore.com/?s=kufje&post_type=product) | `sonata` | HTML | `https://sonatamusicstore.com/?s={q}&post_type=product` |
| [Startech24](https://startech24.com/produktet?kerko=logitech) | `startech` | HTML | `https://startech24.com/produktet?kerko={q}` |
| [Stuhia Store](https://www.stuhia.store/search?q=logitech) | `stuhia` | JSON suggestions | `https://www.stuhia.store/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Techcom](https://techcom-ks.com/catalog?q=laptop) | `techcom` | HTML | `https://techcom-ks.com/catalog?q={q}` |
| [TechGate](https://techgate-ks.com/?s=samsung&post_type=product) | `techgate` | HTML | `https://techgate-ks.com/?s={q}&post_type=product` |
| [TechKosova](https://www.techkosova.com/search?q=kufje) | `techkosova` | JSON suggestions | `https://www.techkosova.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Teknotik](https://teknotik-ks.com/?s=beko&post_type=product) | `teknotik` | HTML | `https://teknotik-ks.com/?s={q}&post_type=product` |
| [TelefoniYT](https://telefoniyt.com/market) | `telefoniyt` | Homepage | `https://telefoniyt.com/market` |
| [Telika](https://telika.net/search?q=logitech) | `telika` | JSON suggestions | `https://telika.net/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Tipton Electronics](https://tipton-ks.com/search?q=logitech) | `tipton` | JSON suggestions | `https://tipton-ks.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Win KS](https://win-ks.com/search?q=logitech) | `win` | JSON suggestions | `https://win-ks.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [WishByTech](https://www.wishbytech.com/?s=logitech&post_type=product) | `wishbytech` | HTML | `https://www.wishbytech.com/?s={q}&post_type=product` |
| [X Computer Shop](https://xcomputershop.com/search?q=logitech) | `xcomputer` | HTML | `https://xcomputershop.com/search?q={q}` |
| [Xiaomi Store Kosova](https://www.xiaomistoreks.com/products) | `xiaomistore` | Homepage | `https://www.xiaomistoreks.com/products` |
| [Xito Computers](https://xitoshop.com/search?q=logitech) | `xito` | JSON suggestions | `https://xitoshop.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Zgatar Electronics](https://www.zgatar.com/) | `zgatar` | Homepage | `https://www.zgatar.com/` |
| [Zone Mobile](https://www.instagram.com/zoneprishtine/) | `zonemobile` | Instagram | `https://www.instagram.com/zoneprishtine/` |
