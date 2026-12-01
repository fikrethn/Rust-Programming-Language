// ============================================================================
// Hands-On Example: E-Commerce Product Filter & Promo Pricing Pipeline
// Run with: cargo run -p iterators-and-closures --example ecommerce_product_filter
// ============================================================================

#[derive(Debug, Clone)]
struct Product {
    sku: &'static str,
    name: &'static str,
    category: &'static str,
    price_usd: f64,
    rating: f32,
    in_stock: bool,
}

fn filter_and_discount(
    catalog: &[Product],
    target_category: &str,
    min_rating: f32,
    discount_pct: f64,
) -> Vec<(String, f64)> {
    // Closure captures `discount_multiplier` right from local scope!
    let discount_multiplier = 1.0 - (discount_pct / 100.0);

    catalog
        .iter()
        .filter(|p| p.in_stock)
        .filter(|p| p.category.eq_ignore_ascii_case(target_category))
        .filter(|p| p.rating >= min_rating)
        .map(|p| {
            let sale_price = (p.price_usd * discount_multiplier * 100.0).round() / 100.0;
            (
                format!("{} [{}] (★{:.1})", p.name, p.sku, p.rating),
                sale_price,
            )
        })
        .collect()
}

fn main() {
    println!("============================================================");
    println!("🛍️ E-Commerce Search & Seasonal Promo Pipeline");
    println!("============================================================\n");

    let catalog = [
        Product {
            sku: "KB-01",
            name: "Mechanical Keyboard",
            category: "Hardware",
            price_usd: 120.00,
            rating: 4.8,
            in_stock: true,
        },
        Product {
            sku: "MS-02",
            name: "Budget Office Mouse",
            category: "Hardware",
            price_usd: 15.00,
            rating: 3.9,
            in_stock: true,
        },
        Product {
            sku: "GP-99",
            name: "AI Workstation GPU",
            category: "Hardware",
            price_usd: 1_500.00,
            rating: 4.9,
            in_stock: false, // Out of stock!
        },
        Product {
            sku: "MN-07",
            name: "27-inch 4K Monitor",
            category: "Hardware",
            price_usd: 340.00,
            rating: 4.6,
            in_stock: true,
        },
        Product {
            sku: "BK-10",
            name: "The Rust Programming Book",
            category: "Books",
            price_usd: 39.00,
            rating: 4.9,
            in_stock: true,
        },
    ];

    let deals = filter_and_discount(&catalog, "Hardware", 4.5, 15.0);
    println!("🔥 In-Stock Top-Rated Hardware (15% OFF Flash Sale):");
    for (label, price) in &deals {
        println!("   • {label:<42} -> ${price:>6.2}");
    }

    let bundle_total: f64 = deals.iter().map(|(_, price)| *price).sum();
    let any_out_of_stock = catalog.iter().any(|p| !p.in_stock);
    println!(
        "\n🛒 Bundle Total: ${bundle_total:.2} | Any catalog item sold out? {any_out_of_stock}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_stock_rating_and_applies_discount() {
        let sample = [
            Product {
                sku: "A",
                name: "Item A",
                category: "Tech",
                price_usd: 100.0,
                rating: 4.7,
                in_stock: true,
            },
            Product {
                sku: "B",
                name: "Item B",
                category: "Tech",
                price_usd: 100.0,
                rating: 4.9,
                in_stock: false,
            },
        ];
        let res = filter_and_discount(&sample, "tech", 4.5, 20.0);
        assert_eq!(res.len(), 1);
        assert!((res[0].1 - 80.0).abs() < 1e-6);
    }
}
