// ============================================================================
// Module 10: Smart Pointers (`Box`, `Arc`, `Mutex`) & Multi-Threading
// Run this file with: cargo run -p smart-pointers-and-concurrency
// ============================================================================

use std::sync::{mpsc, Arc, Mutex};
use std::thread;

fn main() {
    println!("=== 🚀 Module 10: Smart Pointers & Fearless Concurrency ===\n");

    // 1. `Box<T>`: Allocating data explicitly on the heap
    let heap_matrix = Box::new([1.0_f32, 0.0, 0.0, 1.0]);
    println!("1. Box<T> on the heap -> Identity 2x2: {heap_matrix:?}\n");

    // 2. Multi-threading with Channels (`mpsc`: multiple producer, single consumer)
    println!("2. Parallel data chunk sums via `mpsc` channels:");
    let (tx, rx) = mpsc::channel();
    let chunks = vec![vec![1, 2, 3, 4], vec![10, 20, 30, 40], vec![100, 200]];

    for (worker_id, chunk) in chunks.into_iter().enumerate() {
        let sender = tx.clone();
        thread::spawn(move || {
            // `move` transfers ownership of `chunk` and `sender` safely into this OS thread!
            let partial_sum: i32 = chunk.iter().sum();
            sender.send((worker_id, partial_sum)).unwrap();
        });
    }
    drop(tx); // Drop original sender so `rx` knows when all spawned workers finish!

    let mut grand_total = 0;
    for (worker_id, partial) in rx {
        println!("   Worker #{worker_id} finished -> partial sum = {partial}");
        grand_total += partial;
    }
    println!("   Combined total across threads = {grand_total}\n");

    // 3. Shared Mutable State across 4 threads using `Arc<Mutex<T>>`
    let processed_batches = Arc::new(Mutex::new(0_u32));
    let mut handles = Vec::new();

    for _ in 0..4 {
        let counter_handle = Arc::clone(&processed_batches);
        let handle = thread::spawn(move || {
            for _ in 0..250 {
                let mut guard = counter_handle.lock().unwrap();
                *guard += 1;
            } // Lock is automatically released right here when `guard` goes out of scope!
        });
        handles.push(handle);
    }

    for h in handles {
        h.join().unwrap();
    }

    println!(
        "3. `Arc<Mutex<u32>>` across 4 threads (4 x 250) -> Exact count: {}",
        *processed_batches.lock().unwrap()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_counter_has_zero_lost_updates() {
        let shared = Arc::new(Mutex::new(0));
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let c = Arc::clone(&shared);
                thread::spawn(move || {
                    for _ in 0..100 {
                        *c.lock().unwrap() += 1;
                    }
                })
            })
            .collect();

        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(*shared.lock().unwrap(), 800);
    }
}
