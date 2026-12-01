// ============================================================================
// Module 10: Smart Pointers (`Box`, `Rc`, `Arc`, `Mutex`) & Concurrency
// Run with: cargo run -p smart-pointers-and-concurrency
// ============================================================================

use std::rc::Rc;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

/// Recursive tree node — only possible with `Box` giving it a known pointer size!
#[derive(Debug)]
enum BinaryTree {
    Node {
        value: i32,
        left: Box<BinaryTree>,
        right: Box<BinaryTree>,
    },
    Empty,
}

impl BinaryTree {
    fn leaf(value: i32) -> Box<Self> {
        Box::new(BinaryTree::Node {
            value,
            left: Box::new(BinaryTree::Empty),
            right: Box::new(BinaryTree::Empty),
        })
    }

    fn sum(&self) -> i32 {
        match self {
            BinaryTree::Node { value, left, right } => value + left.sum() + right.sum(),
            BinaryTree::Empty => 0,
        }
    }
}

fn main() {
    println!("=== 🚀 Module 10: Smart Pointers & Fearless Concurrency ===\n");

    // 1. `Box<T>` enabling recursive data structures on the Heap
    let tree = BinaryTree::Node {
        value: 10,
        left: BinaryTree::leaf(5),
        right: BinaryTree::leaf(15),
    };
    println!(
        "1️⃣ `Box<T>` Recursive BinaryTree sum (10 + 5 + 15) = {}",
        tree.sum()
    );

    // 2. `Rc<T>` sharing read-only config within a single thread
    let shared_vocab = Rc::new(vec!["<bos>", "rust", "ai", "<eos>"]);
    let reader_a = Rc::clone(&shared_vocab);
    let reader_b = Rc::clone(&shared_vocab);
    println!(
        "2️⃣ `Rc<T>` single-thread reference count = {} (readers see {} tokens)\n",
        Rc::strong_count(&shared_vocab),
        reader_a.len().min(reader_b.len())
    );

    // 3. Message Passing across OS threads with `mpsc::channel`
    println!("3️⃣ Parallel chunk sums via `mpsc` channels:");
    let (tx, rx) = mpsc::channel();
    let chunks = [vec![1, 2, 3, 4], vec![10, 20, 30, 40], vec![100, 200]];

    for (worker_id, chunk) in chunks.into_iter().enumerate() {
        let sender = tx.clone();
        thread::spawn(move || {
            let partial_sum: i32 = chunk.iter().sum();
            sender.send((worker_id, partial_sum)).unwrap();
        });
    }
    drop(tx); // Close original sender so `rx` finishes cleanly once workers exit!

    let mut grand_total = 0;
    for (worker_id, partial) in rx {
        println!("   Worker #{worker_id} -> partial sum = {partial}");
        grand_total += partial;
    }
    println!("   Combined total = {grand_total}\n");

    // 4. `Arc<Mutex<T>>` safely mutating shared state across 4 OS threads
    let processed_batches = Arc::new(Mutex::new(0_u32));
    let mut handles = Vec::new();

    for _ in 0..4 {
        let counter_handle = Arc::clone(&processed_batches);
        handles.push(thread::spawn(move || {
            for _ in 0..250 {
                *counter_handle.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "4️⃣ `Arc<Mutex<u32>>` across 4 threads (4 x 250) = {}\n",
        *processed_batches.lock().unwrap()
    );

    // 5. Modern `thread::scope`: borrow local slices across threads with ZERO cloning!
    let data = [2, 4, 6, 8, 10, 12];
    let (left_half, right_half) = data.split_at(3);
    let scoped_sum = thread::scope(|s| {
        let t1 = s.spawn(|| left_half.iter().sum::<i32>());
        let t2 = s.spawn(|| right_half.iter().sum::<i32>());
        t1.join().unwrap() + t2.join().unwrap()
    });
    println!("5️⃣ Zero-clone `thread::scope` parallel sum of {data:?} = {scoped_sum}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_tree_sums_recursively() {
        let root = BinaryTree::Node {
            value: 7,
            left: BinaryTree::leaf(3),
            right: BinaryTree::leaf(11),
        };
        assert_eq!(root.sum(), 21);
    }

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
