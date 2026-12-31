use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use kosovo_electronics::{
    Offer, client, search,
    stores::{Adapter, STORES, Store},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Parser)]
#[command(version, about = "Compare Kosovo electronics listings in euros")]
struct Cli {
    /// Store IDs, separated by commas. Defaults to all stores.
    #[arg(short, long, global = true, value_delimiter = ',')]
    store: Vec<String>,
    /// Emit JSON instead of human-readable text.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Show supported shops and the URL templates used to search them.
    Stores,
    /// Print browser links, including manual-only shops.
    Links { query: String },
    /// Fetch one result page or suggestion list per automated shop.
    Search {
        query: String,
        #[arg(long)]
        include_unavailable: bool,
        /// Exclude titles containing these strings, separated by commas.
        #[arg(long, value_delimiter = ',')]
        exclude: Vec<String>,
        /// Append returned offers and a Unix timestamp to a local JSONL file.
        #[arg(long)]
        record: Option<PathBuf>,
    },
    /// Show the range of prices seen per product URL in a local log.
    History { file: PathBuf },
}

#[derive(Serialize, Deserialize)]
struct Sample {
    observed_at: u64,
    #[serde(flatten)]
    offer: Offer,
}

#[derive(Serialize)]
struct History {
    latest: Sample,
    low_cents: u64,
    high_cents: u64,
    samples: usize,
}
fn history(reader: impl BufRead, stores: &[&Store]) -> Result<Vec<History>> {
    let mut rows = BTreeMap::new();
    for (i, line) in reader.lines().enumerate() {
        let sample: Sample = serde_json::from_str(&line?)
            .with_context(|| format!("invalid history on line {}", i + 1))?;
        if !stores.iter().any(|s| s.id == sample.offer.store) {
            continue;
        }
        let key = (sample.offer.store.clone(), sample.offer.url.clone());
        let value = sample.offer.price_cents;
        rows.entry(key)
            .and_modify(|row: &mut History| {
                row.low_cents = row.low_cents.min(value);
                row.high_cents = row.high_cents.max(value);
                row.samples += 1;
                if sample.observed_at >= row.latest.observed_at {
                    row.latest = Sample {
                        observed_at: sample.observed_at,
                        offer: sample.offer.clone(),
                    };
                }
            })
            .or_insert(History {
                latest: sample,
                low_cents: value,
                high_cents: value,
                samples: 1,
            });
    }
    Ok(rows.into_values().collect())
}

fn record(path: &Path, items: &[Offer]) -> Result<()> {
    let mut file = OpenOptions::new().append(true).create(true).open(path)?;
    let observed_at = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    for offer in items {
        writeln!(
            file,
            "{}",
            serde_json::to_string(&Sample {
                observed_at,
                offer: offer.clone()
            })?
        )?;
    }
    Ok(())
}

