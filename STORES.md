# Kosovo electronics storefronts

The store name opens a sample search or the home page. Replace `{q}` with a URL-encoded query. All automatic requests use GET. These are public storefront routes and may change without notice.

| Shop | CLI ID | Source | Request template |
|---|---|---|---|
| [75Mall](https://www.75mall.com/index.php?dispatch=products.search&search_performed=Y&pfull=Y&pname=Y&q=HS65) | `75mall` | HTML | `https://www.75mall.com/index.php?dispatch=products.search&search_performed=Y&pfull=Y&pname=Y&q={q}` |
| [Aztech](https://aztechonline.com/categorysearch?category=&term=logitech) | `aztech` | HTML | `https://aztechonline.com/categorysearch?category=&term={q}` |
| [Beta Tech](https://betatech-ks.net/search?q=logitech) | `betatech` | JSON suggestions | `https://betatech-ks.net/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [B Mobile](https://www.b-mobile.shop/?query=samsung) | `bmobile` | HTML | `https://www.b-mobile.shop/?query={q}` |
| [Buton](https://butonks.com/kerko/?q=logitech) | `buton` | HTML | `https://butonks.com/kerko/?q={q}` |
| [DarTech](https://dartech-ks.com/search?q=logitech) | `dartech` | JSON suggestions | `https://dartech-ks.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Darty Kosova](https://www.dartyks.com/search?q=samsung) | `darty` | HTML | `https://www.dartyks.com/search?q={q}` |
| [DaysTech](https://daystech-ks.com/?s=logitech&post_type=product) | `daystech` | HTML | `https://daystech-ks.com/?s={q}&post_type=product` |
| [Foleja](https://www.foleja.com/search?search=logitech) | `foleja` | HTML | `https://www.foleja.com/search?search={q}` |
| [Game Star](https://gamestar-ks.com/?s=logitech&post_type=product) | `gamestar` | HTML | `https://gamestar-ks.com/?s={q}&post_type=product` |
| [Gjirafa50](https://gjirafa50.com/search?q=logitech) | `gjirafa50` | HTML | `https://gjirafa50.com/search?q={q}` |
| [GjirafaMall](https://gjirafamall.com/search?q=logitech) | `gjirafamall` | HTML | `https://gjirafamall.com/search?q={q}` |
| [Kubik Mall](https://www.kubikmall.com/kerko/?q=logitech) | `kubik` | HTML | `https://www.kubikmall.com/kerko/?q={q}` |
| [Macinto](https://www.macintoks.com/search?q=logitech) | `macinto` | Browser search | `https://www.macintoks.com/search?q={q}` |
| [Mana Mobile](https://www.manamobilestore.com/) | `mana` | Homepage | `https://www.manamobilestore.com/` |
| [Mobishop Drini](https://www.mobishopdrini.com/) | `mobishopdrini` | Homepage | `https://www.mobishopdrini.com/` |
| [Neptun Kosova](https://www.neptun-ks.com/search-product-result.nspx?q=samsung) | `neptun` | Browser search | `https://www.neptun-ks.com/search-product-result.nspx?q={q}` |
| [Point Computers](https://point-computers.com/category?q=logitech) | `point` | JSON suggestions | `https://point-computers.com/pc-api/index.php?p=/suggest&q={q}` |
| [PRO IT Computers](https://www.proit-ks.com/search?q=logitech) | `proit` | Browser search | `https://www.proit-ks.com/search?q={q}` |
| [Pro Mobile](https://www.promobile-ks.com/shop?search=samsung) | `promobile` | HTML | `https://www.promobile-ks.com/shop?search={q}` |
| [Shqip Zone](https://shqipzoneks.com/search?q=logitech) | `shqipzone` | JSON suggestions | `https://shqipzoneks.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Startech24](https://startech24.com/produktet?kerko=logitech) | `startech` | HTML | `https://startech24.com/produktet?kerko={q}` |
| [Stuhia Store](https://www.stuhia.store/search?q=logitech) | `stuhia` | JSON suggestions | `https://www.stuhia.store/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [TechGate](https://techgate-ks.com/?s=samsung&post_type=product) | `techgate` | HTML | `https://techgate-ks.com/?s={q}&post_type=product` |
| [Telika](https://telika.net/search?q=logitech) | `telika` | JSON suggestions | `https://telika.net/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [Win KS](https://win-ks.com/search?q=logitech) | `win` | JSON suggestions | `https://win-ks.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
| [WishByTech](https://www.wishbytech.com/?s=logitech&post_type=product) | `wishbytech` | HTML | `https://www.wishbytech.com/?s={q}&post_type=product` |
| [X Computer Shop](https://xcomputershop.com/search?q=logitech) | `xcomputer` | HTML | `https://xcomputershop.com/search?q={q}` |
| [Xito Computers](https://xitoshop.com/search?q=logitech) | `xito` | JSON suggestions | `https://xitoshop.com/search/suggest.json?q={q}&resources%5Btype%5D=product&resources%5Blimit%5D=10` |
