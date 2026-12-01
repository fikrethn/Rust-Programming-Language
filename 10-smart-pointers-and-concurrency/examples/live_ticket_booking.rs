// ============================================================================
// Hands-On Example: Concurrent Concert Ticket Booking (`Arc<Mutex<T>>`)
// 6 buyers race simultaneously for 4 VIP seats — zero double-booking!
// Run with: cargo run -p smart-pointers-and-concurrency --example live_ticket_booking
// ============================================================================

use std::sync::{Arc, Mutex};
use std::thread;

struct ConcertVenue {
    available_seats: Vec<&'static str>,
    sold_log: Vec<String>,
}

impl ConcertVenue {
    fn new(seats: Vec<&'static str>) -> Self {
        Self {
            available_seats: seats,
            sold_log: Vec::new(),
        }
    }

    /// Protected inside a `Mutex`, so two buyers can NEVER grab the same seat!
    fn try_book_seat(&mut self, buyer_name: &str) -> Result<&'static str, &'static str> {
        match self.available_seats.pop() {
            Some(seat_code) => {
                self.sold_log
                    .push(format!("{buyer_name} booked seat {seat_code}"));
                Ok(seat_code)
            }
            None => Err("SOLD OUT — no VIP seats remaining"),
        }
    }
}

fn main() {
    println!("============================================================");
    println!("🎟️ Concurrent VIP Concert Ticket Booking (`Arc<Mutex<T>>`)");
    println!("============================================================\n");

    let venue = Arc::new(Mutex::new(ConcertVenue::new(vec![
        "VIP-A4", "VIP-A3", "VIP-A2", "VIP-A1",
    ])));

    let buyers = ["Alice", "Bob", "Cem", "Deniz", "Elena", "Faruk"];
    let mut handles = Vec::new();

    for buyer in buyers {
        let venue_ref = Arc::clone(&venue);
        handles.push(thread::spawn(move || {
            let mut guard = venue_ref.lock().unwrap();
            match guard.try_book_seat(buyer) {
                Ok(seat) => format!("✅ {buyer:<6} -> Confirmed seat {seat}"),
                Err(msg) => format!("❌ {buyer:<6} -> {msg}"),
            }
        }));
    }

    for handle in handles {
        println!("  {}", handle.join().unwrap());
    }

    let final_state = venue.lock().unwrap();
    println!(
        "\n📊 Audit Check: {} seats sold, {} seats remaining (Zero double-bookings!)",
        final_state.sold_log.len(),
        final_state.available_seats.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_oversells_under_concurrent_demand() {
        let venue = Arc::new(Mutex::new(ConcertVenue::new(vec!["S1", "S2", "S3"])));
        let handles: Vec<_> = (0..10)
            .map(|i| {
                let v = Arc::clone(&venue);
                thread::spawn(move || v.lock().unwrap().try_book_seat(&format!("User{i}")).is_ok())
            })
            .collect();

        let successes = handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .filter(|&booked| booked)
            .count();
        assert_eq!(successes, 3);
        assert!(venue.lock().unwrap().available_seats.is_empty());
    }
}
