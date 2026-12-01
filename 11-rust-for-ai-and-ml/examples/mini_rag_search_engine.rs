// ============================================================================
// Hands-On AI Example: Mini RAG (Retrieval-Augmented Generation) Search Engine
// Builds a real vocabulary vector index over knowledge-base articles and
// retrieves the Top-K most relevant passages for user questions!
// Run with: cargo run -p rust-for-ai-and-ml --example mini_rag_search_engine
// ============================================================================

use std::collections::HashMap;

struct VectorStore<'a> {
    vocab: HashMap<String, usize>,
    documents: Vec<(&'a str, Vec<f32>)>,
}

impl<'a> VectorStore<'a> {
    fn build(raw_docs: &[&'a str]) -> Self {
        let mut vocab = HashMap::new();
        for doc in raw_docs {
            for token in Self::clean_tokens(doc) {
                let next_idx = vocab.len();
                vocab.entry(token).or_insert(next_idx);
            }
        }

        let mut store = Self {
            vocab,
            documents: Vec::new(),
        };
        for &doc in raw_docs {
            let vec = store.embed_text(doc);
            store.documents.push((doc, vec));
        }
        store
    }

    fn clean_tokens(text: &str) -> Vec<String> {
        let stop_words = [
            "the", "is", "a", "an", "in", "to", "for", "and", "of", "how", "do",
        ];
        text.split_whitespace()
            .map(|w| {
                w.chars()
                    .filter(|c| c.is_alphanumeric())
                    .flat_map(|c| c.to_lowercase())
                    .collect::<String>()
            })
            .filter(|w| !w.is_empty() && !stop_words.contains(&w.as_str()))
            .collect()
    }

    /// Converts any sentence into a normalized L2 unit vector over `self.vocab`!
    fn embed_text(&self, text: &str) -> Vec<f32> {
        let mut vec = vec![0.0_f32; self.vocab.len()];
        for token in Self::clean_tokens(text) {
            if let Some(&idx) = self.vocab.get(&token) {
                vec[idx] += 1.0;
            }
        }
        let norm: f32 = vec.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for x in &mut vec {
                *x /= norm;
            }
        }
        vec
    }

    fn top_k(&self, query: &str, k: usize) -> Vec<(f32, &'a str)> {
        let q_vec = self.embed_text(query);
        let mut scored: Vec<(f32, &'a str)> = self
            .documents
            .iter()
            .map(|(doc, d_vec)| {
                let dot: f32 = q_vec.iter().zip(d_vec.iter()).map(|(a, b)| a * b).sum();
                (dot, *doc)
            })
            .collect();

        scored.sort_by(|a, b| b.0.total_cmp(&a.0));
        scored.into_iter().take(k).collect()
    }
}

fn main() {
    println!("============================================================");
    println!("🔎 Mini RAG Vector Search Engine (Pure Rust, Zero Crates!)");
    println!("============================================================\n");

    let knowledge_base = [
        "Cargo test runs all unit tests and documentation examples automatically.",
        "Ownership and the borrow checker free heap memory without a garbage collector.",
        "Arc and Mutex allow multiple CPU threads to share mutable state safely.",
        "Candle and Burn run neural network tensors and LLM weights natively in Rust.",
        "Fresh sourdough bread bakes best in a preheated Dutch oven at 230 Celsius.",
    ];

    let store = VectorStore::build(&knowledge_base);
    println!(
        "Indexed {} documents across {}-dimensional vocabulary space.\n",
        store.documents.len(),
        store.vocab.len()
    );

    let questions = [
        "How do threads share mutable state safely?",
        "Which frameworks run LLM neural weights in Rust?",
    ];

    for q in questions {
        println!("❓ User Question: \"{q}\"");
        for (rank, (score, passage)) in store.top_k(q, 2).into_iter().enumerate() {
            println!(
                "   #{rank_num} [sim={score:.3}] -> {passage}",
                rank_num = rank + 1
            );
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retrieves_relevant_rust_passage_first() {
        let docs = [
            "Ownership frees memory without garbage collector",
            "Chocolate chip cookies bake in twelve minutes",
        ];
        let store = VectorStore::build(&docs);
        let hits = store.top_k("memory garbage collector", 1);
        assert!(hits[0].1.contains("Ownership"));
        assert!(hits[0].0 > 0.5);
    }
}
