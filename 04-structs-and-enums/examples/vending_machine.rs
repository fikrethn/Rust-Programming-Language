// ============================================================================
// 🍫 Real-World Example 2: Smart Vending Machine Simulator
// Run:  cargo run -p structs-and-enums --example vending_machine
// Test: cargo test -p structs-and-enums --example vending_machine
// ============================================================================
//
// Concepts showcased in action:
//   1. `Option<Snack>` for machine slots (a slot either holds `Some(Snack)` or `None`!).
//   2. `enum Coin` with an `impl` method converting coin variants to cents.
//   3. `enum VendOutcome` (`Dispensed`, `OutOfStock`, `NeedMoreMoney`, `InvalidSlot`)
//      so callers MUST handle every real-world vending scenario!
//   4. Exact change calculation (`ChangeBreakdown`) in quarters, dimes, nickels, pennies.
// ============================================================================

/// Coins accepted by the vending machine's coin slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Coin {
    Nickel,
    Dime,
    Quarter,
    Dollar,
}

impl Coin {
    /// Returns the monetary value of the coin in integer cents (avoids float rounding bugs!).
    fn cents(self) -> u32 {
        match self {
            Self::Nickel => 5,
            Self::Dime => 10,
            Self::Quarter => 25,
            Self::Dollar => 100,
        }
    }
}

/// Represents a stocked snack slot inside the machine.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Snack {
    code: &'static str,
    name: String,
    price_cents: u32,
    quantity: u32,
}

impl Snack {
    fn new(code: &'static str, name: &str, price_cents: u32, quantity: u32) -> Self {
        Self {
            code,
            name: String::from(name),
            price_cents,
            quantity,
        }
    }
}

/// Exact coin return breakdown when dispensing change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChangeBreakdown {
    total_cents: u32,
    quarters: u32,
    dimes: u32,
    nickels: u32,
    pennies: u32,
}

impl ChangeBreakdown {
    /// Greedy US coin change calculation for any cent amount.
    fn from_cents(amount: u32) -> Self {
        let quarters = amount / 25;
        let rem_after_q = amount % 25;

        let dimes = rem_after_q / 10;
        let rem_after_d = rem_after_q % 10;

        let nickels = rem_after_d / 5;
        let pennies = rem_after_d % 5;

        Self {
            total_cents: amount,
            quarters,
            dimes,
            nickels,
            pennies,
        }
    }

    fn describe(self) -> String {
        if self.total_cents == 0 {
            return String::from("$0.00 (exact amount paid!)");
        }
        format!(
            "${:.2} ({}Q, {}D, {}N, {}P)",
            f64::from(self.total_cents) / 100.0,
            self.quarters,
            self.dimes,
            self.nickels,
            self.pennies
        )
    }
}

/// Every keypad press produces ONE clear, self-describing result!
#[derive(Debug, Clone, PartialEq, Eq)]
enum VendOutcome {
    Dispensed {
        item_name: String,
        change: ChangeBreakdown,
    },
    OutOfStock {
        slot_code: String,
    },
    NeedMoreMoney {
        item_name: String,
        missing_cents: u32,
    },
    InvalidSlot {
        requested_index: usize,
    },
}

/// Smart Vending Machine holding 4 physical spiral slots (`Option<Snack>`).
#[derive(Debug)]
struct VendingMachine {
    slots: [Option<Snack>; 4],
    inserted_cents: u32,
    revenue_cents: u32,
}

impl VendingMachine {
    fn new(slots: [Option<Snack>; 4]) -> Self {
        Self {
            slots,
            inserted_cents: 0,
            revenue_cents: 0,
        }
    }

    /// Inserts a coin and returns the updated credit balance in cents.
    fn insert_coin(&mut self, coin: Coin) -> u32 {
        self.inserted_cents += coin.cents();
        self.inserted_cents
    }

