// ============================================================================
// Hands-On Example: Safe Banking Wire Transfer Validator
// Run with: cargo run -p error-handling --example bank_transfer_validator
// ============================================================================

use std::fmt;

#[derive(Debug, Clone)]
struct BankAccount {
    iban: String,
    owner: String,
    balance_cents: u64,
    frozen: bool,
    daily_remaining_cents: u64,
}

impl BankAccount {
    fn new(iban: &str, owner: &str, balance_usd: f64, daily_limit_usd: f64) -> Self {
        Self {
            iban: iban.to_string(),
            owner: owner.to_string(),
            balance_cents: (balance_usd * 100.0).round() as u64,
            frozen: false,
            daily_remaining_cents: (daily_limit_usd * 100.0).round() as u64,
        }
    }

    fn balance_usd(&self) -> f64 {
        self.balance_cents as f64 / 100.0
    }
}

#[derive(Debug, PartialEq)]
enum TransferError {
    ZeroOrNegativeAmount,
    SameAccountTransfer,
    AccountFrozen {
        owner: String,
    },
    DailyLimitExceeded {
        requested_cents: u64,
        remaining_cents: u64,
    },
    InsufficientFunds {
        requested_cents: u64,
        available_cents: u64,
    },
}

impl fmt::Display for TransferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransferError::ZeroOrNegativeAmount => {
                write!(f, "Transfer amount must be greater than $0.00")
            }
            TransferError::SameAccountTransfer => {
                write!(f, "Source and destination accounts cannot be identical")
            }
            TransferError::AccountFrozen { owner } => {
                write!(f, "Account belonging to '{owner}' is currently frozen")
            }
            TransferError::DailyLimitExceeded {
                requested_cents,
                remaining_cents,
            } => write!(
                f,
                "Amount (${:.2}) exceeds remaining daily limit (${:.2})",
                *requested_cents as f64 / 100.0,
                *remaining_cents as f64 / 100.0
            ),
            TransferError::InsufficientFunds {
                requested_cents,
                available_cents,
            } => write!(
                f,
                "Insufficient funds: requested ${:.2}, but only ${:.2} available",
                *requested_cents as f64 / 100.0,
                *available_cents as f64 / 100.0
            ),
        }
    }
}

fn ensure_active(account: &BankAccount) -> Result<(), TransferError> {
    if account.frozen {
        Err(TransferError::AccountFrozen {
            owner: account.owner.clone(),
        })
    } else {
        Ok(())
    }
}

/// Validates every rule BEFORE touching a single cent — atomic & crash-free!
fn execute_transfer(
    from: &mut BankAccount,
    to: &mut BankAccount,
    amount_usd: f64,
) -> Result<String, TransferError> {
    if amount_usd <= 0.0 {
        return Err(TransferError::ZeroOrNegativeAmount);
    }
    if from.iban == to.iban {
        return Err(TransferError::SameAccountTransfer);
    }

    // Notice how `?` reads like a clean security checklist!
    ensure_active(from)?;
    ensure_active(to)?;

    let cents = (amount_usd * 100.0).round() as u64;

    if cents > from.daily_remaining_cents {
        return Err(TransferError::DailyLimitExceeded {
            requested_cents: cents,
            remaining_cents: from.daily_remaining_cents,
        });
    }
    if cents > from.balance_cents {
        return Err(TransferError::InsufficientFunds {
            requested_cents: cents,
            available_cents: from.balance_cents,
        });
    }

    // All checks passed! Commit balance changes safely:
    from.balance_cents -= cents;
    from.daily_remaining_cents -= cents;
    to.balance_cents += cents;

    Ok(format!(
        "Transferred ${amount_usd:.2} from {} to {} (New sender balance: ${:.2})",
        from.owner,
        to.owner,
        from.balance_usd()
    ))
}

fn main() {
    println!("============================================================");
    println!("🏦 Safe Banking Wire Transfer Engine (Result<T, E> Showcase)");
    println!("============================================================\n");

    let mut alice = BankAccount::new("TR01-ALICE", "Alice", 1_200.00, 800.00);
    let mut bob = BankAccount::new("TR02-BOB", "Bob", 350.00, 500.00);
    let mut vault = BankAccount::new("TR99-VAULT", "Security Vault", 50_000.00, 1_000.00);
    vault.frozen = true;

    let scenarios = [
        ("Valid $250 rent share", 250.00, false),
        ("Negative -$10 exploit attempt", -10.00, false),
        ("Exceeds $800 daily limit ($600 left)", 650.00, false),
        ("Transfer into frozen account", 50.00, true),
    ];

    for (label, amount, to_frozen_vault) in scenarios {
        println!("▶ Scenario: {label}");
        let outcome = if to_frozen_vault {
            execute_transfer(&mut alice, &mut vault, amount)
        } else {
            execute_transfer(&mut alice, &mut bob, amount)
        };

        match outcome {
            Ok(receipt) => println!("  ✅ SUCCESS: {receipt}\n"),
            Err(err) => println!("  ❌ BLOCKED: {err}\n"),
        }
    }

    println!(
        "Final Ledger -> Alice: ${:.2} | Bob: ${:.2}",
        alice.balance_usd(),
        bob.balance_usd()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_transfer_leaves_balances_untouched() {
        let mut a = BankAccount::new("A1", "Alice", 100.0, 500.0);
        let mut b = BankAccount::new("B1", "Bob", 50.0, 500.0);

        let err = execute_transfer(&mut a, &mut b, 250.0).unwrap_err();
        assert!(matches!(err, TransferError::InsufficientFunds { .. }));
        assert_eq!(a.balance_cents, 10_000);
        assert_eq!(b.balance_cents, 5_000);
    }
}
