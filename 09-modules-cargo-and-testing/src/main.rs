// ============================================================================
// Binary Entrypoint (`src/main.rs`) for Module 09
// Imports public modules (`stats`, `text_utils`, `security`) from `src/lib.rs`!
// Run with: cargo run -p modules-cargo-and-testing
// ============================================================================

use modules_cargo_and_testing::security::audit_password;
use modules_cargo_and_testing::stats::{clamp, mean};
use modules_cargo_and_testing::text_utils::{reading_time_minutes, slugify};

fn main() {
    println!("=== 🏗️ Module 09: Modules, Crates & Automated Testing ===\n");

    // 1. `stats` module
    let accuracies = [0.91, 0.94, 0.97, 0.94];
    if let Some(avg) = mean(&accuracies) {
        println!("1️⃣ stats::mean({accuracies:?}) = {avg:.3}");
    }
    println!(
        "   stats::clamp(1.15, 0.0, 1.0) = {:.2}\n",
        clamp(1.15, 0.0, 1.0)
    );

    // 2. `text_utils` module
    let article = "Rust 101: Zero to AI Engineering!";
    println!(
        "2️⃣ text_utils::slugify({article:?})\n   -> '{}' (~{} min read)\n",
        slugify(article),
        reading_time_minutes(article)
    );

    // 3. `security` module (demonstrating encapsulated `PasswordReport`)
    let report = audit_password("Rustacean#2026");
    println!(
        "3️⃣ security::audit_password -> Tier: {:?} (Score: {}/5)",
        report.tier,
        report.score()
    );

    println!("\n💡 Tip: Run `cargo test -p modules-cargo-and-testing` to verify unit + doc tests!");
}
