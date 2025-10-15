use petgraph::graphmap::UnGraphMap;

/// Estrutura que representa o grafo de produtos
pub struct ProductGraph {
    pub g: UnGraphMap<u64, f32>, // grafo não-direcionado, u64 = id do produto, f32 = peso
}

impl ProductGraph {
    /// Cria um novo grafo vazio
    pub fn new() -> Self {
        ProductGraph {
            g: UnGraphMap::new(),
        }
    }

    /// Adiciona uma aresta entre dois produtos
    pub fn add_edge(&mut self, id1: u64, id2: u64, weight: f32) {
        self.g.add_edge(id1, id2, weight);
    }

    /// Obtém os vizinhos de um produto com seus pesos
    pub fn neighbors_with_weight(&self, id: u64) -> Vec<(u64, f32)> {
        self.g
            .neighbors(id)
            .map(|nid| {
                // Corrigido: desreferencia o &f32 retornado por edge_weight
                let w = *self.g.edge_weight(id, nid).unwrap_or(&0.0);
                (nid, w)
            })
            .collect::<Vec<(u64, f32)>>()
    }

    /// Obtém o peso da aresta entre dois produtos
    pub fn edge_weight(&self, id1: u64, id2: u64) -> f32 {
        *self.g.edge_weight(id1, id2).unwrap_or(&0.0)
    }
}
