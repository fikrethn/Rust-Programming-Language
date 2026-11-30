// ============================================================================
// 🛒 Real-World Example 1: E-Commerce Shopping Cart & Warehouse Inventory
// Run with:  cargo run -p collections-and-strings --example shopping_cart_and_inventory
// Test with: cargo test -p collections-and-strings --example shopping_cart_and_inventory
// ============================================================================

use std::collections::HashMap;

/// Warehouse catalog mapping `product_name -> (unit_price_usd, stock_quantity)`.
type Warehouse = HashMap<String, (f64, u32)>;

/// Customer shopping cart storing ordered `(product_name, requested_quantity)` pairs.
type ShoppingCart = Vec<(String, u32)>;

/// Result of processing a checkout against live warehouse stock.
#[derive(Debug, PartialEq)]
struct Receipt {
    fulfilled_lines: Vec<(String, u32, f64)>, // (item_name, qty, line_subtotal)
    skipped_notes: Vec<String>,               // Explanations for out-of-stock/unknown items
    subtotal: f64,
    discount_amount: f64,
    final_total: f64,
}

fn main() {
    println!("==============================================================");
    println!("🛒 E-Commerce Cart & Warehouse Stock Manager");
    println!("==============================================================\n");

    // 1. Seed the warehouse `HashMap<String, (f64, u32)>`:
    let mut warehouse = seed_warehouse();
    print_warehouse("📦 Initial Warehouse Inventory", &warehouse);

    // 2. Build a customer's `Vec<(String, u32)>` shopping cart:
    let mut cart: ShoppingCart = Vec::new();
    add_to_cart(&mut cart, "Rust Programming Book", 2);
    add_to_cart(&mut cart, "Mechanical Keyboard", 1);
    add_to_cart(&mut cart, "USB-C Hub", 10); // Exceeds stock (only 4 available!)
    add_to_cart(&mut cart, "Time Machine", 1); // Not sold in warehouse!
    add_to_cart(&mut cart, "Ferris Plushie 🦀", 3);

    // 3. Process checkout: validate stock, deduct via `.get_mut()`, apply promo code:
    let promo = Some("RUSTACEAN15");
    let receipt = checkout(&mut warehouse, &cart, promo);

    // 4. Print itemized receipt and updated warehouse stock:
    print_receipt(&receipt, promo);
    print_warehouse("📦 Updated Warehouse Inventory (Post-Checkout)", &warehouse);
}

/// Populates the starting warehouse catalog with prices and available stock counts.
fn seed_warehouse() -> Warehouse {
    let mut stock = HashMap::new();
    stock.insert(String::from("Rust Programming Book"), (39.50, 8));
    stock.insert(String::from("Mechanical Keyboard"), (119.00, 5));
    stock.insert(String::from("USB-C Hub"), (29.00, 4));
    stock.insert(String::from("Ferris Plushie 🦀"), (24.00, 12));
    stock
}

/// Appends an item request to the cart, or merges quantities if already in the cart.
fn add_to_cart(cart: &mut ShoppingCart, product: &str, qty: u32) {
    if qty == 0 {
        return;
    }
    for (existing_name, existing_qty) in cart.iter_mut() {
        if existing_name == product {
            *existing_qty += qty;
            return;
        }
    }
    cart.push((product.to_string(), qty));
}

/// Returns the discount fraction (`0.0` to `1.0`) for a valid promo code.
fn promo_discount_rate(promo_code: Option<&str>) -> f64 {
    match promo_code.map(str::trim) {
        Some(code) if code.eq_ignore_ascii_case("RUSTACEAN15") => 0.15,
        Some(code) if code.eq_ignore_ascii_case("WELCOME10") => 0.10,
        _ => 0.0,
    }
}

