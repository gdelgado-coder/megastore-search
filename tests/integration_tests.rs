use megastore_search::{storage::Product, graph::ProductGraph};

#[test]
fn basic_graph_build() {
    let a = Product { id: 1, name: "A".into(), brand: "B1".into(), category: "C1".into(), price_cents: 100, tags: vec![] };
    let b = Product { id: 2, name: "B".into(), brand: "B1".into(), category: "C2".into(), price_cents: 200, tags: vec![] };
    let mut g = ProductGraph::new();
    g.build(&[a, b]);
    let neigh = g.neighbors(1);
    assert!(neigh.len() >= 1);
}