    /// Prints the glass-front display showing every slot (whether `Some(Snack)` or `None`).
    fn print_display(&self) {
        println!("┌──────────────────────────────────────────────────────────┐");
        println!(
            "│ 🏧 SMART VENDING MACHINE   Credit: ${:<6.2}  Vault: ${:<5.2} │",
            f64::from(self.inserted_cents) / 100.0,
            f64::from(self.revenue_cents) / 100.0
        );
        println!("├──────┬──────────────────────────┬──────────┬─────────────┤");
        println!("│ Slot │ Item                     │ Price    │ Stock       │");
        println!("├──────┼──────────────────────────┼──────────┼─────────────┤");

        for (idx, maybe_snack) in self.slots.iter().enumerate() {
            match maybe_snack {
                Some(snack) if snack.quantity > 0 => {
                    println!(
                        "│ [{}]  │ {:<24} │ ${:<7.2} │ {:>2} left     │",
                        snack.code,
                        snack.name,
                        f64::from(snack.price_cents) / 100.0,
                        snack.quantity
                    );
                }
                Some(snack) => {
                    println!(
                        "│ [{}]  │ {:<24} │ ${:<7.2} │ SOLD OUT ❌ │",
                        snack.code,
                        snack.name,
                        f64::from(snack.price_cents) / 100.0
                    );
                }
                None => {
                    println!("│ #{idx}   │ (Empty Spiral Coil)      │   ---    │   ---       │");
                }
            }
        }
        println!("└──────┴──────────────────────────┴──────────┴─────────────┘");
    }

    /// Attempts to buy a snack from `slot_index` (`0..4`).
    /// Notice how `let ... else` and `Option<Snack>` keep every edge case crystal clear!
    fn select_slot(&mut self, slot_index: usize) -> VendOutcome {
        // 1. Check bounds safely (`get_mut` returns `Option<&mut Option<Snack>>`!)
        let Some(slot_entry) = self.slots.get_mut(slot_index) else {
            return VendOutcome::InvalidSlot {
                requested_index: slot_index,
            };
        };

        // 2. Check if the physical coil actually has a product configured (`Option<Snack>`)
        let Some(snack) = slot_entry.as_mut() else {
            return VendOutcome::OutOfStock {
                slot_code: format!("Coil #{slot_index}"),
            };
        };

        // 3. Check remaining quantity
        if snack.quantity == 0 {
            return VendOutcome::OutOfStock {
                slot_code: String::from(snack.code),
            };
        }

        // 4. Check inserted credit against snack price
        if self.inserted_cents < snack.price_cents {
            return VendOutcome::NeedMoreMoney {
                item_name: snack.name.clone(),
                missing_cents: snack.price_cents - self.inserted_cents,
            };
        }

        // 5. All checks passed! Dispense snack, collect revenue, and return exact change.
        snack.quantity -= 1;
        let change_cents = self.inserted_cents - snack.price_cents;
        self.revenue_cents += snack.price_cents;
        self.inserted_cents = 0;

        VendOutcome::Dispensed {
            item_name: snack.name.clone(),
            change: ChangeBreakdown::from_cents(change_cents),
        }
    }

    /// Refunds any unspent credit if the customer presses the Coin Return lever.
    fn refund_credit(&mut self) -> ChangeBreakdown {
        let refunded = self.inserted_cents;
        self.inserted_cents = 0;
        ChangeBreakdown::from_cents(refunded)
    }
}

fn announce_outcome(action: &str, outcome: &VendOutcome) {
    print!("👉 {action}: ");
    match outcome {
        VendOutcome::Dispensed { item_name, change } => {
            println!(
                "✅ Clunk! Dispensed '{}' | Change: {}",
                item_name,
                change.describe()
            );
        }
        VendOutcome::OutOfStock { slot_code } => {
            println!("📭 Sorry, {slot_code} is out of stock! Your credit is untouched.");
        }
        VendOutcome::NeedMoreMoney {
            item_name,
            missing_cents,
        } => {
            println!(
                "🪙 '{}' needs ${:.2} more!",
                item_name,
                f64::from(*missing_cents) / 100.0
            );
        }
        VendOutcome::InvalidSlot { requested_index } => {
            println!("🚫 Slot index #{requested_index} does not exist on the keypad!");
        }
    }
}

