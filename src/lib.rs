use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub description: String,
}

pub struct Storage;

impl Storage {
    pub fn load_products_from_jsonl(path: &str) -> Result<Vec<Product>, Box<dyn std::error::Error>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut products = Vec::new();

        for line in reader.lines() {
            let line = line?;
            let product: Product = serde_json::from_str(&line)?;
            products.push(product);
        }

        Ok(products)
    }
}

pub struct InvertedIndex {
    pub index: HashMap<String, HashSet<u64>>,
}

impl InvertedIndex {
    pub fn new() -> Self {
        Self {
            index: HashMap::new(),
        }
    }

    pub fn add(&mut self, word: String, product_id: u64) {
        self.index.entry(word).or_insert_with(HashSet::new).insert(product_id);
    }

    pub fn build(&mut self, products: &[Product]) {
        for product in products {
            for word in product.name.split_whitespace() {
                self.add(word.to_lowercase(), product.id);
            }
        }
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<u64> {
        self.index
            .get(&query.to_lowercase())
            .map(|ids| ids.iter().cloned().take(limit).collect())
            .unwrap_or_default()
    }
}

pub struct ProductGraph {
    pub edges: HashMap<u64, HashSet<u64>>,
}

impl ProductGraph {
    pub fn new() -> Self {
        Self {
            edges: HashMap::new(),
        }
    }

    pub fn add_edge(&mut self, from: u64, to: u64) {
        self.edges.entry(from).or_insert_with(HashSet::new).insert(to);
    }

    pub fn build(&mut self, products: &[Product]) {
        for window in products.windows(2) {
            if let [a, b] = window {
                self.add_edge(a.id, b.id);
            }
        }
    }
}

pub struct Searcher {
    pub index: InvertedIndex,
    pub graph: ProductGraph,
    pub products_map: HashMap<u64, Product>,
}

impl Searcher {
    pub fn new(products: Vec<Product>) -> Self {
        let mut index = InvertedIndex::new();
        let mut graph = ProductGraph::new();
        let mut products_map = HashMap::new();

        for product in &products {
            products_map.insert(product.id, product.clone());
        }

        index.build(&products);
        graph.build(&products);

        Self {
            index,
            graph,
            products_map,
        }
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<Product> {
        let ids = self.index.search(query, limit);
        ids.into_iter()
            .filter_map(|id| self.products_map.get(&id).cloned())
            .collect()
    }
}
