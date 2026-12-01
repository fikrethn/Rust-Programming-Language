// ============================================================================
// Hands-On Example: Markdown Blog Post SEO & Readability Analyzer
// Imports `text_utils` and `stats` modules from our crate's `src/lib.rs`!
// Run with: cargo run -p modules-cargo-and-testing --example blog_post_analyzer
// ============================================================================

use modules_cargo_and_testing::stats::mean;
use modules_cargo_and_testing::text_utils::{reading_time_minutes, slugify};

struct BlogDraft<'a> {
    title: &'a str,
    body: &'a str,
}

impl<'a> BlogDraft<'a> {
    fn word_lengths(&self) -> Vec<f64> {
        self.body
            .split_whitespace()
            .map(|w| w.chars().filter(|c| c.is_alphanumeric()).count() as f64)
            .filter(|&len| len > 0.0)
            .collect()
    }
}

fn main() {
    println!("============================================================");
    println!("📝 Blog Post SEO Slug & Readability Analyzer");
    println!("============================================================\n");

    let drafts = [
        BlogDraft {
            title: "Why Rust Eliminates Memory Bugs Without a Garbage Collector!",
            body: "Rust checks ownership and borrowing rules at compile time so servers run fast without unpredictable pauses.",
        },
        BlogDraft {
            title: "Getting Started With Tokenizers & Tensors in 10 Minutes",
            body: "Modern AI pipelines split sentences into integer IDs and multiply dense float vectors across CPU cores.",
        },
    ];

    for (idx, draft) in drafts.iter().enumerate() {
        let slug = slugify(draft.title);
        let mins = reading_time_minutes(draft.body);
        let avg_word_len = mean(&draft.word_lengths()).unwrap_or(0.0);

        println!("Article #{}: \"{}\"", idx + 1, draft.title);
        println!("   🔗 URL Slug         : /blog/{slug}");
        println!("   ⏱️ Est. Read Time   : {mins} min");
        println!("   📏 Avg Word Length  : {avg_word_len:.1} chars\n");
    }
}
