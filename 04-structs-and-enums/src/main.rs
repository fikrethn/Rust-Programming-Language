// ============================================================================
// 🧩 Module 04: Structs, Enums, Option<T> & Pattern Matching
// Run this tour:  cargo run -p structs-and-enums
// Run unit tests: cargo test -p structs-and-enums --bin structs-and-enums
// ============================================================================
//
// In Rust, we model real-world data and states with TWO core building blocks:
//   1. `struct` ("AND" logic): Bundles named or positional fields together.
//   2. `enum`   ("OR"  logic): Picks ONE active variant, optionally carrying data!
// ============================================================================

// ----------------------------------------------------------------------------
// 1. TUPLE STRUCT: A lightweight named type with positional fields (`.0`, `.1`, `.2`)
// ----------------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RgbColor(u8, u8, u8);

impl RgbColor {
    /// Formats the RGB channels as a standard web hex code like `#F74C00`.
    fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.0, self.1, self.2)
    }
}

// ----------------------------------------------------------------------------
// 2. CLASSIC STRUCT + `impl` BLOCK: Separating pure data from behavior
// ----------------------------------------------------------------------------
#[derive(Debug, Clone, PartialEq, Eq)]
struct SensorNode {
    id: u32,
    location: String,
    battery_pct: u8,
    status_led: RgbColor,
    is_online: bool,
}

impl SensorNode {
    /// Associated constructor (`SensorNode::new(...)` — called with `::`, no `self`).
    fn new(id: u32, location: &str) -> Self {
        Self {
            id,
            location: String::from(location),
            battery_pct: 100,
            status_led: RgbColor(0, 220, 100), // Green LED when fresh!
            is_online: true,
        }
    }

    /// Mutable method (`&mut self`): borrows the struct mutably to edit fields in place.
    fn consume_battery(&mut self, amount: u8) {
        self.battery_pct = self.battery_pct.saturating_sub(amount);
        // Update LED color automatically based on remaining charge
        self.status_led = if self.battery_pct == 0 {
            self.is_online = false;
            RgbColor(128, 128, 128) // Gray (offline)
        } else if self.battery_pct < 25 {
            RgbColor(255, 60, 60) // Red (low battery)
        } else {
            RgbColor(0, 220, 100) // Green (healthy)
        };
    }

    /// Mutable method (`&mut self`): recharges the sensor back to 100%.
    fn recharge(&mut self) {
        self.battery_pct = 100;
        self.status_led = RgbColor(0, 220, 100);
        self.is_online = true;
    }

    /// Immutable method (`&self`): borrows read-only without moving or copying Strings.
    fn summary(&self) -> String {
        let state_label = if self.is_online { "ONLINE" } else { "OFFLINE" };
        format!(
            "Sensor #{} @ '{}' [{}] — Battery: {}%, LED: {}",
            self.id,
            self.location,
            state_label,
            self.battery_pct,
            self.status_led.to_hex()
        )
    }

    /// Consuming method (`self`): takes full ownership and retires the sensor!
    /// After calling `node.decommission()`, `node` can NEVER be used again.
    fn decommission(self) -> String {
        format!(
            "♻️ Decommissioned Sensor #{} from '{}' (final battery: {}%)",
            self.id, self.location, self.battery_pct
        )
    }
}

// ----------------------------------------------------------------------------
// 3. RICH ENUM (Algebraic Data Type): Mixing unit, tuple, and struct variants!
// ----------------------------------------------------------------------------
#[derive(Debug, Clone, PartialEq)]
enum TelemetryEvent {
    /// Unit variant: carries no extra data
    Heartbeat,
    /// Tuple variant: carries one `f64` payload
    TemperatureCelsius(f64),
    /// Struct-like variant: carries named fields right inside the variant!
    Alert { code: u16, message: String },
}

impl TelemetryEvent {
    /// Exhaustive `match` expression with **match guards** (`if *temp > ...`).
    /// Notice that `match` returns a `String` directly!
    fn describe(&self) -> String {
        match self {
            Self::Heartbeat => String::from("💓 System heartbeat OK"),
            Self::TemperatureCelsius(temp) if *temp > 40.0 => {
                format!("🔥 CRITICAL HEAT WARNING: {temp:.1} °C")
            }
            Self::TemperatureCelsius(temp) if *temp < 0.0 => {
                format!("🧊 FREEZE WARNING: {temp:.1} °C")
            }
            Self::TemperatureCelsius(temp) => {
                format!("🌡️ Normal temperature: {temp:.1} °C")
            }
            Self::Alert { code, message } => {
                format!("🚨 Alert [E{code}]: {message}")
            }
        }
    }
}

// ----------------------------------------------------------------------------
// 4. `Option<T>`: Rust's Compiler-Verified Replacement for `null`
// ----------------------------------------------------------------------------
/// Looks up a user's optional nickname. Returns `Some(...)` or `None` — never `null`!
fn find_user_nickname(user_id: u32) -> Option<&'static str> {
    match user_id {
        1 => Some("ferris_admin"),
        2 => Some("rust_explorer"),
        // `_` is the catch-all wildcard pattern covering every other `u32` number!
        _ => None,
    }
}

