// ============================================================================
// Hands-On Example: Enterprise Password Policy Auditor
// Demonstrates importing `modules_cargo_and_testing::security` from `src/lib.rs`!
// Run with: cargo run -p modules-cargo-and-testing --example password_strength_auditor
// ============================================================================

use modules_cargo_and_testing::security::{audit_password, StrengthTier};

fn main() {
    println!("============================================================");
    println!("🔐 Enterprise Password Strength Auditor (`lib.rs` Consumer)");
    println!("============================================================\n");

    let candidates = ["password", "rust2026", "Rustacean99", "Crab$ Armor_2026!"];

    for candidate in candidates {
        let report = audit_password(candidate);
        let badge = match report.tier {
            StrengthTier::Weak => "🔴 WEAK    ",
            StrengthTier::Moderate => "🟡 MODERATE",
            StrengthTier::Strong => "🟢 STRONG  ",
        };

        println!("{badge} [{}/5] Candidate: {candidate:?}", report.score());
        for tip in &report.tips {
            println!("   ↳ Suggestion: {tip}");
        }
        println!();
    }
}
