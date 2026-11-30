# 🤖 Module 11: Rust for Artificial Intelligence & Machine Learning

<div align="center">

[⬅️ Previous: 10 Smart Pointers & Concurrency](../10-smart-pointers-and-concurrency/README.md) • [🏠 Home](../README.md) • [➡️ Next: 12 Capstone Mini-Project](../12-capstone-mini-project/README.md)

![Focus: AI & ML](https://img.shields.io/badge/Focus-AI%20%26%20ML%20Engineering-8957e5?style=flat-square)
![Zero Dependencies](https://img.shields.io/badge/Dependencies-Zero%20(Pure%20Rust!)-2ea043?style=flat-square)

</div>

---

## 🚀 Why AI Infrastructure Loves Rust

Every modern AI system — from ChatGPT-style LLMs to RAG search engines — executes three ultra-intensive operations millions of times per second:

```mermaid
flowchart LR
    T["1️⃣ Tokenization\nText -> Integer IDs\n(e.g. HF `tokenizers`)"] --> V["2️⃣ Vector Embeddings\nCosine Similarity Search\n(e.g. `Qdrant`, `LanceDB`)"]
    V --> N["3️⃣ Neural Forward & Training\nWeights · Inputs + Bias\n(e.g. `Candle`, `Burn`)"]
```

Why do top AI teams write these layers in **Rust** instead of pure Python?
- **No Garbage Collector pauses** during real-time token streaming
- **Contiguous `Vec<f32>` memory layout** friendly to CPU caches & SIMD vectorization
- **Thread-safe parallelism** across all CPU cores without GIL contention
- **Single-binary deployment** to servers, browsers (Wasm), robots, and mobile devices

---

## 🧪 What You Will Run & Inspect in [`src/main.rs`](./src/main.rs)

To demystify AI completely, [`src/main.rs`](./src/main.rs) implements **all 3 pillars in pure, readable Rust** with **zero external libraries**:

### 1️⃣ Pillar 1: A Mini LLM Vocabulary Tokenizer
Neural networks cannot read raw letters — they read **integer token IDs**. Our `MiniTokenizer` builds a vocabulary (`HashMap<String, u32>`), encodes sentences into token IDs (`[2, 3, 4, 1]`), and decodes IDs right back to human text!

### 2️⃣ Pillar 2: Cosine Similarity (How RAG & Vector Databases Think!)
How does an AI search engine know *"Rust memory safety"* is closer to *"compiler borrow checker"* than to *"chocolate cake recipe"*? By representing meanings as **`f32` vectors** and computing the angle between them:

$$\text{Cosine Similarity}(\mathbf{a}, \mathbf{b}) = \frac{\mathbf{a} \cdot \mathbf{b}}{\|\mathbf{a}\| \, \|\mathbf{b}\|}$$

### 3️⃣ Pillar 3: A Trainable Neural Perceptron From Scratch
We build a real single-neuron classifier with **weights**, **bias**, a smooth **Sigmoid activation** $\sigma(z) = \frac{1}{1 + e^{-z}}$, and **Gradient Descent** training! Watch the loss drop over 400 epochs until it learns the logical `AND` gate on its own.

---

## 🌍 Ready for Production AI in Rust? Explore These Crates

| Crate | Use Case |
| :--- | :--- |
| **[`candle`](https://github.com/huggingface/candle)** | Hugging Face's minimalist pure-Rust ML & LLM framework (Llama, Whisper, BERT) |
| **[`burn`](https://github.com/tracel-ai/burn)** | Full deep-learning training & inference framework (WGPU, CUDA, Metal, NdArray) |
| **[`ort`](https://github.com/pykeio/ort)** | Run exported PyTorch/ONNX models at native speed in Rust |
| **[`tokenizers`](https://github.com/huggingface/tokenizers)** | Production BPE / WordPiece tokenizers used across the LLM industry |
| **[`pyo3`](https://github.com/PyO3/pyo3)** | Expose your fast Rust AI code directly as an importable Python package! |

---

## ▶️ Run the AI Showcase

```bash
cd 11-rust-for-ai-and-ml
cargo run
```

---

## 🧪 Mini Practice Challenges

1. Change the training labels in [`src/main.rs`](./src/main.rs) from logical `AND` `[0, 0, 0, 1]` to logical `OR` `[0, 1, 1, 1]` and watch the neuron learn completely new weights automatically!
2. Add a fourth document embedding to the vector search store and test your own query vector.

---

<div align="center">

[⬅️ Previous: 10 Smart Pointers & Concurrency](../10-smart-pointers-and-concurrency/README.md) • [🏠 Home](../README.md) • [➡️ Next: 12 Capstone Mini-Project](../12-capstone-mini-project/README.md)

</div>
