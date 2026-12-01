// ============================================================================
// Module 07: Generics (<T>), Traits & Lifetimes ('a)
// Run with: cargo run -p generics-and-traits
// ============================================================================

/// 1. Generic function constrained by `PartialOrd` so `>` works safely on any comparable `T`
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in &items[1..] {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

/// Generic struct holding any key type `K` and any value type `V`
#[derive(Debug, PartialEq)]
struct KeyValue<K, V> {
    key: K,
    value: V,
}

impl<K, V> KeyValue<K, V> {
    fn new(key: K, value: V) -> Self {
        Self { key, value }
    }
}

/// 2. A Trait defining shared behavior across completely different structs
trait Summarizable {
    fn title(&self) -> &str;
    fn summary(&self) -> String;

    // Default trait method — every implementor gets this automatically!
    fn badge(&self) -> String {
        format!("[{}] {}", self.title(), self.summary())
    }
}

struct ResearchPaper {
    paper_title: String,
    authors: String,
    citations: u32,
}

struct AiModelCard {
    model_name: String,
    parameters_billions: f32,
}

impl Summarizable for ResearchPaper {
    fn title(&self) -> &str {
        &self.paper_title
    }
    fn summary(&self) -> String {
        format!("by {} ({} citations)", self.authors, self.citations)
    }
}

impl Summarizable for AiModelCard {
    fn title(&self) -> &str {
        &self.model_name
    }
    fn summary(&self) -> String {
        format!(
            "{:.1}B parameter open-weights model",
            self.parameters_billions
        )
    }
}

/// Static dispatch (`&impl Summarizable` — monomorphized at compile time)
fn announce(item: &impl Summarizable) {
    println!("  📢 {}", item.badge());
}

/// 3. Explicit lifetime `'a` on both functions and reference-holding structs
fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

#[derive(Debug)]
struct QuoteExcerpt<'a> {
    speaker: &'a str,
    quote: &'a str,
}

fn main() {
    println!("=== 🧬 Module 07: Generics, Traits & Lifetimes ===\n");

    // Part 1: Generics over `f64`, `i32`, `char`, and multi-type `KeyValue<K, V>`
    let temps = [18.4, 24.9, 21.0, 19.7];
    let scores = [42, 99, 73, 88];
    let letters = ['b', 'z', 'k'];
    println!("1️⃣ Generic `largest` across 3 different types:");
    println!("   Floats  : {:?}", largest(&temps));
    println!("   Integers: {:?}", largest(&scores));
    println!("   Chars   : {:?}", largest(&letters));

    let setting = KeyValue::new("max_tokens", 4096_u32);
    println!(
        "   Generic struct KeyValue<&str, u32>: {} = {}\n",
        setting.key, setting.value
    );

    // Part 2: Static Dispatch (`&impl Trait`) + Dynamic Dispatch (`Vec<Box<dyn Trait>>`)
    let paper = ResearchPaper {
        paper_title: "Attention Is All You Need".to_string(),
        authors: "Vaswani et al.".to_string(),
        citations: 130_000,
    };
    let model = AiModelCard {
        model_name: "Rust-Candle-Mistral".to_string(),
        parameters_billions: 7.3,
    };

    println!("2️⃣ Static Trait Dispatch (`&impl Summarizable`):");
    announce(&paper);
    announce(&model);

    let feed: Vec<Box<dyn Summarizable>> = vec![Box::new(paper), Box::new(model)];
    println!("\n   Dynamic Trait Dispatch (`Vec<Box<dyn Summarizable>>` mixed list):");
    for entry in &feed {
        println!("   • {}", entry.badge());
    }

    // Part 3: Lifetimes `'a` keeping borrowed slices safe
    println!("\n3️⃣ Lifetime-checked references (`'a`):");
    let phrase_a = String::from("Compile-time memory safety");
    let phrase_b = "Zero-cost abstractions";
    println!(
        "   Longest string slice: '{}'",
        longest(&phrase_a, phrase_b)
    );

    let excerpt = QuoteExcerpt {
        speaker: "Graydon Hoare",
        quote: &phrase_a[0..12],
    };
    println!(
        "   Zero-copy struct excerpt: {} — \"{}\"",
        excerpt.speaker, excerpt.quote
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_largest_works_on_multiple_types() {
        assert_eq!(largest(&[3, 9, 2]), Some(&9));
        assert_eq!(largest(&['a', 'x', 'm']), Some(&'x'));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn longest_respects_lifetimes() {
        let s1 = String::from("rustacean");
        let s2 = "crab";
        assert_eq!(longest(&s1, s2), "rustacean");
    }
}
