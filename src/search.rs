use crate::graph::ProductGraph;

/// Estrutura que representa o sistema de busca
pub struct SearchEngine {
    pub graph: ProductGraph,
}

impl SearchEngine {
    /// Cria uma nova engine de busca
    pub fn new(graph: ProductGraph) -> Self {
        SearchEngine { graph }
    }

    /// Calcula um score simples para um produto baseado em vizinhos
    pub fn calculate_boost(&self, pid: u64) -> f32 {
        // Usa neighbors_with_weight para obter os vizinhos com pesos
        let boost: f32 = self.graph.neighbors_with_weight(pid)
            .iter()
            .map(|(_, w)| *w)
            .sum();
        boost
    }

    /// Busca produtos semelhantes baseado em um produto inicial
    pub fn search_similar(&self, pid: u64, top_n: usize) -> Vec<(u64, f32)> {
        let mut neighbors = self.graph.neighbors_with_weight(pid);
        // Ordena por peso decrescente
        neighbors.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        neighbors.into_iter().take(top_n).collect()
    }

    /// Busca produtos pelo id (exemplo simples)
    pub fn search_by_id(&self, pid: u64) -> Option<u64> {
        if self.graph.neighbors_with_weight(pid).is_empty() {
            None
        } else {
            Some(pid)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::ProductGraph;

    #[test]
    fn test_boost_calculation() {
        let mut g = ProductGraph::new();
        g.add_edge(1, 2, 1.5);
        g.add_edge(1, 3, 2.0);
        let engine = SearchEngine::new(g);
        let boost = engine.calculate_boost(1);
        assert_eq!(boost, 3.5);
    }

    #[test]
    fn test_search_similar() {
        let mut g = ProductGraph::new();
        g.add_edge(1, 2, 1.5);
        g.add_edge(1, 3, 2.0);
        let engine = SearchEngine::new(g);
        let results = engine.search_similar(1, 2);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0], (3, 2.0));
        assert_eq!(results[1], (2, 1.5));
    }

    #[test]
    fn test_search_by_id() {
        let mut g = ProductGraph::new();
        g.add_edge(1, 2, 1.5);
        let engine = SearchEngine::new(g);
        assert_eq!(engine.search_by_id(1), Some(1));
        assert_eq!(engine.search_by_id(3), None);
    }
}
