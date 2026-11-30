// ============================================================================
// 🪪 Practical Example 1: Developer Business Card & Café Order Receipt
// ============================================================================
// Run this example from anywhere in the workspace with:
//     cargo run -p getting-started --example business_card
//
// What this real-world mini-app demonstrates:
//   1. Left-alignment `{:<20}` and right-alignment `{:>8.2}` for clean tables
//   2. Drawing crisp ASCII/Unicode box borders in the terminal
//   3. Doing live arithmetic (`qty * price`, tax, totals) inside placeholders
//   4. Emojis and clean visual hierarchy using pure standard Rust (`std`)
// ============================================================================

/// Formats a single receipt line with item name, quantity, unit price, and line total.
fn format_receipt_row(item: &str, qty: u32, unit_price: f64) -> String {
    let line_total = f64::from(qty) * unit_price;
    format!("│ {item:<20} {qty:>3}   ${unit_price:>6.2}   ${line_total:>7.2} │")
}

fn main() {
    // ========================================================================
    // PART 1: TERMINAL DEVELOPER BUSINESS CARD
    // ========================================================================
    let full_name = "Alex Rivera";
    let role = "Junior Systems & Rust Developer";
    let handle = "@alex_codes_rust";
    let email = "alex@rustacean.dev";
    let location = "Seattle, WA (UTC-8)";
    let favorite_tool = "cargo clippy";

    println!("\n🪪  TERMINAL DEVELOPER BUSINESS CARD");
    println!("┌──────────────────────────────────────────────────┐");
    println!("│ 🦀 {:<45} │", full_name);
    println!("│    {:<45} │", role);
    println!("├──────────────────────────────────────────────────┤");
    println!("│ {:<12} : {:<33} │", "GitHub/X", handle);
    println!("│ {:<12} : {:<33} │", "Email", email);
    println!("│ {:<12} : {:<33} │", "Location", location);
    println!("│ {:<12} : {:<33} │", "Superpower", favorite_tool);
    println!("└──────────────────────────────────────────────────┘\n");

    // ========================================================================
    // PART 2: FERRIS ROASTERS CAFÉ RECEIPT
    // ========================================================================
    let order_id = 42;

    // Menu items: quantities and unit prices
    let espresso_qty = 2_u32;
    let espresso_price = 3.75_f64;

    let croissant_qty = 1_u32;
    let croissant_price = 4.50_f64;

    let matcha_qty = 3_u32;
    let matcha_price = 5.25_f64;

    // Calculate subtotal, 8.5% tax, and grand total
    let subtotal = (f64::from(espresso_qty) * espresso_price)
        + (f64::from(croissant_qty) * croissant_price)
        + (f64::from(matcha_qty) * matcha_price);
    let tax_rate = 0.085_f64;
    let tax_amount = subtotal * tax_rate;
    let grand_total = subtotal + tax_amount;

    println!("☕  FERRIS ROASTERS CAFÉ — ORDER RECEIPT");
    println!("┌───────────────────────────────────────────────┐");
    println!("│ Order #{order_id:0>4}               Table: Patio-03     │");
    println!("├───────────────────────────────────────────────┤");
    println!(
        "│ {:<20} {:>3}   {:>7}   {:>8} │",
        "Item", "Qty", "Price", "Total"
    );
    println!("├───────────────────────────────────────────────┤");
    println!(
        "{}",
        format_receipt_row("Double Espresso", espresso_qty, espresso_price)
    );
    println!(
        "{}",
        format_receipt_row("Almond Croissant", croissant_qty, croissant_price)
    );
    println!(
        "{}",
        format_receipt_row("Iced Matcha Latte", matcha_qty, matcha_price)
    );
    println!("├───────────────────────────────────────────────┤");
    println!("│ {:<33}   ${subtotal:>8.2} │", "Subtotal");
    println!(
        "│ {:<33}   ${tax_amount:>8.2} │",
        format!("Sales Tax ({:.1}%)", tax_rate * 100.0)
    );
    println!("├───────────────────────────────────────────────┤");
    println!("│ {:<33}   ${grand_total:>8.2} │", "GRAND TOTAL");
    println!("└───────────────────────────────────────────────┘");
    println!("   Thank you for coding with Rust! Have a great day! 🦀\n");
}

#[cfg(test)]
mod tests {
    use super::format_receipt_row;

    #[test]
    fn receipt_row_aligns_columns_exact_width() {
        let row = format_receipt_row("Double Espresso", 2, 3.75);
        assert_eq!(row, "│ Double Espresso        2   $  3.75   $   7.50 │");
        assert_eq!(row.chars().count(), 49);
    }
}
