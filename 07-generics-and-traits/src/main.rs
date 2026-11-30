// ============================================================================
// Module 07: Generics (<T>), Traits & Lifetimes ('a)
// Run this file with: cargo run -p generics-and-traits
// ============================================================================

/// 1. Generic function restricted to types that can be compared (`PartialOrd`)
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in &items[1..] {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

/// 2. A Trait defining shared behavior across completely different types
trait Summarizable {
    fn title(&self) -> &str;
    fn summary(&self) -> String;

    // Default trait method — implementors get this for free!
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
            "{:.1}B parameter open weights model",
            self.parameters_billions
        )
    }
}

fn announce(item: &impl Summarizable) {
    println!("  📢 {}", item.badge());
}

/// 3. Explicit lifetime `'a` tying output reference validity to both input slices
fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

fn main() {
    println!("=== 🧬 Module 07: Generics, Traits & Lifetimes ===\n");

    // 1. Generic `largest` works on integers, floats, and chars alike!
    let temps = [18.4, 24.9, 21.0, 19.7];
    let scores = [42, 99, 73, 88];
    println!("Largest float : {:?}", largest(&temps));
    println!("Largest int   : {:?}\n", largest(&scores));

    // 2. Polymorphism via Traits
    let paper = ResearchPaper {
        paper_title: "Attention Is All You Need".to_string(),
        authors: "Vaswani et al.".to_string(),
        citations: 130_000,
    };
    let model = AiModelCard {
        model_name: "Rust-Candle-Mistral".to_string(),
        parameters_billions: 7.3,
    };

    println!("Trait showcase:");
    announce(&paper);
    announce(&model);

    // 3. Lifetime-checked reference comparison
    let a = String::from("Memory safety");
    let b = "Zero-cost abstractions";
    println!("\nLongest phrase: '{}'", longest(&a, b));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_largest_works() {
        assert_eq!(largest(&[3, 9, 2]), Some(&9));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn longest_returns_longer_slice() {
        assert_eq!(longest("rust", "cargo"), "cargo");
    }
}
