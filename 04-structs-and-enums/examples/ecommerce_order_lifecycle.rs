// ============================================================================
// 🛒 Real-World Example 1: E-Commerce Order Lifecycle Tracker
// Run:  cargo run -p structs-and-enums --example ecommerce_order_lifecycle
// Test: cargo test -p structs-and-enums --example ecommerce_order_lifecycle
// ============================================================================
//
// Why Rust shines here:
// In many languages, an `Order` class has nullable fields scattered everywhere:
// `transaction_id = null`, `tracking_code = null`, `signed_by = null`, `cancel_reason = null`.
// Bugs happen when an order is marked "Draft" yet somehow has a `signed_by` name!
//
// In Rust, `enum OrderState` makes IMPOSSIBLE STATES UNREPRESENTABLE:
// Each stage of the order lifecycle carries ONLY the data valid for that stage!
// ============================================================================

/// Represents a single line item in an online shopping order.
#[derive(Debug, Clone, PartialEq)]
struct LineItem {
    sku: String,
    title: String,
    quantity: u32,
    unit_price: f64,
}

impl LineItem {
    fn new(sku: &str, title: &str, quantity: u32, unit_price: f64) -> Self {
        Self {
            sku: String::from(sku),
            title: String::from(title),
            quantity,
            unit_price,
        }
    }

    fn subtotal(&self) -> f64 {
        self.unit_price * f64::from(self.quantity)
    }
}

/// Every order is in ONE — and only one — state at any moment.
#[derive(Debug, Clone, PartialEq)]
enum OrderState {
    Draft,
    Paid {
        transaction_id: String,
    },
    Shipped {
        carrier: String,
        tracking_code: String,
    },
    Delivered {
        signed_by: String,
    },
    Cancelled {
        reason: String,
    },
}

impl OrderState {
    /// Human-readable status banner using exhaustive `match`.
    fn status_badge(&self) -> String {
        match self {
            Self::Draft => String::from("📝 DRAFT (Awaiting payment)"),
            Self::Paid { transaction_id } => {
                format!("💳 PAID (Txn: {transaction_id})")
            }
            Self::Shipped {
                carrier,
                tracking_code,
            } => {
                format!("🚚 SHIPPED via {carrier} (Tracking: {tracking_code})")
            }
            Self::Delivered { signed_by } => {
                format!("📦 DELIVERED (Signed by: {signed_by})")
            }
            Self::Cancelled { reason } => {
                format!("❌ CANCELLED (Reason: {reason})")
            }
        }
    }
}

/// Feedback returned whenever someone attempts a state transition on an `Order`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum TransitionOutcome {
    Updated(String),
    Rejected(String),
}

/// Complete online store order combining a `struct` ("AND" fields) with `OrderState` ("OR" state)
/// and `Option<f64>` for an optional percentage discount coupon!
#[derive(Debug, Clone)]
struct Order {
    order_id: u64,
    customer_name: String,
    items: [LineItem; 2],
    discount_pct: Option<f64>,
    state: OrderState,
}

impl Order {
    fn new(order_id: u64, customer_name: &str, items: [LineItem; 2]) -> Self {
        Self {
            order_id,
            customer_name: String::from(customer_name),
            items,
            discount_pct: None,
            state: OrderState::Draft,
        }
    }

    /// Applies a percentage coupon (0.0..=100.0) ONLY while the order is still in `Draft`.
    fn apply_coupon(&mut self, percent: f64) -> TransitionOutcome {
        if !matches!(self.state, OrderState::Draft) {
            return TransitionOutcome::Rejected(String::from(
                "Coupons can only be applied before payment!",
            ));
        }

        let clamped = percent.clamp(0.0, 100.0);
        self.discount_pct = Some(clamped);
        TransitionOutcome::Updated(format!("Applied {clamped:.1}% discount coupon."))
    }

    /// Gross subtotal before any coupon discount.
    fn subtotal(&self) -> f64 {
        self.items[0].subtotal() + self.items[1].subtotal()
    }

