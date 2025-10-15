🧭 Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

📖 Descrição do Projeto

O MegaStore Search é um sistema de busca desenvolvido em Rust para
otimizar a recuperação de produtos em grandes catálogos de e-commerce.
A proposta é fornecer buscas rápidas, relevantes e escaláveis mesmo em
catálogos com milhões de itens, utilizando estruturas de dados
otimizadas (como tabelas hash e grafos) e algoritmos de busca
paralelizáveis. ⚡

O sistema combina um índice invertido baseado em hash para buscas
textuais (por nome, marca, categoria e tags) com um grafo de
similaridade entre produtos, permitindo recomendações contextuais
baseadas em conexões semânticas (mesma marca, categoria, etc.). 🔍

------------------------------------------------------------------------

🛠️ Tecnologias Utilizadas

- Linguagem: Rust 🦀
- Gerenciador de dependências: Cargo 📦
- Crates principais: serde, serde_json, petgraph, rayon, anyhow, log, env_logger
- Ferramentas de teste: cargo test 🧪
- Containerização: Docker 🐳 + Docker Compose

------------------------------------------------------------------------

⚙️ Instruções de Execução

🔧 Execução local (sem Docker)

1. Clone o repositório:
   git clone https://github.com/gdelgado-coder/megastore-search.git
   cd megastore-search
2. Compile o projeto em modo release: cargo build --release
3. Execute o sistema de busca: cargo run --release 🚀

------------------------------------------------------------------------

🐳 Execução com Docker e Docker Compose

1. Construa e execute o container:
   ./install.sh
2. Acesse no navegador: http://localhost:5000 🌐
3. Para encerrar: docker compose down

------------------------------------------------------------------------

🧪 Instruções de Teste

- Executar todos os testes: cargo test
- Executar com saída detalhada: cargo test -- --nocapture

------------------------------------------------------------------------

🔍 Exemplos de Uso

Entrada de exemplo (`data/sample_products.jsonl`):

{"id":1,"name":"Fone Bluetooth X100","brand":"SoundCorp","category":"Acessórios","price_cents":19900,"tags":["bluetooth","fone"],"description":""}

Consulta via web: "fone bluetooth"  
Saída esperada:

Resultados para query 'fone bluetooth':  
1️⃣ - Fone Bluetooth X100 (SoundCorp): 19900 centavos  
2️⃣ - Fone Bluetooth X200 (SoundCorp): 24900 centavos

------------------------------------------------------------------------

🧩 Arquitetura do Sistema

src/  
├── main.rs  
├── lib.rs  
├── index.rs  
├── graph.rs  
├── search.rs  
└── storage.rs

------------------------------------------------------------------------

🧮 Algoritmos e Estruturas de Dados Utilizados

- HashMap (índice invertido) 🗂️  
- Lista de Postings (Vec<(u64, u32)>)  
- Grafo Não-Direcionado (UnGraphMap<u64, f32>)  
- Tokenização e ranking por TF + similaridade no grafo  

------------------------------------------------------------------------

🚀 Considerações sobre Desempenho e Escalabilidade

- Indexação linear (O(n))  
- Consultas sub-lineares (hash lookup)  
- Suporte a paralelismo com rayon ⚡  
- Possível integração com RedisGraph ou Neo4j  

------------------------------------------------------------------------

🤝 Contribuições

1. Fork o projeto 🍴  
2. Crie uma branch  
3. Commit e envie PR ✉️

------------------------------------------------------------------------

📜 Licença

MIT License 📝

