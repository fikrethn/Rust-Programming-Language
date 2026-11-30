// ============================================================================
// Module 01: Variables, Mutability & Data Types
// Run this file with: cargo run -p variables-and-data-types
// ============================================================================

// Constants live for the entire program, use SCREAMING_SNAKE_CASE,
// and always require an explicit type annotation.
const SPEED_OF_LIGHT_M_S: u64 = 299_792_458;

fn main() {
    println!("=== 📦 Module 01: Variables & Data Types ===\n");

    // 1. Immutable (`let`) vs Mutable (`let mut`)
    let username = "ferris_dev";
    let mut xp_points = 100;
    println!("Player '{username}' started with {xp_points} XP.");

    xp_points += 50; // Allowed because `xp_points` is marked `mut`
    println!("Player '{username}' leveled up to {xp_points} XP!");
    println!("Constant check — Speed of light: {SPEED_OF_LIGHT_M_S} m/s\n");

    // 2. Shadowing: transforming a value and its type cleanly
    let raw_input = "   rust   ";
    let raw_input = raw_input.trim(); // Still text (&str), whitespace removed
    let raw_input = raw_input.len(); // Now an integer (usize = 4)!
    println!("Shadowed length of trimmed text: {raw_input}\n");

    // 3. Scalar Types: Integers, Floats, Booleans, and Unicode Characters
    let population: u64 = 8_100_000_000; // Underscores make big numbers easy to read!
    let model_accuracy: f32 = 0.984; // f32 is standard in AI/ML weights
    let is_gpu_ready: bool = true;
    let crab_emoji: char = '🦀'; // Single quotes = `char` (4-byte Unicode!)

    println!("Scalar showcase:");
    println!("  Population     : {population}");
    println!("  Model Accuracy : {:.1}%", model_accuracy * 100.0);
    println!("  GPU Ready      : {is_gpu_ready}");
    println!("  Mascot Char    : {crab_emoji}\n");

    // 4. Tuples: fixed-length group of DIFFERENT types
    let ai_model: (&str, u32, f64) = ("Mini-Transformer", 12, 0.001);
    let (model_name, layers, learning_rate) = ai_model; // Destructuring!
    println!("Tuple destructured -> Model: {model_name}, Layers: {layers}, LR: {learning_rate}");
    println!("Direct tuple index -> First element is '{}'\n", ai_model.0);

    // 5. Arrays: fixed-length group of the SAME type (stored fast on the stack)
    let scores: [i32; 4] = [88, 92, 95, 100];
    let zeros = [0; 5]; // Handy shorthand: creates [0, 0, 0, 0, 0]
    println!("First score: {}, Last score: {}", scores[0], scores[3]);
    println!("Pre-filled array of zeros: {zeros:?}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn celsius_to_fahrenheit_works() {
        let c: f64 = 25.0;
        let f = c * 1.8 + 32.0;
        assert!((f - 77.0).abs() < 1e-9);
    }
}