/// Demonstrates `let ... else` to unpack `Option<T>` cleanly or return early.
fn format_badge(user_id: u32) -> String {
    let Some(handle) = find_user_nickname(user_id) else {
        return format!("🪪 Guest Badge (User #{user_id} has no custom handle)");
    };

    // `handle` is now a plain `&str` in top-level scope — zero extra nesting!
    format!("🪪 Verified Member: @{handle} (ID #{user_id})")
}

fn main() {
    println!("==============================================================");
    println!("🧩 Module 04 Tour: Structs, Enums, Option<T> & Pattern Matching");
    println!("==============================================================\n");

    // --- PART 1: Classic Structs, Tuple Structs & Methods ---
    println!("1️⃣ Classic Structs, Tuple Structs & `impl` Methods:");
    let mut rack_sensor = SensorNode::new(101, "Server Rack A");
    println!("   Initial  -> {}", rack_sensor.summary());

    rack_sensor.consume_battery(80);
    println!("   Drained  -> {}", rack_sensor.summary());

    rack_sensor.recharge();
    println!("   Charged  -> {}", rack_sensor.summary());

    // Struct Update Syntax (`..rack_sensor`):
    // Copy `battery_pct`, `status_led`, and `is_online` (all `Copy` types) from `rack_sensor`
    // while giving `backup_sensor` its own `id` and `location`!
    let backup_sensor = SensorNode {
        id: 102,
        location: String::from("Server Rack B (Backup)"),
        ..rack_sensor
    };
    println!("   Updated  -> {}", backup_sensor.summary());
    println!("   Debug    -> {backup_sensor:?}");

    // Consuming method (`self`) takes ownership of `backup_sensor`
    println!("   Retire   -> {}\n", backup_sensor.decommission());

    // --- PART 2: Rich Enums & Exhaustive `match` with Match Guards ---
    println!("2️⃣ Rich `enum` Variants & Exhaustive `match` Guards:");
    let events = [
        TelemetryEvent::Heartbeat,
        TelemetryEvent::TemperatureCelsius(22.4),
        TelemetryEvent::TemperatureCelsius(44.8),
        TelemetryEvent::TemperatureCelsius(-5.2),
        TelemetryEvent::Alert {
            code: 503,
            message: String::from("Cooling fan #2 RPM below threshold"),
        },
    ];

    for event in &events {
        println!("   {}", event.describe());
    }

    // --- PART 3: Safe Missing-Value Handling with `Option<T>` ---
    println!(
        "\n3️⃣ Zero-Null Safety with `Option<T>` (`match`, `unwrap_or`, `if let`, `let..else`):"
    );

    for user_id in [1, 2, 99] {
        // Style A: Exhaustive `match`
        match find_user_nickname(user_id) {
            Some(nick) => println!("   [match]     User #{user_id} -> Found @{nick}"),
            None => println!("   [match]     User #{user_id} -> None (handled safely!)"),
        }

        // Style B: `.unwrap_or(...)` provides a fallback default value cleanly
        let display_name = find_user_nickname(user_id).unwrap_or("anonymous_crab");
        println!("   [unwrap_or] User #{user_id} -> Display as '{display_name}'");

        // Style C: `let ... else` inside a helper function
        println!("   [let..else] {}", format_badge(user_id));
    }

    // Style D: `if let` when you ONLY want to act if a value is `Some(...)`
    if let Some(admin_handle) = find_user_nickname(1) {
        println!("\n✨ [if let] Quick check: Primary admin is @{admin_handle}!");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_color_formats_hex_accurately() {
        let rust_orange = RgbColor(247, 76, 0);
        assert_eq!(rust_orange.to_hex(), "#F74C00");
    }

    #[test]
    fn sensor_battery_never_underflows_and_updates_status() {
        let mut sensor = SensorNode::new(7, "Cryo Lab");
        sensor.consume_battery(85);
        assert_eq!(sensor.battery_pct, 15);
        assert!(sensor.is_online);
        assert_eq!(sensor.status_led, RgbColor(255, 60, 60));

        // Drain past zero — `saturating_sub` stops cleanly at 0!
        sensor.consume_battery(200);
        assert_eq!(sensor.battery_pct, 0);
        assert!(!sensor.is_online);

        sensor.recharge();
        assert_eq!(sensor.battery_pct, 100);
        assert!(sensor.is_online);
        assert!(sensor.decommission().contains("Sensor #7"));
    }

    #[test]
    fn telemetry_match_guards_classify_temperatures() {
        assert!(TelemetryEvent::Heartbeat.describe().contains("heartbeat"));
        assert!(TelemetryEvent::TemperatureCelsius(45.0)
            .describe()
            .contains("CRITICAL HEAT"));
        assert!(TelemetryEvent::TemperatureCelsius(-2.0)
            .describe()
            .contains("FREEZE WARNING"));
        assert!(TelemetryEvent::TemperatureCelsius(21.0)
            .describe()
            .contains("Normal temperature"));
    }

    #[test]
    fn option_helpers_handle_present_and_missing_users() {
        assert_eq!(find_user_nickname(1), Some("ferris_admin"));
        assert_eq!(find_user_nickname(404), None);
        assert!(format_badge(2).contains("@rust_explorer"));
        assert!(format_badge(404).contains("Guest Badge"));
    }
}
