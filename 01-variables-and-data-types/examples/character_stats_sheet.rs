// ============================================================================
// 🛡️ Real-World Example 2: RPG Character Stats & Safe Health Sheet
// Run with: cargo run -p variables-and-data-types --example character_stats_sheet
//
// Concepts demonstrated:
//   - `u8` (0..=255) health points + `.saturating_sub()` & `.saturating_add()`
//     so HP never crashes or wraps around below 0 or above 255!
//   - 3D world coordinates stored in a Tuple `(f32, f32, f32)`
//   - Fixed-size Inventory Array `[&str; 4]` with zero-based indexing
//   - Booleans (`bool`) for status flags & Unicode `char` rank badges
// ============================================================================

const MAX_INVENTORY_SLOTS: usize = 4;

fn main() {
    let hero_name = "Lyra the Ironclad";
    let rank_badge: char = 'S';
    let class_icon: char = '🛡';
    let level: u16 = 14;
    let xp_points: u32 = 128_450;

    // `u8` uses just 1 byte (8 bits) of memory and holds numbers 0 through 255.
    // Let's make `health_hp` mutable so combat can change it!
    let mut health_hp: u8 = 95;
    let mut is_shield_raised: bool = true;

    // 3D map coordinates `(x, y, z)` stored as a Tuple of 32-bit floats (`f32`)
    let spawn_position: (f32, f32, f32) = (142.5, 18.0, -64.25);
    let (pos_x, pos_y, pos_z) = spawn_position;

    // Fixed-size array: every element MUST be `&str`, and there are ALWAYS 4 slots
    let inventory: [&str; MAX_INVENTORY_SLOTS] = [
        "1. Rusty Broadsword",
        "2. Healing Potion",
        "3. Grappling Hook",
        "4. Ancient Dungeon Key",
    ];

    println!("====================================================");
    println!("  {class_icon} HERO SHEET: {hero_name} [Rank '{rank_badge}']");
    println!("====================================================");
    println!("  Level      : {level} ({xp_points} XP)");
    println!("  Health     : {health_hp} / 255 HP");
    println!("  Shield Up? : {is_shield_raised}");
    println!("  Location   : X={pos_x}, Y={pos_y}, Z={pos_z}");
    println!("  Primary    : {} (array index 0)", inventory[0]);
    println!("  Quest Item : {} (array index 3)", inventory[3]);
    println!("----------------------------------------------------");

    // ⚔️ COMBAT SIMULATION: Why `saturating_sub` is a lifesaver!
    // Suppose a dragon breathes fire for 140 damage when Lyra only has 95 HP.
    // With normal `health_hp - 140`, an unsigned `u8` cannot go below 0:
    //   - In Debug builds, Rust panics (stops the game) to warn you.
    //   - In C (or unchecked math), 95 - 140 wraps around to 211 HP (a classic game bug!).
    // `.saturating_sub(140)` safely stops right at `0`!
    let dragon_fire_damage: u8 = 140;
    println!("🔥 Dragon attacks for {dragon_fire_damage} damage!");

    health_hp = health_hp.saturating_sub(dragon_fire_damage);
    is_shield_raised = false;
    let is_knocked_out: bool = health_hp == 0;

    println!("  -> Safe HP after attack : {health_hp} HP (clamped at 0, no wrap-around!)");
    println!("  -> Shield still raised? : {is_shield_raised}");
    println!("  -> Hero knocked out?    : {is_knocked_out}");

    // 🧪 REVIVE & OVERHEAL PROTECTION (`saturating_add`)
    // Drinking a massive elixir (+300 HP) clamps safely at `u8::MAX` (255)!
    println!("\n🧪 Teammate uses Phoenix Elixir (+250 HP + 100 Bonus Shield HP)!");
    health_hp = health_hp.saturating_add(250).saturating_add(100);
    let is_alive: bool = health_hp > 0;

    println!("  -> Restored HP (capped at u8 max 255) : {health_hp} HP");
    println!("  -> Ready for battle again?            : {is_alive}");
    println!("====================================================");
}