    /// Final total using `Option<f64>` pattern matching (`match` with guard!).
    fn final_total(&self) -> f64 {
        let base = self.subtotal();
        match self.discount_pct {
            Some(pct) if pct > 0.0 => base * (1.0 - pct / 100.0),
            Some(_) | None => base,
        }
    }

    /// Transitions `Draft` -> `Paid`.
    fn pay(&mut self, transaction_id: &str) -> TransitionOutcome {
        match &self.state {
            OrderState::Draft => {
                self.state = OrderState::Paid {
                    transaction_id: String::from(transaction_id),
                };
                TransitionOutcome::Updated(format!("Payment confirmed ({transaction_id})."))
            }
            other => TransitionOutcome::Rejected(format!(
                "Cannot pay when order is already in state: {}",
                other.status_badge()
            )),
        }
    }

    /// Transitions `Paid` -> `Shipped`.
    fn ship(&mut self, carrier: &str, tracking_code: &str) -> TransitionOutcome {
        match &self.state {
            OrderState::Paid { .. } => {
                self.state = OrderState::Shipped {
                    carrier: String::from(carrier),
                    tracking_code: String::from(tracking_code),
                };
                TransitionOutcome::Updated(format!("Handed over to {carrier} ({tracking_code})."))
            }
            other => TransitionOutcome::Rejected(format!(
                "Cannot ship order before payment! Current: {}",
                other.status_badge()
            )),
        }
    }

    /// Transitions `Shipped` -> `Delivered`.
    fn deliver(&mut self, signed_by: &str) -> TransitionOutcome {
        match &self.state {
            OrderState::Shipped { .. } => {
                self.state = OrderState::Delivered {
                    signed_by: String::from(signed_by),
                };
                TransitionOutcome::Updated(format!("Package signed for by {signed_by}."))
            }
            other => TransitionOutcome::Rejected(format!(
                "Cannot mark delivered unless shipped! Current: {}",
                other.status_badge()
            )),
        }
    }

    /// Cancels an order ONLY if it hasn't shipped or been delivered yet!
    fn cancel(&mut self, reason: &str) -> TransitionOutcome {
        match &self.state {
            OrderState::Draft | OrderState::Paid { .. } => {
                self.state = OrderState::Cancelled {
                    reason: String::from(reason),
                };
                TransitionOutcome::Updated(format!("Order cancelled: {reason}"))
            }
            OrderState::Shipped { .. } | OrderState::Delivered { .. } => {
                TransitionOutcome::Rejected(String::from(
                    "Too late to cancel — parcel has already left the warehouse!",
                ))
            }
            OrderState::Cancelled { .. } => {
                TransitionOutcome::Rejected(String::from("Order is already cancelled."))
            }
        }
    }

    /// Generates a formatted receipt showing items, optional coupon, and current state.
    fn receipt_summary(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "🧾 ORDER #{} — Customer: {}\n",
            self.order_id, self.customer_name
        ));
        out.push_str(&format!("   Status : {}\n", self.state.status_badge()));
        out.push_str("   Items  :\n");
        for item in &self.items {
            out.push_str(&format!(
                "     • [{}] {} (x{}) @ ${:.2} = ${:.2}\n",
                item.sku,
                item.title,
                item.quantity,
                item.unit_price,
                item.subtotal()
            ));
        }
        out.push_str(&format!("   Gross  : ${:.2}\n", self.subtotal()));
        if let Some(pct) = self.discount_pct {
            let saved = self.subtotal() - self.final_total();
            out.push_str(&format!("   Coupon : -{pct:.1}% (Saved ${saved:.2})\n"));
        } else {
            out.push_str("   Coupon : None applied\n");
        }
        out.push_str(&format!("   TOTAL  : ${:.2}", self.final_total()));
        out
    }
}

fn log_step(step_label: &str, outcome: TransitionOutcome) {
    match outcome {
        TransitionOutcome::Updated(msg) => println!("  ✅ [{step_label}] {msg}"),
        TransitionOutcome::Rejected(err) => println!("  🛑 [{step_label}] BLOCKED: {err}"),
    }
}

