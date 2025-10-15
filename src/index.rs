use std::collections::HashMap;
use crate::storage::Product;

#[derive(Debug, Default, Clone)]
pub struct InvertedIndex {
    // token -> list of (product_id, term_freq)
    pub postings: HashMap<String, Vec<(u64, u32)>>,
}

impl InvertedIndex {
    pub fn new() -> Self { Self { postings: HashMap::new() } }

    pub fn add(&mut self, token: String, product_id: u64) {
        let entry = self.postings.entry(token).or_default();
        if let Some((_id, freq)) = entry.iter_mut().find(|(id, _)| *id == product_id) {
            *freq += 1;
        } else {
            entry.push((product_id, 1));
        }
    }

    pub fn build(&mut self, products: &[Product]) {
        // Implementação serial simples
        for p in products {
            let tokens = tokenize(p);
            for t in tokens {
                self.add(t, p.id);
            }
        }
    }

    pub fn lookup(&self, token: &str) -> Option<&Vec<(u64, u32)>> {
        self.postings.get(token)
    }
}

fn tokenize(p: &Product) -> Vec<String> {
    let mut s = String::new();
    s.push_str(&p.name);
    s.push(' ');
    s.push_str(&p.brand);
    s.push(' ');
    s.push_str(&p.category);
    for tag in &p.tags {
        s.push(' ');
        s.push_str(tag);
    }
    // normalização básica
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|tok| !tok.is_empty())
        .map(|t| t.to_string())
        .collect()
}
