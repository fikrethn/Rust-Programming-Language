// ============================================================================
// Module 11: Rust for AI & Machine Learning (Zero External Dependencies!)
// Demonstrates:
//   1. Mini LLM Tokenizer (Encode / Decode)
//   2. Vector Embeddings & Cosine Similarity Search (RAG Core)
//   3. Softmax Token Sampler & Trainable Neural Perceptron
// Run with: cargo run -p rust-for-ai-and-ml
// ============================================================================

use std::collections::HashMap;

// ----------------------------------------------------------------------------
// 1. MINI TOKENIZER (Text <-> Integer Token IDs)
// ----------------------------------------------------------------------------
struct MiniTokenizer {
    word_to_id: HashMap<String, u32>,
    id_to_word: Vec<String>,
}

impl MiniTokenizer {
    fn from_corpus(corpus: &[&str]) -> Self {
        let mut tokenizer = Self {
            word_to_id: HashMap::new(),
            id_to_word: Vec::new(),
        };
        tokenizer.register("<unk>"); // ID 0 = Unknown token fallback
        for line in corpus {
            for word in line.split_whitespace() {
                tokenizer.register(&word.to_lowercase());
            }
        }
        tokenizer
    }

    fn register(&mut self, token: &str) {
        if !self.word_to_id.contains_key(token) {
            let id = self.id_to_word.len() as u32;
            self.word_to_id.insert(token.to_string(), id);
            self.id_to_word.push(token.to_string());
        }
    }

    fn encode(&self, text: &str) -> Vec<u32> {
        text.split_whitespace()
            .map(|w| *self.word_to_id.get(&w.to_lowercase()).unwrap_or(&0))
            .collect()
    }

    fn decode(&self, ids: &[u32]) -> String {
        ids.iter()
            .map(|&id| {
                self.id_to_word
                    .get(id as usize)
                    .map(String::as_str)
                    .unwrap_or("<unk>")
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

// ----------------------------------------------------------------------------
// 2. COSINE SIMILARITY & SOFTMAX (Embeddings & LLM Output Probabilities)
// ----------------------------------------------------------------------------
fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn l2_norm(v: &[f32]) -> f32 {
    dot_product(v, v).sqrt()
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let denom = l2_norm(a) * l2_norm(b);
    if denom == 0.0 {
        0.0
    } else {
        dot_product(a, b) / denom
    }
}

/// Numerically stable Softmax turning raw LLM logits into probabilities summing to 1.0!
fn softmax(logits: &[f32]) -> Vec<f32> {
    let max_val = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = logits.iter().map(|&x| (x - max_val).exp()).collect();
    let total: f32 = exps.iter().sum();
    exps.into_iter().map(|e| e / total).collect()
}

// ----------------------------------------------------------------------------
// 3. TRAINABLE NEURAL PERCEPTRON (Sigmoid + Gradient Descent)
// ----------------------------------------------------------------------------
struct Perceptron {
    weights: [f32; 2],
    bias: f32,
}

impl Perceptron {
    fn new() -> Self {
        Self {
            weights: [0.1, -0.1],
            bias: 0.0,
        }
    }

    fn sigmoid(z: f32) -> f32 {
        1.0 / (1.0 + (-z).exp())
    }

    fn predict_prob(&self, x: [f32; 2]) -> f32 {
        let z = self.weights[0] * x[0] + self.weights[1] * x[1] + self.bias;
        Self::sigmoid(z)
    }

    fn train(&mut self, dataset: &[([f32; 2], f32)], learning_rate: f32, epochs: usize) {
        for epoch in 1..=epochs {
            let mut total_sq_error = 0.0;
            for &(inputs, target) in dataset {
                let pred = self.predict_prob(inputs);
                let error = pred - target;
                total_sq_error += error * error;

                self.weights[0] -= learning_rate * error * inputs[0];
                self.weights[1] -= learning_rate * error * inputs[1];
                self.bias -= learning_rate * error;
            }
            if epoch == 1 || epoch == epochs / 2 || epoch == epochs {
                let mse = total_sq_error / dataset.len() as f32;
                println!("   Epoch {epoch:>3}/{epochs} -> Mean Squared Error: {mse:.5}");
            }
        }
    }
}

fn main() {
    println!("=== 🤖 Module 11: Rust for AI & Machine Learning ===\n");

    // Demo 1: Tokenizer
    println!("1️⃣ Mini LLM Tokenizer:");
    let corpus = [
        "rust powers fast ai engines",
        "safe memory makes fast inference",
    ];
    let tokenizer = MiniTokenizer::from_corpus(&corpus);
    let prompt = "Rust makes ultra fast AI";
    let token_ids = tokenizer.encode(prompt);
    println!("   Input text : \"{prompt}\"");
    println!("   Token IDs  : {token_ids:?}  (0 = <unk>)");
    println!("   Decoded    : \"{}\"\n", tokenizer.decode(&token_ids));

    // Demo 2: Cosine Similarity Vector Search
    println!("2️⃣ Semantic Vector Search (Cosine Similarity):");
    let query_vec = [0.90_f32, 0.05, 0.85];
    let docs = [
        ("Rust Borrow Checker & SIMD Guide", [0.95_f32, 0.02, 0.70]),
        ("Homemade Lasagna Recipe", [0.05_f32, 0.98, 0.01]),
        ("Candle Pure-Rust LLM Inference", [0.88_f32, 0.01, 0.96]),
    ];
    for (title, emb) in &docs {
        println!(
            "   Score {:>6.3} -> {title}",
            cosine_similarity(&query_vec, emb)
        );
    }

    // Demo 3: Softmax Next-Token Probabilities
    let next_token_candidates = ["rust", "python", "banana"];
    let raw_logits = [3.2_f32, 1.8, -1.5];
    let probs = softmax(&raw_logits);
    println!("\n3️⃣ LLM Next-Token Softmax Probabilities:");
    for (word, prob) in next_token_candidates.iter().zip(probs.iter()) {
        println!("   Token '{word:<6}' -> {:>5.1}%", prob * 100.0);
    }

    // Demo 4: Neural Perceptron Training
    println!("\n4️⃣ Training a Neural Perceptron (Learning Logical AND):");
    let and_dataset = [
        ([0.0, 0.0], 0.0),
        ([0.0, 1.0], 0.0),
        ([1.0, 0.0], 0.0),
        ([1.0, 1.0], 1.0),
    ];
    let mut neuron = Perceptron::new();
    neuron.train(&and_dataset, 0.5, 400);

    println!("\n   Trained Neuron Predictions:");
    for &(inputs, expected) in &and_dataset {
        let prob = neuron.predict_prob(inputs);
        let class = i32::from(prob >= 0.5);
        println!(
            "   Input {inputs:?} -> Prob: {prob:.3} | Predicted: {class} (Expected: {})",
            expected as i32
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn softmax_sums_to_one() {
        let probs = softmax(&[2.0, 1.0, 0.1]);
        let sum: f32 = probs.iter().sum();
        assert!((sum - 1.0).abs() < 1e-6);
        assert!(probs[0] > probs[1] && probs[1] > probs[2]);
    }

    #[test]
    fn perceptron_learns_and_gate() {
        let data = [
            ([0.0, 0.0], 0.0),
            ([0.0, 1.0], 0.0),
            ([1.0, 0.0], 0.0),
            ([1.0, 1.0], 1.0),
        ];
        let mut p = Perceptron::new();
        p.train(&data, 0.5, 500);
        assert!(p.predict_prob([0.0, 1.0]) < 0.15);
        assert!(p.predict_prob([1.0, 1.0]) > 0.85);
    }
}