/// Validates each cart line against `warehouse`, deducts stock in place using
/// `HashMap::get_mut`, applies any promo discount, and builds a `Receipt`.
fn checkout(warehouse: &mut Warehouse, cart: &ShoppingCart, promo_code: Option<&str>) -> Receipt {
    let mut fulfilled_lines = Vec::new();
    let mut skipped_notes = Vec::new();
    let mut subtotal = 0.0;

    for (product_name, requested_qty) in cart {
        // `.get_mut()` borrows a mutable reference `&mut (f64, u32)` to update stock in place!
        match warehouse.get_mut(product_name.as_str()) {
            Some((unit_price, available_qty)) => {
                if *available_qty >= *requested_qty {
                    *available_qty -= *requested_qty; // Deduct from warehouse!
                    let line_total = *unit_price * f64::from(*requested_qty);
                    subtotal += line_total;
                    fulfilled_lines.push((product_name.clone(), *requested_qty, line_total));
                } else {
                    skipped_notes.push(format!(
                        "Out of stock for \"{product_name}\": requested {requested_qty}, only {available_qty} left"
                    ));
                }
            }
            None => {
                skipped_notes.push(format!("Unknown product \"{product_name}\" skipped"));
            }
        }
    }

    let rate = promo_discount_rate(promo_code);
    let discount_amount = subtotal * rate;
    let final_total = subtotal - discount_amount;

    Receipt {
        fulfilled_lines,
        skipped_notes,
        subtotal,
        discount_amount,
        final_total,
    }
}

/// Prints a sorted snapshot of the warehouse inventory.
fn print_warehouse(title: &str, warehouse: &Warehouse) {
    println!("{title}:");
    let mut items: Vec<(&String, &(f64, u32))> = warehouse.iter().collect();
    items.sort_by(|a, b| a.0.cmp(b.0));

    for (name, (price, qty)) in items {
        println!("  • {name:<24} | ${price:>7.2} | Stock: {qty}");
    }
    println!();
}

/// Prints a formatted customer receipt with line items, skipped notices, and totals.
fn print_receipt(receipt: &Receipt, promo_code: Option<&str>) {
    println!("🧾 ---------------- ITEMIZED RECEIPT ----------------");
    for (name, qty, line_total) in &receipt.fulfilled_lines {
        println!("  ✅ {qty:>2}x {name:<24} ...... ${line_total:>7.2}");
    }

    if !receipt.skipped_notes.is_empty() {
        println!("\n  ⚠️ Warehouse Notices:");
        for note in &receipt.skipped_notes {
            println!("     - {note}");
        }
    }

    println!("  ---------------------------------------------------");
    println!(
        "  Subtotal:                             ${:>7.2}",
        receipt.subtotal
    );
    if receipt.discount_amount > 0.0 {
        let label = promo_code.unwrap_or("PROMO");
        println!(
            "  Promo ({label}):                  -${:>7.2}",
            receipt.discount_amount
        );
    }
    println!(
        "  TOTAL DUE:                            ${:>7.2}",
        receipt.final_total
    );
    println!("-----------------------------------------------------\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_duplicate_items_added_to_cart() {
        let mut cart = Vec::new();
        add_to_cart(&mut cart, "Ferris Plushie 🦀", 2);
        add_to_cart(&mut cart, "Ferris Plushie 🦀", 3);
        assert_eq!(cart, vec![(String::from("Ferris Plushie 🦀"), 5)]);
    }

    #[test]
    fn deducts_inventory_and_applies_promo_code() {
        let mut warehouse = seed_warehouse();
        let mut cart = Vec::new();
        add_to_cart(&mut cart, "Rust Programming Book", 2); // 2 * $39.50 = $79.00
        add_to_cart(&mut cart, "USB-C Hub", 99); // Too many -> skipped, stock stays 4

        let receipt = checkout(&mut warehouse, &cart, Some("welcome10"));

        assert_eq!(receipt.fulfilled_lines.len(), 1);
        assert_eq!(receipt.skipped_notes.len(), 1);
        assert!((receipt.subtotal - 79.00).abs() < 1e-6);
        assert!((receipt.discount_amount - 7.90).abs() < 1e-6);
        assert!((receipt.final_total - 71.10).abs() < 1e-6);

        // Verify warehouse stock was updated via `.get_mut()`:
        assert_eq!(warehouse.get("Rust Programming Book"), Some(&(39.50, 6)));
        assert_eq!(warehouse.get("USB-C Hub"), Some(&(29.00, 4)));
    }
}
