// ============================================================================
// Hands-On Example: Pluggable E-Commerce Payment Gateway Architecture
// Run with: cargo run -p generics-and-traits --example payment_gateway_plugins
// ============================================================================

/// Any payment provider implementing this trait plugs straight into our store!
trait PaymentGateway {
    fn provider_name(&self) -> &str;
    fn fee_rate(&self) -> f64;
    fn authorize(&self, amount_usd: f64) -> Result<String, String>;

    // Default method calculates fee automatically for every provider!
    fn processing_fee(&self, amount_usd: f64) -> f64 {
        amount_usd * self.fee_rate()
    }
}

struct CreditCard {
    holder: String,
    last4: String,
    credit_limit: f64,
}

struct DigitalWallet {
    handle: String,
    balance: f64,
}

struct BankWire {
    company_iban: String,
}

impl PaymentGateway for CreditCard {
    fn provider_name(&self) -> &str {
        "Visa/Mastercard"
    }
    fn fee_rate(&self) -> f64 {
        0.029 // 2.9%
    }
    fn authorize(&self, amount_usd: f64) -> Result<String, String> {
        if amount_usd > self.credit_limit {
            return Err(format!(
                "Card ••••{} declined (${amount_usd:.2} exceeds limit ${:.2})",
                self.last4, self.credit_limit
            ));
        }
        Ok(format!(
            "Approved ${amount_usd:.2} for {} (Card ••••{})",
            self.holder, self.last4
        ))
    }
}

impl PaymentGateway for DigitalWallet {
    fn provider_name(&self) -> &str {
        "InstantPay Wallet"
    }
    fn fee_rate(&self) -> f64 {
        0.015 // 1.5%
    }
    fn authorize(&self, amount_usd: f64) -> Result<String, String> {
        if amount_usd > self.balance {
            return Err(format!(
                "Wallet {} insufficient funds (${:.2} available)",
                self.handle, self.balance
            ));
        }
        Ok(format!(
            "InstantPay charged ${amount_usd:.2} from {}",
            self.handle
        ))
    }
}

impl PaymentGateway for BankWire {
    fn provider_name(&self) -> &str {
        "SEPA/SWIFT Bank Wire"
    }
    fn fee_rate(&self) -> f64 {
        0.002 // 0.2%
    }
    fn authorize(&self, amount_usd: f64) -> Result<String, String> {
        Ok(format!(
            "Scheduled wire of ${amount_usd:.2} from IBAN {}",
            self.company_iban
        ))
    }
}

/// Works with ANY payment method via trait reference `&dyn PaymentGateway`!
fn run_checkout(order_id: u32, subtotal: f64, gateway: &dyn PaymentGateway) {
    let fee = gateway.processing_fee(subtotal);
    let grand_total = subtotal + fee;
    println!(
        "🛒 Order #{order_id} via [{}] (Subtotal: ${subtotal:.2}, Fee: ${fee:.2})",
        gateway.provider_name()
    );
    match gateway.authorize(grand_total) {
        Ok(receipt) => println!("   ✅ {receipt}\n"),
        Err(reason) => println!("   ❌ {reason}\n"),
    }
}

fn main() {
    println!("============================================================");
    println!("💳 Pluggable Payment Gateway Architecture (Traits Showcase)");
    println!("============================================================\n");

    let methods: Vec<(u32, f64, Box<dyn PaymentGateway>)> = vec![
        (
            1001,
            120.00,
            Box::new(CreditCard {
                holder: "Fikret Dev".to_string(),
                last4: "4242".to_string(),
                credit_limit: 2_000.00,
            }),
        ),
        (
            1002,
            85.00,
            Box::new(DigitalWallet {
                handle: "@ferris_pay".to_string(),
                balance: 50.00, // Trigger insufficient balance check!
            }),
        ),
        (
            1003,
            4_500.00,
            Box::new(BankWire {
                company_iban: "DE89-3704-0044".to_string(),
            }),
        ),
    ];

    for (order_id, subtotal, gateway) in &methods {
        run_checkout(*order_id, *subtotal, gateway.as_ref());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_fee_and_authorization_work() {
        let wallet = DigitalWallet {
            handle: "@tester".to_string(),
            balance: 200.0,
        };
        assert!((wallet.processing_fee(100.0) - 1.5).abs() < 1e-6);
        assert!(wallet.authorize(150.0).is_ok());
        assert!(wallet.authorize(250.0).is_err());
    }
}