fn main() {
    println!("==============================================================");
    println!("🍫 Real-World Rust: Interactive Scripted Smart Vending Machine");
    println!("==============================================================\n");

    let mut machine = VendingMachine::new([
        Some(Snack::new("A1", "Salted Pretzel Twists", 135, 2)),
        Some(Snack::new("A2", "Dark Chocolate Bar", 175, 1)),
        None, // Coil #2 is intentionally unstocked (`None`)!
        Some(Snack::new("B2", "Sparkling Yuzu Soda", 200, 3)),
    ]);

    machine.print_display();
    println!();

    // Scenario 1: Press A1 with insufficient coins -> machine tells exact missing cents!
    println!("--- Scenario 1: Inserting $1.00 and pressing [A1] ($1.35) ---");
    machine.insert_coin(Coin::Dollar);
    let outcome1 = machine.select_slot(0);
    announce_outcome("Select Slot 0 [A1]", &outcome1);

    // Insert 2 Quarters ($0.50 -> total $1.50) and press A1 again -> dispenses + $0.15 change!
    machine.insert_coin(Coin::Quarter);
    machine.insert_coin(Coin::Quarter);
    let outcome2 = machine.select_slot(0);
    announce_outcome("Added 2 Quarters, Select [A1]", &outcome2);

    // Scenario 2: Buy the LAST Dark Chocolate Bar [A2], then try buying it again!
    println!("\n--- Scenario 2: Buying the Last [A2] Bar, Then Testing Sold-Out ---");
    machine.insert_coin(Coin::Dollar);
    machine.insert_coin(Coin::Dollar);
    announce_outcome("Select Slot 1 [A2]", &machine.select_slot(1));

    machine.insert_coin(Coin::Dollar);
    machine.insert_coin(Coin::Quarter);
    machine.insert_coin(Coin::Dime);
    machine.insert_coin(Coin::Nickel);
    announce_outcome("Try Sold-Out Slot 1 [A2]", &machine.select_slot(1));

    // Scenario 3: Try an empty `None` coil and an out-of-bounds slot, then hit Coin Return!
    println!("\n--- Scenario 3: Empty Coil (`None`), Invalid Button & Coin Return ---");
    announce_outcome("Select Empty Coil #2", &machine.select_slot(2));
    announce_outcome("Select Invalid Slot #99", &machine.select_slot(99));

    let refund = machine.refund_credit();
    println!("🔄 Pressed Coin Return -> Refunded {}", refund.describe());

    println!("\n--- Updated Machine Display ---");
    machine.print_display();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_machine() -> VendingMachine {
        VendingMachine::new([
            Some(Snack::new("A1", "Chips", 125, 1)),
            None,
            Some(Snack::new("B1", "Mint Gum", 65, 2)),
            None,
        ])
    }

    #[test]
    fn change_breakdown_computes_greedy_coins() {
        // 41 cents = 1 quarter (25) + 1 dime (10) + 1 nickel (5) + 1 penny (1)
        let change = ChangeBreakdown::from_cents(41);
        assert_eq!(change.quarters, 1);
        assert_eq!(change.dimes, 1);
        assert_eq!(change.nickels, 1);
        assert_eq!(change.pennies, 1);
    }

    #[test]
    fn need_more_money_preserves_credit_until_topped_up() {
        let mut vm = test_machine();
        vm.insert_coin(Coin::Dollar); // 100c

        assert_eq!(
            vm.select_slot(0),
            VendOutcome::NeedMoreMoney {
                item_name: String::from("Chips"),
                missing_cents: 25,
            }
        );
        // Credit is still 100c! Add two dimes + one nickel (25c) -> exact 125c
        vm.insert_coin(Coin::Dime);
        vm.insert_coin(Coin::Dime);
        vm.insert_coin(Coin::Nickel);

        assert_eq!(
            vm.select_slot(0),
            VendOutcome::Dispensed {
                item_name: String::from("Chips"),
                change: ChangeBreakdown::from_cents(0),
            }
        );
        assert_eq!(vm.inserted_cents, 0);
        assert_eq!(vm.revenue_cents, 125);

        // Buying again now yields OutOfStock!
        vm.insert_coin(Coin::Dollar);
        vm.insert_coin(Coin::Quarter);
        assert_eq!(
            vm.select_slot(0),
            VendOutcome::OutOfStock {
                slot_code: String::from("A1"),
            }
        );
    }

    #[test]
    fn empty_slot_and_invalid_slot_are_handled_safely() {
        let mut vm = test_machine();
        vm.insert_coin(Coin::Dollar);

        assert_eq!(
            vm.select_slot(1),
            VendOutcome::OutOfStock {
                slot_code: String::from("Coil #1")
            }
        );
        assert_eq!(
            vm.select_slot(42),
            VendOutcome::InvalidSlot {
                requested_index: 42
            }
        );

        let refunded = vm.refund_credit();
        assert_eq!(refunded.total_cents, 100);
        assert_eq!(refunded.quarters, 4);
    }
}
