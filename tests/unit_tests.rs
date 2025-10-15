use megastore_search::{storage::Product, index::InvertedIndex};

#[test]
fn index_tokenization_and_postings() {
    let p = Product {
        id: 1,
        name: "Fone Bluetooth X100".into(),
        brand: "SoundCorp".into(),
        category: "Acessórios".into(),
        price_cents: 19900,
        tags: vec!["bluetooth".into(), "fone".into()],
    };
    let mut idx = InvertedIndex::new();
    idx.build(&[p]);
    assert!(idx.lookup("bluetooth").is_some());
}
