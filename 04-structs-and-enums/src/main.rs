// ============================================================================
// Module 04: Structs, Enums, Option<T> & Pattern Matching
// Run this file with: cargo run -p structs-and-enums
// ============================================================================

#[derive(Debug, Clone)]
struct SensorNode {
    id: u32,
    location: String,
    battery_pct: u8,
}

impl SensorNode {
    /// Associated constructor (`SensorNode::new(...)`)
    fn new(id: u32, location: &str) -> Self {
        Self {
            id,
            location: location.to_string(),
            battery_pct: 100,
        }
    }

    /// Mutable method (`&mut self`) that drains battery safely
    fn consume_battery(&mut self, amount: u8) {
        self.battery_pct = self.battery_pct.saturating_sub(amount);
    }

    /// Immutable method (`&self`)
    fn summary(&self) -> String {
        format!(
            "Sensor #{} @ {} ({}%)",
            self.id, self.location, self.battery_pct
        )
    }
}

/// Rust enums can hold completely different data shapes inside each variant!
#[derive(Debug)]
enum TelemetryEvent {
    Heartbeat,
    TemperatureCelsius(f64),
    Alert { code: u16, message: String },
}

fn describe_event(event: &TelemetryEvent) -> String {
    // `match` is exhaustive: every variant MUST be handled!
    match event {
        TelemetryEvent::Heartbeat => "💓 System alive".to_string(),
        TelemetryEvent::TemperatureCelsius(temp) if *temp > 40.0 => {
            format!("🔥 HIGH TEMP WARNING: {temp:.1} °C")
        }
        TelemetryEvent::TemperatureCelsius(temp) => format!("🌡️ Normal temp: {temp:.1} °C"),
        TelemetryEvent::Alert { code, message } => format!("🚨 Alert [{code}]: {message}"),
    }
}

/// Demonstrates `Option<T>` instead of dangerous `null` values
fn find_user_nickname(user_id: u32) -> Option<&'static str> {
    match user_id {
        1 => Some("ferris_admin"),
        2 => Some("ai_builder"),
        _ => None, // Safely represents absence!
    }
}

fn main() {
    println!("=== 🧩 Module 04: Structs, Enums & Pattern Matching ===\n");

    // 1. Creating and using a `struct`
    let mut node = SensorNode::new(101, "Server Rack A");
    node.consume_battery(15);
    println!("Struct summary -> {}", node.summary());
    println!("Debug view     -> {node:?}\n");

    // 2. Matching rich `enum` variants
    let events = [
        TelemetryEvent::Heartbeat,
        TelemetryEvent::TemperatureCelsius(23.5),
        TelemetryEvent::TemperatureCelsius(44.8),
        TelemetryEvent::Alert {
            code: 503,
            message: String::from("Cooling fan RPM low"),
        },
    ];

    println!("Processing telemetry events:");
    for event in &events {
        println!("  {}", describe_event(event));
    }

    // 3. Handling `Option<T>` safely without `null` crashes
    println!("\nLooking up nicknames with `Option<T>`:");
    for id in [1, 99] {
        match find_user_nickname(id) {
            Some(nick) => println!("  User #{id} -> Found nickname: @{nick}"),
            None => println!("  User #{id} -> No nickname set (handled safely!)"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensor_battery_never_underflows() {
        let mut s = SensorNode::new(1, "Lab");
        s.consume_battery(250);
        assert_eq!(s.battery_pct, 0);
    }

    #[test]
    fn option_lookup_works() {
        assert_eq!(find_user_nickname(1), Some("ferris_admin"));
        assert_eq!(find_user_nickname(404), None);
    }
}
