// ============================================================================
// Module 05: Collections — Vec<T>, String & HashMap<K, V>
// Run this file with: cargo run -p collections-and-strings
// ============================================================================

use std::collections::HashMap;

fn main() {
    println!("=== 📚 Module 05: Vectors, Strings & HashMaps ===\n");

    // 1. `Vec<T>`: Growable list on the heap
    let mut latencies_ms = vec![12, 9, 15];
    latencies_ms.push(7);
    println!("Latencies (ms): {latencies_ms:?}");

    // Safe access with `.get()` returns `Option<&T>`
    match latencies_ms.get(10) {
        Some(ms) => println!("Index 10 latency: {ms}ms"),
        None => println!("Safe `.get(10)` -> Index 10 does not exist (no crash!)\n"),
    }

    // 2. UTF-8 `String` manipulation
    let mut greeting = String::from("Hello");
    greeting.push_str(" • Merhaba • こんにちは • 🦀");
    println!("Multilingual UTF-8 String: {greeting}");
    println!(
        "  Byte length: {} bytes | Character count: {} chars\n",
        greeting.len(),
        greeting.chars().count()
    );

    // 3. `HashMap<K, V>`: Counting word frequencies (classic NLP / AI step!)
    let sample_text = "rust is fast and rust is safe and ai loves rust";
    let counts = word_frequencies(sample_text);

    println!("Word frequency HashMap for: \"{sample_text}\"");
    let mut sorted_pairs: Vec<(&String, &usize)> = counts.iter().collect();
    sorted_pairs.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));

    for (word, count) in sorted_pairs {
        println!("  '{word:<6}' appeared {count} time(s)");
    }
}

/// Counts how many times each lowercase word appears in a sentence.
fn word_frequencies(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let normalized = word.to_lowercase();
        *map.entry(normalized).or_insert(0) += 1;
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_case_insensitively() {
        let freq = word_frequencies("Rust rust AI");
        assert_eq!(freq.get("rust"), Some(&2));
        assert_eq!(freq.get("ai"), Some(&1));
    }
}
