// ============================================================================
// Hands-On Example: Multi-Threaded MapReduce Word Counter (`mpsc` Channels)
// Splits 4 articles across 4 parallel OS threads and merges word counts!
// Run with: cargo run -p smart-pointers-and-concurrency --example parallel_word_counter
// ============================================================================

use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;

fn count_words_in_doc(doc: &str) -> HashMap<String, usize> {
    let mut local_counts = HashMap::new();
    for raw_word in doc.split_whitespace() {
        let clean: String = raw_word
            .chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(|c| c.to_lowercase())
            .collect();
        if !clean.is_empty() {
            *local_counts.entry(clean).or_insert(0) += 1;
        }
    }
    local_counts
}

fn parallel_word_count(documents: &[&str]) -> HashMap<String, usize> {
    let (tx, rx) = mpsc::channel();

    thread::scope(|s| {
        for (doc_id, &doc_text) in documents.iter().enumerate() {
            let sender = tx.clone();
            s.spawn(move || {
                let map = count_words_in_doc(doc_text);
                sender.send((doc_id, map)).unwrap();
            });
        }
        drop(tx); // Drop original sender inside scope so receiver loop terminates!

        let mut merged = HashMap::new();
        for (doc_id, partial_map) in rx {
            println!(
                "   🧵 Worker #{doc_id} finished counting {} unique words",
                partial_map.len()
            );
            for (word, count) in partial_map {
                *merged.entry(word).or_insert(0) += count;
            }
        }
        merged
    })
}

fn main() {
    println!("============================================================");
    println!("📚 Multi-Threaded MapReduce Word Counter (`mpsc` + `scope`)");
    println!("============================================================\n");

    let articles = [
        "Rust guarantees memory safety without garbage collection pauses.",
        "AI tokenizers written in Rust run across all CPU threads safely.",
        "Fearless concurrency means threads never suffer data races in Rust.",
        "Fast vector search and fast inference love safe memory layouts.",
    ];

    let totals = parallel_word_count(&articles);

    let mut ranked: Vec<(&String, &usize)> = totals.iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));

    println!("\n🏆 Top 6 Most Frequent Words Across All Documents:");
    for (word, count) in ranked.into_iter().take(6) {
        println!("   • '{word:<11}' -> {count} occurrences");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_mapreduce_matches_expected_totals() {
        let docs = ["Rust is fast!", "Rust is safe."];
        let merged = parallel_word_count(&docs);
        assert_eq!(merged.get("rust"), Some(&2));
        assert_eq!(merged.get("fast"), Some(&1));
        assert_eq!(merged.get("safe"), Some(&1));
    }
}
