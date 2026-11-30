// ============================================================================
// 📚 Module 05: Collections & Strings — Guided Walkthrough
// Run with:  cargo run -p collections-and-strings
// Test with: cargo test -p collections-and-strings
// ============================================================================

use std::collections::HashMap;

/// Wrapping an `enum` lets a `Vec<T>` store "mixed" kinds of data safely and
/// contiguously on the Heap while keeping compile-time type checking!
#[derive(Debug, PartialEq)]
enum SpreadsheetCell {
    Label(String),
    Quantity(i32),
    PriceUsd(f64),
}

fn main() {
    println!("==============================================================");
    println!("📚 Module 05: Collections — Vec<T>, String & HashMap<K, V>");
    println!("==============================================================\n");

    explore_vectors();
    explore_utf8_strings();
    explore_hashmaps();
}

/// 1️⃣ `Vec<T>`: A growable, ordered train of same-type items on the Heap.
fn explore_vectors() {
    println!("--- 1️⃣ Vec<T>: Dynamic Lists on the Heap ---");

    // Start empty with `Vec::new()` or pre-filled with the `vec![...]` macro:
    let mut task_queue: Vec<&str> = Vec::new();
    task_queue.push("Unpack delivery");
    task_queue.push("Scan barcodes");
    let finished = task_queue.pop(); // Removes from the end -> `Some("Scan barcodes")`
    println!("Remaining tasks: {task_queue:?} | Just popped: {finished:?}");

    let mut scores = vec![75, 88, 92];
    scores.push(95);

    // Direct `[i]` panics if out-of-bounds; `.get(i)` safely returns `Option<&T>`:
    println!("First score via [0]: {}", scores[0]);
    match scores.get(99) {
        Some(val) => println!("Index 99: {val}"),
        None => println!("Safe `.get(99)` -> None (no crash!)"),
    }

    // Mutate every element in place using `&mut scores` and dereference `*`:
    for score in &mut scores {
        *score += 5;
    }
    println!("Scores after +5 bonus curve: {scores:?}");

    // Storing mixed data in a `Vec` by wrapping variants in an `enum`:
    let row = vec![
        SpreadsheetCell::Label(String::from("Mechanical Keyboard")),
        SpreadsheetCell::Quantity(14),
        SpreadsheetCell::PriceUsd(129.99),
    ];
    println!("Enum-wrapped spreadsheet row: {}", format_row(&row));
    println!();
}

/// Formats a heterogeneous spreadsheet row into a human-readable line.
fn format_row(cells: &[SpreadsheetCell]) -> String {
    let mut parts = Vec::with_capacity(cells.len());
    for cell in cells {
        let text = match cell {
            SpreadsheetCell::Label(name) => format!("Item=\"{name}\""),
            SpreadsheetCell::Quantity(qty) => format!("Qty={qty}"),
            SpreadsheetCell::PriceUsd(price) => format!("Price=${price:.2}"),
        };
        parts.push(text);
    }
    parts.join(" | ")
}

/// 2️⃣ `String`: Owned, expandable, guaranteed-valid UTF-8 text.
fn explore_utf8_strings() {
    println!("--- 2️⃣ String: Expandable Multilingual UTF-8 Text ---");

    // Create owned `String` values from `&str` slices:
    let language = String::from("Rust");
    let mascot = "Ferris".to_string();

    // `format!` combines strings by BORROWING them — neither `language` nor `mascot` moves!
    let headline = format!("{language} + {mascot}");
    println!("Headline: \"{headline}\" (originals still usable: {language}, {mascot})");

    // Grow a `String` in place with `.push_str(&str)` and `.push(char)`:
    let mut greeting = String::from("Hello");
    greeting.push_str(" • Merhaba • こんにちは ");
    greeting.push('🦀');
    println!("Multilingual greeting: {greeting}");

    // Inspect UTF-8 byte vs. character anatomy (`'A'`=1B, `'ş'`=2B, `'🦀'`=4B):
    let sample = "Aş🦀";
    let chars: Vec<char> = sample.chars().collect();
    let bytes: Vec<u8> = sample.bytes().collect();
    println!(
        "UTF-8 sample \"{sample}\" -> {} chars {chars:?}, {} raw bytes {bytes:?}",
        chars.len(),
        bytes.len()
    );

    // Safe character preview without risking mid-character byte-slice panics:
    let preview = safe_char_preview(&greeting, 15);
    println!(
        "First 15 chars safely: \"{preview}\" | Contains \"Merhaba\"? {}",
        greeting.contains("Merhaba")
    );
    println!(
        "Replaced text: \"{}\"\n",
        headline.replace("Ferris", "Safe Memory")
    );
}