fn main() {
    println!("==============================================================");
    println!("🛒 Real-World Rust: E-Commerce Order Lifecycle State Machine");
    println!("==============================================================\n");

    let items = [
        LineItem::new(
            "KB-RUST-01",
            "Mechanical Keycap Set (Ferris Edition)",
            1,
            79.00,
        ),
        LineItem::new("BK-RUST-02", "Zero-to-Hero Rust Handbook", 2, 30.50),
    ];

    let mut order = Order::new(5001, "Ada Lovelace", items);
    println!("{}\n", order.receipt_summary());

    println!("--- Simulating Lifecycle & Guarded State Transitions ---");
    // 1. Try shipping BEFORE paying -> safely blocked!
    log_step("Ship Early?", order.ship("DHL", "DHL-998877"));

    // 2. Apply a 15% discount coupon while in Draft
    log_step("Apply Coupon", order.apply_coupon(15.0));

    // 3. Pay for the order
    log_step("Pay Order", order.pay("TXN-84920-STRIPE"));

    // 4. Try sneaking in another coupon AFTER paying -> safely blocked!
    log_step("Late Coupon?", order.apply_coupon(50.0));

    // 5. Ship and deliver the parcel
    log_step("Ship Parcel", order.ship("FedEx", "FX-2026-RUST"));
    log_step("Cancel Late?", order.cancel("Changed my mind"));
    log_step("Deliver", order.deliver("Ada Lovelace (Front Desk)"));

    println!("\n--- Final Receipt ---");
    println!("{}", order.receipt_summary());

    // Demonstrate a second order that cancels cleanly before shipping
    println!("\n--- Second Order (Cancelled Cleanly Before Shipping) ---");
    let mut second_order = Order::new(
        5002,
        "Alan Turing",
        [
            LineItem::new("CB-USB-C", "Braided USB-C Cable", 2, 12.00),
            LineItem::new("MG-CRAB", "Insulated Ferris Mug", 1, 24.00),
        ],
    );
    log_step("Pay #5002", second_order.pay("TXN-99100-PAYPAL"));
    log_step(
        "Cancel #5002",
        second_order.cancel("Ordered wrong cable length"),
    );
    println!("\n{}", second_order.receipt_summary());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_order() -> Order {
        Order::new(
            100,
            "Grace Hopper",
            [
                LineItem::new("A1", "Compiler Sticker", 2, 5.0),
                LineItem::new("B2", "Desk Mat", 1, 30.0),
            ],
        )
    }

    #[test]
    fn happy_path_draft_to_delivered_with_coupon() {
        let mut order = sample_order();
        assert_eq!(order.subtotal(), 40.0);
        assert_eq!(order.final_total(), 40.0);

        assert!(matches!(
            order.apply_coupon(25.0),
            TransitionOutcome::Updated(_)
        ));
        assert!((order.final_total() - 30.0).abs() < f64::EPSILON);

        assert!(matches!(order.pay("TXN-1"), TransitionOutcome::Updated(_)));
        assert!(matches!(
            order.ship("UPS", "1Z999"),
            TransitionOutcome::Updated(_)
        ));
        assert!(matches!(
            order.deliver("Grace Hopper"),
            TransitionOutcome::Updated(_)
        ));

        assert_eq!(
            order.state,
            OrderState::Delivered {
                signed_by: String::from("Grace Hopper")
            }
        );
    }

    #[test]
    fn illegal_state_transitions_are_rejected() {
        let mut order = sample_order();
        // Cannot ship or deliver a Draft order
        assert!(matches!(
            order.ship("DHL", "000"),
            TransitionOutcome::Rejected(_)
        ));
        assert!(matches!(
            order.deliver("Nobody"),
            TransitionOutcome::Rejected(_)
        ));

        // Once shipped, cancellation is rejected
        order.pay("TXN-2");
        order.ship("DHL", "111");
        assert!(matches!(
            order.cancel("Too late"),
            TransitionOutcome::Rejected(_)
        ));
    }

    #[test]
    fn cancellation_works_while_draft_or_paid() {
        let mut order = sample_order();
        order.pay("TXN-3");
        assert!(matches!(
            order.cancel("Customer requested refund"),
            TransitionOutcome::Updated(_)
        ));
        assert!(matches!(order.state, OrderState::Cancelled { .. }));
    }
}
