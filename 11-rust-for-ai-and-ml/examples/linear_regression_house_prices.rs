// ============================================================================
// Hands-On AI Example: Multi-Feature Linear Regression (House Price Predictor)
// Learns `price = w_area * area + w_rooms * rooms + bias` via Gradient Descent!
// Run with: cargo run -p rust-for-ai-and-ml --example linear_regression_house_prices
// ============================================================================

struct HousePriceModel {
    w_area: f64,  // Weight per 100 m²
    w_rooms: f64, // Weight per room
    bias: f64,    // Base land value ($k)
}

impl HousePriceModel {
    fn new() -> Self {
        Self {
            w_area: 0.0,
            w_rooms: 0.0,
            bias: 0.0,
        }
    }

    /// Predicts price in $1,000s (`area_m2` scaled by `/ 100.0` so gradients stay stable!)
    fn predict_k_usd(&self, area_m2: f64, rooms: f64) -> f64 {
        let scaled_area = area_m2 / 100.0;
        self.w_area * scaled_area + self.w_rooms * rooms + self.bias
    }

    fn fit(&mut self, samples: &[(f64, f64, f64)], lr: f64, epochs: usize) {
        let n = samples.len() as f64;
        for epoch in 1..=epochs {
            let mut grad_area = 0.0;
            let mut grad_rooms = 0.0;
            let mut grad_bias = 0.0;
            let mut sq_loss = 0.0;

            for &(area_m2, rooms, actual_price_k) in samples {
                let pred = self.predict_k_usd(area_m2, rooms);
                let err = pred - actual_price_k;
                sq_loss += err * err;

                let scaled_area = area_m2 / 100.0;
                grad_area += (2.0 / n) * err * scaled_area;
                grad_rooms += (2.0 / n) * err * rooms;
                grad_bias += (2.0 / n) * err;
            }

            self.w_area -= lr * grad_area;
            self.w_rooms -= lr * grad_rooms;
            self.bias -= lr * grad_bias;

            if epoch == 1 || epoch == 500 || epoch == epochs {
                println!(
                    "   Epoch {epoch:>4}/{epochs} -> RMSE Error: ±${:.2}k",
                    (sq_loss / n).sqrt()
                );
            }
        }
    }
}

fn main() {
    println!("============================================================");
    println!("🏠 Multi-Feature Linear Regression: Apartment Price Model");
    println!("============================================================\n");

    // Training data: (Area m², Rooms, Actual Sold Price in $1,000s)
    // Underlying formula roughly: $50k base + $180k per 100m² + $15k per room
    let market_sales = [
        (50.0, 1.0, 155.0),
        (75.0, 2.0, 215.0),
        (100.0, 3.0, 275.0),
        (120.0, 4.0, 326.0),
        (150.0, 4.0, 380.0),
        (90.0, 2.0, 242.0),
    ];

    println!(
        "Training model on {} real-estate listings...",
        market_sales.len()
    );
    let mut model = HousePriceModel::new();
    model.fit(&market_sales, 0.04, 2_500);

    println!(
        "\nLearned Formula: Base ${:.1}k + ${:.1}k per 100m² + ${:.1}k per room\n",
        model.bias, model.w_area, model.w_rooms
    );

    for (area, rooms) in [(85.0, 2.0), (135.0, 3.0)] {
        let est = model.predict_k_usd(area, rooms);
        println!("🔮 Estimate for {area:.0} m², {rooms:.0}-room apartment -> ${est:.1}k");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_converges_accurately_on_synthetic_prices() {
        let sales = [(50.0, 1.0, 155.0), (100.0, 3.0, 275.0), (150.0, 4.0, 380.0)];
        let mut m = HousePriceModel::new();
        m.fit(&sales, 0.06, 6_000);
        let pred_100m2 = m.predict_k_usd(100.0, 3.0);
        assert!((pred_100m2 - 275.0).abs() < 2.0);
    }
}
