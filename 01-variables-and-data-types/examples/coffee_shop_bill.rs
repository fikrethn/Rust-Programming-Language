// ============================================================================
// ☕ Real-World Example 1: Café Order & Currency Calculator
// Run with: cargo run -p variables-and-data-types --example coffee_shop_bill
//
// Concepts demonstrated:
//   - `const TAX_RATE` & `const EUR_PER_USD` (compile-time constants)
//   - `let mut subtotal` (accumulating a running bill safely)
//   - Whole-number item counts (`u32`) + explicit `as f64` casting
//   - Shadowing (`let final_subtotal = ...`) to lock in a loyalty discount
//   - Formatted decimal receipt output (`{value:.2}`)
// ============================================================================

const TAX_RATE: f64 = 0.085; // 8.5% local sales tax
const EUR_PER_USD: f64 = 0.92; // Fixed exchange rate for tourists

fn main() {
    let cafe_name = "Ferris & Beans Roastery";
    let order_number: u32 = 1_042; // Underscore makes 1042 easier to scan!
    let currency_symbol: char = '$';
    let has_loyalty_card: bool = true;

    // Menu items stored as tuples: (Item Name, Unit Price in USD, Quantity Ordered)
    let espresso_line: (&str, f64, u32) = ("Double Espresso", 3.75, 2);
    let croissant_line: (&str, f64, u32) = ("Almond Croissant", 4.50, 3);
    let matcha_line: (&str, f64, u32) = ("Iced Oat Matcha", 5.25, 1);

    // Destructure each tuple into clear variable names
    let (item1_name, item1_price, item1_qty) = espresso_line;
    let (item2_name, item2_price, item2_qty) = croissant_line;
    let (item3_name, item3_price, item3_qty) = matcha_line;

    // `let mut` unlocks `subtotal` so we can add each line item one by one.
    // Notice `as f64`: Rust requires us to explicitly convert whole-number
    // quantities (`u32`) into decimals (`f64`) before multiplying by price!
    let mut subtotal: f64 = 0.0;

    let item1_total = item1_price * (item1_qty as f64);
    subtotal += item1_total;

    let item2_total = item2_price * (item2_qty as f64);
    subtotal += item2_total;

    let item3_total = item3_price * (item3_qty as f64);
    subtotal += item3_total;

    let total_items_count: u32 = item1_qty + item2_qty + item3_qty;

    // 🌗 SHADOWING IN ACTION:
    // Start with the raw `subtotal` in a sealed `bill_before_tax` variable,
    // then shadow it with the loyalty-discounted amount so nobody accidentally
    // charges the customer the pre-discount figure later!
    let discount_rate: f64 = if has_loyalty_card { 0.10 } else { 0.0 };
    let bill_before_tax = subtotal;
    let discount_saved = bill_before_tax * discount_rate;
    let bill_before_tax = bill_before_tax - discount_saved; // Shadowed & sealed!

    let sales_tax = bill_before_tax * TAX_RATE;
    let grand_total_usd = bill_before_tax + sales_tax;
    let grand_total_eur = grand_total_usd * EUR_PER_USD;

    // Print a crisp receipt (`:.2` formats floats to 2 decimal places)
    println!("==============================================");
    println!("       ☕ {cafe_name}");
    println!("       Order #{order_number} • Loyalty Member: {has_loyalty_card}");
    println!("==============================================");
    println!("  {item1_qty}x {item1_name:<20} {currency_symbol}{item1_total:>6.2}");
    println!("  {item2_qty}x {item2_name:<20} {currency_symbol}{item2_total:>6.2}");
    println!("  {item3_qty}x {item3_name:<20} {currency_symbol}{item3_total:>6.2}");
    println!("----------------------------------------------");
    println!("  Items Ordered        : {total_items_count:>7}");
    println!("  Raw Subtotal         : {currency_symbol}{subtotal:>6.2}");
    println!("  Loyalty Discount 10% : -{currency_symbol}{discount_saved:>5.2}");
    println!("  Discounted Subtotal  : {currency_symbol}{bill_before_tax:>6.2}");
    println!(
        "  Sales Tax ({:.1}%)     : {currency_symbol}{sales_tax:>6.2}",
        TAX_RATE * 100.0
    );
    println!("==============================================");
    println!("  GRAND TOTAL (USD)    : {currency_symbol}{grand_total_usd:>6.2}");
    println!("  Tourist Estimate     : €{grand_total_eur:>6.2} EUR");
    println!("==============================================");
}