/// Safely takes up to `max_chars` Unicode characters from `text` (never panics on UTF-8!).
fn safe_char_preview(text: &str, max_chars: usize) -> String {
    text.chars().take(max_chars).collect()
}

/// 3️⃣ `HashMap<K, V>`: Instant key-to-value lookups and `.entry().or_insert()`.
fn explore_hashmaps() {
    println!("--- 3️⃣ HashMap<K, V>: Instant Dictionary Lookups ---");

    let mut capitals: HashMap<String, String> = HashMap::new();
    capitals.insert(String::from("Japan"), String::from("Kyoto"));
    // Inserting the same key again overwrites the old value:
    capitals.insert(String::from("Japan"), String::from("Tokyo"));
    capitals.insert(String::from("Türkiye"), String::from("Ankara"));
    capitals.insert(String::from("TempLand"), String::from("Nowhere"));

    // Remove a key and look up an existing key safely:
    capitals.remove("TempLand");
    if let Some(city) = capitals.get("Japan") {
        println!("Capital of Japan: {city}");
    }

    // `.entry(key).or_insert(default)` inserts ONLY if missing:
    capitals
        .entry(String::from("Japan"))
        .or_insert_with(|| String::from("Osaka")); // Ignored because "Japan" exists!
    capitals
        .entry(String::from("Spain"))
        .or_insert_with(|| String::from("Madrid")); // Inserted because "Spain" was missing!
    println!("Total countries tracked: {}", capitals.len());

    // Classic pattern: counting word frequencies in a single pass with `.entry().or_insert(0)`
    let sentence = "Rust is fast and Rust is fearless and developers love rust";
    let counts = word_frequencies(sentence);

    // Sort pairs so console output is deterministic every run:
    let mut ranked: Vec<(&String, &usize)> = counts.iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));

    println!("Word frequencies for: \"{sentence}\"");
    for (word, count) in ranked {
        println!("  - {word:<10} : {count}");
    }
}

/// Counts case-insensitive word frequencies using `.entry(word).or_insert(0)`.
fn word_frequencies(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for raw_word in text.split_whitespace() {
        let normalized = raw_word.to_lowercase();
        *map.entry(normalized).or_insert(0) += 1;
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_heterogeneous_enum_row() {
        let row = vec![
            SpreadsheetCell::Label(String::from("Book")),
            SpreadsheetCell::Quantity(3),
            SpreadsheetCell::PriceUsd(19.5),
        ];
        assert_eq!(format_row(&row), "Item=\"Book\" | Qty=3 | Price=$19.50");
    }

    #[test]
    fn utf8_preview_never_splits_multibyte_characters() {
        // 'A' (1 byte) + 'ş' (2 bytes) + '🦀' (4 bytes) = 7 bytes, 3 chars
        let sample = "Aş🦀!";
        assert_eq!(sample.len(), 8);
        assert_eq!(sample.chars().count(), 4);
        assert_eq!(safe_char_preview(sample, 2), "Aş");
        assert_eq!(safe_char_preview(sample, 3), "Aş🦀");
    }

    #[test]
    fn counts_words_case_insensitively() {
        let freq = word_frequencies("Rust rust AI ai RUST");
        assert_eq!(freq.get("rust"), Some(&3));
        assert_eq!(freq.get("ai"), Some(&2));
        assert_eq!(freq.get("python"), None);
    }
}
