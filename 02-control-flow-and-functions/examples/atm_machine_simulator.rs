// ============================================================================
// Real-World Example 1: ATM Transaction Simulator 🏧
// Run with:
//     cargo run -p control-flow-and-functions --example atm_machine_simulator
//
// Concepts demonstrated in a relatable everyday scenario:
//   • 3-attempt `while` loop for PIN security verification
//   • Helper functions with clear parameters and return values
//   • Early `return` guard clauses protecting against overdrafts & bad inputs
//   • `for` loop stepping through a scripted day of banking transactions
//   • `if / else` expressions computing customer loyalty tiers
// ============================================================================

// Transaction codes: `'D'` = Deposit, `'W'` = Withdraw
fn main() {
    println!("============================================================");
    println!("  🏧 RUST NATIONAL BANK — ATM TRANSACTION SIMULATOR");
    println!("============================================================\n");

    let secret_pin: u16 = 4826;
    // Scripted keypad entries by the customer: two typos, then the right PIN!
    let keypad_attempts = [1234, 9999, 4826];

    println!("🔐 Step 1: Card Inserted — Verifying 4-Digit PIN (Max 3 Tries)");
    let unlocked = verify_pin_with_retries(&keypad_attempts, secret_pin);

    if !unlocked {
        println!("🚨 CARD LOCKED after 3 failed PIN attempts. Please visit a branch.");
        return; // Early exit from `main` — never run transactions when locked!
    }
    println!();

    // Starting account state (`mut` because transactions update these values)
    let starting_balance = 500.00;
    let mut balance = starting_balance;
    let mut daily_limit_remaining = 400.00;

    let mut total_deposited = 0.0;
    let mut total_withdrawn = 0.0;
    let mut approved_count: u32 = 0;
    let mut declined_count: u32 = 0;

    // Scripted sequence: (Action `'D'` or `'W'`, Amount in USD, Memo)
    let transactions = [
        ('D', 250.00, "Paycheck cash deposit"),
        ('W', 120.00, "Grocery & utility cash"),
        ('D', -25.00, "Accidental negative deposit entry"),
        ('W', 900.00, "Attempted overdraft withdrawal"),
        ('W', 320.00, "Exceeds remaining $400/day ATM limit"),
        ('W', 200.00, "Travel pocket money"),
    ];

    println!(
        "💳 Step 2: Processing {} Queued Transactions (Starting Balance: ${starting_balance:.2})",
        transactions.len()
    );
    println!("------------------------------------------------------------");

    for (index, &(kind, amount, memo)) in transactions.iter().enumerate() {
        let step_no = index + 1;

        if kind == 'D' {
            let (new_balance, ok, message) = process_deposit(balance, amount);
            balance = new_balance;

            if ok {
                total_deposited += amount;
                approved_count += 1;
                println!(
                    "  #{step_no} [DEPOSIT  +${amount:>6.2}] ✅ {message} ({memo}) -> Bal: ${balance:.2}"
                );
            } else {
                declined_count += 1;
                println!(
                    "  #{step_no} [DEPOSIT   ${amount:>6.2}] ❌ {message} ({memo}) -> Bal: ${balance:.2}"
                );
            }
        } else {
            let (new_balance, new_limit, ok, message) =
                process_withdrawal(balance, amount, daily_limit_remaining);
            balance = new_balance;
            daily_limit_remaining = new_limit;

            if ok {
                total_withdrawn += amount;
                approved_count += 1;
                println!(
                    "  #{step_no} [WITHDRAW -${amount:>6.2}] ✅ {message} ({memo}) -> Bal: ${balance:.2}"
                );
            } else {
                declined_count += 1;
                println!(
                    "  #{step_no} [WITHDRAW  ${amount:>6.2}] ❌ {message} ({memo}) -> Bal: ${balance:.2}"
                );
            }
        }
    }

    println!("------------------------------------------------------------\n");

    // Step 3: Print formatted paper receipt using helper functions
    print_receipt(
        starting_balance,
        total_deposited,
        total_withdrawn,
        balance,
        daily_limit_remaining,
        approved_count,
        declined_count,
    );
}

/// Checks up to 3 keypad PIN entries using a `while` loop.
/// Returns `true` as soon as the right PIN is entered, or `false` after 3 misses.
fn verify_pin_with_retries(entered_pins: &[u16], actual_pin: u16) -> bool {
    let max_attempts = 3;
    let mut attempt = 0;

    while attempt < max_attempts && attempt < entered_pins.len() {
        let guess = entered_pins[attempt];
        let human_try = attempt + 1;

        if guess == actual_pin {
            println!("  Attempt {human_try}/{max_attempts}: PIN **** -> ✅ Access Granted!");
            return true; // 🚪 Early return: stop asking once verified!
        }

        let tries_left = max_attempts - human_try;
        println!(
            "  Attempt {human_try}/{max_attempts}: PIN {guess} -> ❌ Incorrect ({tries_left} tries remaining)"
        );
        attempt += 1;
    }

    false // Tail expression: all allowed attempts failed
}

