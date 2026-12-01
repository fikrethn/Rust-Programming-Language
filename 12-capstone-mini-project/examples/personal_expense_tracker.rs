// ============================================================================
// Hands-On Capstone #2: Personal Budget & Expense Tracker CLI
// Demonstrates exact integer-cent accounting, HashMap category grouping,
// ASCII bar visualization, custom errors & unit tests!
// Run with: cargo run -p capstone-mini-project --example personal_expense_tracker
// ============================================================================

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Category {
    Housing,
    Food,
    TechAndStudy,
    Transport,
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Category::Housing => "🏠 Housing     ",
            Category::Food => "🍲 Food        ",
            Category::TechAndStudy => "💻 Tech & Study",
            Category::Transport => "🚌 Transport   ",
        };
        write!(f, "{name}")
    }
}

#[derive(Debug, PartialEq)]
enum BudgetError {
    EmptyDescription,
    ZeroOrNegativeAmount,
}

impl fmt::Display for BudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BudgetError::EmptyDescription => write!(f, "Expense description cannot be empty"),
            BudgetError::ZeroOrNegativeAmount => write!(f, "Amount must be > $0.00"),
        }
    }
}

struct Expense {
    description: String,
    category: Category,
    amount_cents: u64,
}

struct BudgetLedger {
    monthly_limit_cents: u64,
    expenses: Vec<Expense>,
}

impl BudgetLedger {
    fn new(monthly_limit_usd: f64) -> Self {
        Self {
            monthly_limit_cents: (monthly_limit_usd * 100.0).round() as u64,
            expenses: Vec::new(),
        }
    }

    fn record(
        &mut self,
        description: &str,
        category: Category,
        usd: f64,
    ) -> Result<(), BudgetError> {
        let clean = description.trim();
        if clean.is_empty() {
            return Err(BudgetError::EmptyDescription);
        }
        if usd <= 0.0 {
            return Err(BudgetError::ZeroOrNegativeAmount);
        }
        self.expenses.push(Expense {
            description: clean.to_string(),
            category,
            amount_cents: (usd * 100.0).round() as u64,
        });
        Ok(())
    }

    fn total_spent_cents(&self) -> u64 {
        self.expenses.iter().map(|e| e.amount_cents).sum()
    }

    fn totals_by_category(&self) -> HashMap<Category, u64> {
        let mut map = HashMap::new();
        for exp in &self.expenses {
            *map.entry(exp.category).or_insert(0) += exp.amount_cents;
        }
        map
    }
}

fn ascii_bar(fraction: f64, width: usize) -> String {
    let filled = ((fraction.clamp(0.0, 1.0) * width as f64).round() as usize).min(width);
    format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
}

fn main() {
    println!("============================================================");
    println!("💰 Capstone #2: Personal Budget & Expense Analyzer CLI");
    println!("============================================================\n");

    let mut ledger = BudgetLedger::new(1_500.00);
    ledger
        .record("Apartment Rent Share", Category::Housing, 650.00)
        .unwrap();
    ledger
        .record("Weekly Groceries & Coffee", Category::Food, 185.50)
        .unwrap();
    ledger
        .record(
            "Cloud GPU Credits & Rust Books",
            Category::TechAndStudy,
            142.00,
        )
        .unwrap();
    ledger
        .record("Metro Monthly Pass", Category::Transport, 48.00)
        .unwrap();
    ledger.record("Team Dinner", Category::Food, 64.50).unwrap();

    println!(
        "📜 Recorded Transactions ({} items):",
        ledger.expenses.len()
    );
    for exp in &ledger.expenses {
        println!(
            "   • {} | {:<32} | ${:>7.2}",
            exp.category,
            exp.description,
            exp.amount_cents as f64 / 100.0
        );
    }

    let total_cents = ledger.total_spent_cents();
    let by_cat = ledger.totals_by_category();
    let mut sorted_cats: Vec<(Category, u64)> = by_cat.into_iter().collect();
    sorted_cats.sort_by_key(|a| std::cmp::Reverse(a.1));

    println!("\n📊 Spending Breakdown by Category:");
    for (cat, cents) in sorted_cats {
        let share = cents as f64 / total_cents as f64;
        println!(
            "   {} [{}] {:>5.1}% (${:.2})",
            cat,
            ascii_bar(share, 18),
            share * 100.0,
            cents as f64 / 100.0
        );
    }

    let usage_ratio = total_cents as f64 / ledger.monthly_limit_cents as f64;
    println!(
        "\n🎯 Monthly Budget: ${:.2} / ${:.2} ({:.1}% used)",
        total_cents as f64 / 100.0,
        ledger.monthly_limit_cents as f64 / 100.0,
        usage_ratio * 100.0
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_cent_accounting_avoids_float_drift() {
        let mut ledger = BudgetLedger::new(100.0);
        ledger.record("A", Category::Food, 0.10).unwrap();
        ledger.record("B", Category::Food, 0.20).unwrap();
        assert_eq!(ledger.total_spent_cents(), 30); // Exact 30 cents ($0.30)!
        assert_eq!(
            ledger.record("", Category::Food, 5.0),
            Err(BudgetError::EmptyDescription)
        );
    }
}
