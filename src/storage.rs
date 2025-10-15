use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub price_cents: u64,
    pub tags: Vec<String>,
}

pub struct Storage;

impl Storage {
    pub fn load_products_from_jsonl(path: &std::path::Path) -> anyhow::Result<Vec<Product>> {
        let f = File::open(path)?;
        let reader = BufReader::new(f);
        let mut out = Vec::new();
        for line in reader.lines() {
            let l = line?;
            if l.trim().is_empty() { continue; }
            let p: Product = serde_json::from_str(&l)?;
            out.push(p);
        }
        Ok(out)
    }
}
