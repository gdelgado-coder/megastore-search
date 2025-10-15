use std::env;
use std::process;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, serde::Deserialize)]
struct Product {
    id: u32,
    name: String,
    brand: String,
    category: String,
    price_cents: u32,
    tags: Vec<String>,
    description: String,
}

fn search_file(path: &str, query: &str) -> Vec<Product> {
    let file = File::open(path).expect("Não foi possível abrir o arquivo");
    let reader = BufReader::new(file);

    let mut results = Vec::new();
    for line in reader.lines() {
        let line = line.expect("Erro ao ler linha");
        let product: Product = serde_json::from_str(&line).expect("Erro ao deserializar JSON");

        let haystack = format!(
            "{} {} {} {}",
            product.name, product.brand, product.category, product.tags.join(" ")
        )
        .to_lowercase();

        if haystack.contains(&query.to_lowercase()) {
            results.push(product);
        }
    }

    results
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Uso: {} <caminho_para_arquivo_jsonl> [query]", args[0]);
        process::exit(1);
    }

    let path = &args[1];

    if args.len() >= 3 {
        let query = args[2..].join(" ");
        let results = search_file(path, &query);

        if results.is_empty() {
            println!("Nenhum resultado para '{}'", query);
        } else {
            println!("Resultados para query '{}':", query);
            for product in results {
                println!(
                    "{} - {} ({}): {} centavos",
                    product.id, product.name, product.brand, product.price_cents
                );
            }
        }
    } else {
        // modo interativo
        loop {
            println!("Digite sua query:");
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).expect("Erro ao ler input");
            let input = input.trim();
            if input.is_empty() {
                break;
            }

            let results = search_file(path, input);

            if results.is_empty() {
                println!("Nenhum resultado para '{}'", input);
            } else {
                println!("Resultados para query '{}':", input);
                for product in results {
                    println!(
                        "{} - {} ({}): {} centavos",
                        product.id, product.name, product.brand, product.price_cents
                    );
                }
            }
        }
    }
}