/// Validates and applies a deposit.
/// Returns `(updated_balance, was_approved, status_message)`.
fn process_deposit(balance: f64, amount: f64) -> (f64, bool, &'static str) {
    if amount <= 0.0 {
        // 🚪 Guard clause: reject $0 or negative deposits without touching balance
        return (balance, false, "Declined: Deposit must be > $0.00");
    }

    (balance + amount, true, "Approved")
}

/// Validates and applies an ATM withdrawal, guarding against:
/// 1. Zero or negative amounts
/// 2. Insufficient account funds (overdraft protection!)
/// 3. Exceeding the daily ATM cash withdrawal limit
fn process_withdrawal(
    balance: f64,
    amount: f64,
    daily_limit_left: f64,
) -> (f64, f64, bool, &'static str) {
    if amount <= 0.0 {
        return (
            balance,
            daily_limit_left,
            false,
            "Declined: Withdrawal must be > $0.00",
        );
    }

    if amount > balance {
        return (
            balance,
            daily_limit_left,
            false,
            "Declined: Insufficient funds (overdraft blocked)",
        );
    }

    if amount > daily_limit_left {
        return (
            balance,
            daily_limit_left,
            false,
            "Declined: Exceeds daily ATM cash limit",
        );
    }

    // ✅ All security & balance checks passed!
    (
        balance - amount,
        daily_limit_left - amount,
        true,
        "Approved",
    )
}

/// Uses an `if / else if / else` expression to classify the account's reward tier.
fn reward_tier(balance: f64) -> &'static str {
    if balance >= 1_000.0 {
        "💎 Platinum Saver"
    } else if balance >= 400.0 {
        "🥇 Gold Member"
    } else {
        "🌱 Standard Checking"
    }
}

/// Prints a clean ATM paper receipt summary (returns `()` unit).
fn print_receipt(
    opening: f64,
    deposited: f64,
    withdrawn: f64,
    closing: f64,
    limit_left: f64,
    approved: u32,
    declined: u32,
) {
    let tier = reward_tier(closing);

    println!("🧾 ================ ATM SESSION RECEIPT ================");
    println!("   Opening Balance          : ${opening:>9.2}");
    println!("   Total Cash Deposited (+) : ${deposited:>9.2}");
    println!("   Total Cash Withdrawn (-) : ${withdrawn:>9.2}");
    println!("   -----------------------------------------------------");
    println!("   Closing Available Balance: ${closing:>9.2}");
    println!("   Remaining Daily ATM Limit: ${limit_left:>9.2}");
    println!("   Transactions             : {approved} approved, {declined} declined");
    println!("   Customer Loyalty Tier    : {tier}");
    println!("========================================================");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pin_verification_lockout_and_success() {
        assert!(verify_pin_with_retries(&[1111, 4826], 4826));
        assert!(!verify_pin_with_retries(&[1111, 2222, 3333, 4826], 4826)); // 4th try ignored!
    }

    #[test]
    fn test_deposit_guard_and_approval() {
        let (bal, ok, _) = process_deposit(100.0, -50.0);
        assert!(!ok);
        assert!((bal - 100.0).abs() < 1e-6);

        let (bal2, ok2, _) = process_deposit(100.0, 45.5);
        assert!(ok2);
        assert!((bal2 - 145.5).abs() < 1e-6);
    }

    #[test]
    fn test_withdrawal_overdraft_and_daily_limit_guards() {
        // Overdraft blocked
        let (bal, _, ok, _) = process_withdrawal(100.0, 150.0, 400.0);
        assert!(!ok);
        assert!((bal - 100.0).abs() < 1e-6);

        // Daily limit blocked even when balance is high
        let (bal2, lim2, ok2, _) = process_withdrawal(1_000.0, 250.0, 200.0);
        assert!(!ok2);
        assert!((bal2 - 1_000.0).abs() < 1e-6);
        assert!((lim2 - 200.0).abs() < 1e-6);

        // Valid withdrawal updates both balance and remaining daily limit
        let (bal3, lim3, ok3, _) = process_withdrawal(500.0, 120.0, 400.0);
        assert!(ok3);
        assert!((bal3 - 380.0).abs() < 1e-6);
        assert!((lim3 - 280.0).abs() < 1e-6);
    }
}