fn money(cents: u64) -> String {
    format!("€{}.{:02}", cents / 100, cents % 100)
}
fn normalized(s: &str) -> String {
    s.to_lowercase().replace('ë', "e").replace('ç', "c")
}
fn fetch(
    stores: &[&Store],
    q: &str,
    include_unavailable: bool,
    exclude: &[String],
) -> Result<Vec<Offer>> {
    let http = client()?;
    let mut results = Vec::new();
    let mut successes = 0;
    let automated: Vec<_> = stores
        .iter()
        .copied()
        .filter(|s| s.adapter != Adapter::Link)
        .collect();
    ensure!(
        !automated.is_empty(),
        "manual shops only, try the links command"
    );
    let query = normalized(q);
    for group in automated.chunks(5) {
        std::thread::scope(|scope| {
            let tasks: Vec<_> = group
                .iter()
                .map(|store| (*store, scope.spawn(|| search(&http, store, q))))
                .collect();
            for (store, task) in tasks {
                match task.join().expect("search worker panicked") {
                    Err(error) => eprintln!("{}: {error:#}", store.id),
                    Ok(rows) => {
                        successes += 1;
                        if rows.is_empty() {
                            eprintln!("{}: no recognizable listings", store.id);
                        }
                        results.extend(rows.into_iter().filter(|row| {
                            let title = normalized(&row.title);
                            (include_unavailable || row.available != Some(false))
                                && !exclude.iter().any(|word|title.contains(&normalized(word)))
                                // 75Mall also matches model numbers in descriptions.
                                && (store.adapter==Adapter::Mall75 || query.split_whitespace().all(|word| title.contains(word)))
                        }));
                    }
                }
            }
        });
    }
    ensure!(successes > 0, "all automated searches failed");
    results.sort_by_key(|r| r.price_cents);
    Ok(results)
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    for id in &cli.store {
        ensure!(
            STORES.iter().any(|s| s.id == id),
            "unknown store {id}, try stores"
        )
    }
    let stores: Vec<_> = STORES
        .iter()
        .filter(|s| cli.store.is_empty() || cli.store.iter().any(|id| id == s.id))
        .collect();
    match cli.command {
        Command::Stores => {
            let mut list = Vec::new();
            for s in stores {
                let endpoint = (s.adapter != Adapter::Link).then(|| s.template(true));
                if cli.json {
                    list.push(serde_json::json!({"id":s.id,"name":s.name,"adapter":s.adapter,"browser":s.template(false),"endpoint":endpoint}));
                } else {
                    println!(
                        "{:<15} {:<20} {:?}\n  {}",
                        s.id,
                        s.name,
                        s.adapter,
                        endpoint.unwrap_or_else(|| s.template(false))
                    )
                }
            }
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&list)?)
            }
        }
        Command::Links { query } => {
            ensure!(!query.trim().is_empty(), "empty query");
            let links: BTreeMap<_, _> = stores
                .iter()
                .map(|s| (s.id, s.url(&query, false).to_string()))
                .collect();
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&links)?)
            } else {
                for (id, url) in links {
                    println!("{id:<15} {url}")
                }
            }
        }
        Command::Search {
            query,
            include_unavailable,
            exclude,
            record: path,
        } => {
            let q = query.trim();
            ensure!(!q.is_empty(), "empty query");
            let items = fetch(&stores, q, include_unavailable, &exclude)?;
            if let Some(path) = path {
                record(&path, &items)?
            }
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&items)?)
            } else {
                if items.is_empty() {
                    eprintln!("No matches. Try a shorter brand name or the links command.")
                }
                for r in items {
                    let stock = match r.available {
                        Some(true) => "in stock",
                        Some(false) => "sold out",
                        None => "check stock",
                    };
                    let reference = r
                        .reference_cents
                        .map(|v| format!(" · shop reference {}", money(v)))
                        .unwrap_or_default();
                    println!(
                        "{}  {}  {}  [{}{}]\n  {}",
                        money(r.price_cents),
                        r.store,
                        r.title,
                        stock,
                        reference,
                        r.url
                    );
                }
            }
        }
        Command::History { file } => {
            let rows = history(BufReader::new(File::open(file)?), &stores)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&rows)?)
            } else {
                for row in rows {
                    let r = row.latest.offer;
                    println!(
                        "{}  {}  {}  [observed {}–{} across {} samples]\n  {}",
                        money(r.price_cents),
                        r.store,
                        r.title,
                        money(row.low_cents),
                        money(row.high_cents),
                        row.samples,
                        r.url
                    )
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_uses_only_observed_prices_and_orders_by_timestamp() {
        let sample = |time, price| {
            serde_json::json!({"observed_at":time,"store":"75mall","url":"https://www.75mall.com/p","title":"Headset","price_cents":price,"reference_cents":14990,"available":true}).to_string()
        };
        let lines = [sample(11, 5550), sample(10, 6990)].join("\n");
        let rows = history(lines.as_bytes(), &[&STORES[0]]).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].samples, 2);
        assert_eq!(rows[0].low_cents, 5550);
        assert_eq!(rows[0].high_cents, 6990);
        assert_eq!(rows[0].latest.offer.price_cents, 5550);
        assert!(history("invalid".as_bytes(), &[]).is_err());
    }
}
