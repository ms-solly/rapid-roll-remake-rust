# C++ to Rust Conversion Guide

## Overview
This document explains how the C++ Rapid Roll game was converted to Rust, highlighting key differences and conversion patterns.

---

## 1. **Type System Conversion**

### C++ → Rust Type Mappings
```cpp
// C++
int x;                    → i32 x (signed 32-bit)
unsigned int y;           → u32 y (unsigned 32-bit)  
float z;                  → f32 z (32-bit float)
bool flag;                → bool flag (same)
```

**Key Difference**: Rust requires explicit type annotations in struct definitions and function signatures, but can infer types in local variables.

---

## 2. **Structs and Data Structures**

### C++ Struct:
```cpp
struct Tile {
    int x, y, width, height;
    Color color;
    bool hasLifeline;
};
```

### Rust Struct:
```rust
#[derive(Debug, Clone, Copy)]
struct Tile {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Color,
    has_life_line: bool,
}
```

**Key Changes**:
- `#[derive(...)]` attributes provide automatic implementations for common traits
- Rust uses `snake_case` for field names (convention)
- All fields need explicit types separated by colons
- Structs don't end with semicolon after closing brace

---

## 3. **Memory Management & Pointers**

### C++ Pointer Approach:
```cpp
struct Player {
    Tile* currentTile;  // Raw pointer to a tile
};

// Usage
player.currentTile = &tile;
if (player.currentTile == &tile) { ... }
```

### Rust Index-Based Approach:
```rust
struct Player {
    current_tile: Option<usize>,  // Index into Vec<Tile>
}

// Usage
player.current_tile = Some(idx);
if player.current_tile == Some(idx) { ... }
```

**Why?**: 
- Rust doesn't allow raw pointers in safe code
- Vectors can reallocate, invalidating pointers
- Using indices is safe - worst case is index out of bounds (catchable)
- `Option<usize>` represents "maybe has a tile" (None = no tile)

---

## 4. **Vectors (Dynamic Arrays)**

### C++:
```cpp
std::vector<Tile> tiles;
tiles.push_back(tile);
tiles.erase(std::remove_if(tiles.begin(), tiles.end(), 
    [](const Tile& t) { return condition; }), tiles.end());
```

### Rust:
```rust
let mut tiles: Vec<Tile> = Vec::new();
tiles.push(tile);
tiles.retain(|t| !condition);  // Much simpler!
```

**Key Differences**:
- Rust's `Vec<T>` is similar to `std::vector<T>`
- Must mark vectors as `mut` to modify them
- `retain()` is cleaner than erase-remove idiom

---

## 5. **References and Borrowing**

### C++ References:
```cpp
void UpdateTiles(std::vector<Tile>& tiles) {  // Mutable reference
    tiles[0].y -= 1;
}
```

### Rust Borrowing:
```rust
fn update_tiles(tiles: &mut Vec<Tile>) {  // Mutable borrow
    tiles[0].y -= 1;
}
```

**Rust's Borrow Rules**:
1. Either ONE mutable reference OR multiple immutable references
2. References must always be valid (no dangling pointers)
3. Compiler enforces these at compile time!

```rust
let mut tiles = vec![tile1, tile2];

// ✅ OK: Immutable borrows
let ref1 = &tiles;
let ref2 = &tiles;

// ✅ OK: One mutable borrow
let ref_mut = &mut tiles;

// ❌ ERROR: Can't have both!
let ref1 = &tiles;
let ref_mut = &mut tiles;  // Compile error!
```

---

## 6. **Function Conversions**

### Random Number Generation

**C++:**
```cpp
float PredictableRandom(unsigned int& seed) {
    seed = seed * 1664525 + 1013904223;
    return fmodf(seed / static_cast<float>(0xFFFFFFFF), 1.0f);
}
```

**Rust:**
```rust
fn predictable_random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed as f32 / u32::MAX as f32).fract()
}
```

**Key Changes**:
- `&mut u32` instead of `unsigned int&` for mutable reference
- `wrapping_mul/add` prevents overflow panic (same as C++ wraparound)
- `*seed` dereferences the mutable reference
- `.fract()` gets fractional part (cleaner than `fmodf`)
- `u32::MAX` instead of `0xFFFFFFFF`

### Collision Detection

**C++:**
```cpp
bool CheckCollisionWithTile(const Player& player, const Tile& tile) {
    return (player.x + player.radius > tile.x && ...);
}
```

**Rust:**
```rust
fn check_collision_with_tile(player: &Player, tile: &Tile) -> bool {
    player.x + player.radius > tile.x && ...
}
```

**Key Changes**:
- `snake_case` function names (Rust convention)
- No `const` keyword (Rust references are immutable by default)
- `&Player` is immutable reference, `&mut Player` would be mutable

---

## 7. **Iterating Over Collections**

### C++ Iteration:
```cpp
for (auto& tile : tiles) {
    tile.y -= TILE_SPEED;
}

for (const auto& tile : tiles) {  // Read-only
    DrawRectangle(tile.x, tile.y, ...);
}
```

### Rust Iteration:
```rust
// Mutable iteration
for tile in tiles.iter_mut() {
    tile.y -= TILE_SPEED;
}

// Immutable iteration
for tile in tiles.iter() {
    d.draw_rectangle(tile.x, tile.y, ...);
}
```

**Three ways to iterate**:
- `.iter()` - Borrows items immutably (`&T`)
- `.iter_mut()` - Borrows items mutably (`&mut T`)
- `into_iter()` - Takes ownership (consumes the collection)

---

## 8. **Filtering/Removing Elements**

### C++ Erase-Remove Idiom:
```cpp
particles.erase(
    std::remove_if(particles.begin(), particles.end(),
        [](const Particle& p) { return p.alpha <= 0.0f; }),
    particles.end()
);
```

### Rust Retain:
```rust
particles.retain(|p| p.alpha > 0.0);  // Keep if condition is true
```

Much cleaner! `retain()` keeps elements where the closure returns `true`.

---

## 9. **Option Type (Nullable Values)**

### C++ Nullable:
```cpp
Tile* currentTile = nullptr;

if (currentTile != nullptr) {
    // Use currentTile
}
```

### Rust Option:
```rust
let current_tile: Option<usize> = None;

if let Some(idx) = current_tile {
    // Use idx
}

// Or pattern matching
match current_tile {
    Some(idx) => { /* use idx */ },
    None => { /* handle no tile */ },
}
```

**Why Option?**:
- Rust has no `null` - forces you to handle "no value" case
- `Option<T>` is either `Some(value)` or `None`
- Compiler ensures you check before using!

---

## 10. **Mutability**

### C++ (Mutable by Default):
```cpp
int x = 5;
x = 10;  // ✅ OK
```

### Rust (Immutable by Default):
```rust
let x = 5;
x = 10;  // ❌ ERROR!

let mut y = 5;
y = 10;  // ✅ OK with 'mut'
```

**Philosophy**: Rust encourages immutability for safety. Must explicitly opt into mutation.

---

## 11. **Ownership and Moves**

**Big Difference from C++!**

```rust
let v1 = vec![1, 2, 3];
let v2 = v1;  // v1 is MOVED to v2
// println!("{:?}", v1);  // ❌ ERROR - v1 no longer valid!
```

**To keep using the original:**
```rust
let v1 = vec![1, 2, 3];
let v2 = v1.clone();  // Explicit copy
println!("{:?} {:?}", v1, v2);  // ✅ OK
```

**Types that are `Copy`** (cheap to copy):
- Simple types: `i32`, `f32`, `bool`, etc.
- Types marked with `#[derive(Copy, Clone)]`

---

## 12. **Match Expressions (Switch Alternative)**

### C++ Switch:
```cpp
switch (state) {
    case 0:
        doA();
        break;
    case 1:
        doB();
        break;
    default:
        doC();
}
```

### Rust Match:
```rust
match state {
    0 => do_a(),
    1 => do_b(),
    _ => do_c(),  // _ is wildcard (like default)
}
```

**Rust match is exhaustive** - must handle all cases or use `_`.

---

## 13. **Error Handling**

### C++ (Exceptions):
```cpp
Texture2D LoadTexture(const char* fileName) {
    // Throws exception on error
}
```

### Rust (Result Type):
```rust
fn load_texture(&mut self, filename: &str) -> Result<Texture2D, String> {
    // Returns Ok(texture) or Err(message)
}

// Usage:
let texture = rl.load_texture(&thread, "image.png").ok();  // Option<Texture2D>
```

**Rust doesn't use exceptions**:
- `Result<T, E>` for operations that can fail
- `Option<T>` for values that might not exist
- `.ok()` converts `Result` to `Option` (ignoring error details)

---

## 14. **Method Calls vs Functions**

### C++ (Mix of styles):
```cpp
player.isOnTile = true;  // Field access
CheckCollision(player, tile);  // Free function
```

### Rust (Consistent dot notation):
```rust
player.is_on_tile = true;  // Field access
check_collision(&player, &tile);  // Still a free function

// But can call as:
// player.check_collision(&tile);  // If defined as method
```

---

## 15. **Constants**

### C++:
```cpp
const int SCREEN_WIDTH = 720;
```

### Rust:
```rust
const SCREEN_WIDTH: i32 = 720;
```

Both are compile-time constants, but Rust requires explicit type.

---

## 16. **Texture Loading (Safe Handling)**

### C++ (Unsafe):
```cpp
Texture2D texture = LoadTexture("image.png");
// What if file doesn't exist? Crash? Invalid texture?
```

### Rust (Safe):
```rust
let texture = rl.load_texture(&thread, "image.png").ok();  // Option<Texture2D>

// Later when drawing:
if let Some(ref tex) = texture {
    d.draw_texture(tex, x, y, Color::WHITE);
} else {
    // Fallback rendering
    d.draw_circle(x, y, 10.0, Color::RED);
}
```

**Why?**: Rust forces you to handle the "file not found" case!

---

## 17. **Main Game Loop**

### C++ Pattern:
```cpp
while (!WindowShouldClose()) {
    // Update
    UpdateGame();
    
    // Draw
    BeginDrawing();
    DrawGame();
    EndDrawing();
}
```

### Rust Pattern:
```rust
while !rl.window_should_close() {
    // Update
    update_game(&mut player, &mut tiles);
    
    // Draw (RAII pattern)
    let mut d = rl.begin_drawing(&thread);
    draw_game(&mut d, &player, &tiles);
    // EndDrawing() called automatically when d goes out of scope!
}
```

**RAII (Resource Acquisition Is Initialization)**:
- `begin_drawing` returns a handle
- When handle is dropped, cleanup happens automatically
- No manual `EndDrawing()` needed!

---

## 18. **String Formatting**

### C++:
```cpp
DrawText(TextFormat("Score: %d", score), x, y, size, color);
```

### Rust:
```rust
d.draw_text(&format!("Score: {}", score), x, y, size, color);
```

- `format!` macro creates formatted strings
- `{}` is placeholder (like `%d`, `%s`, etc.)
- Type-safe: wrong types caught at compile time!

---

## Key Takeaways

### What Makes Rust Different:

1. **Ownership System**: Each value has one owner, automatic cleanup
2. **Borrowing Rules**: Prevents data races at compile time
3. **No Null**: `Option<T>` forces handling of missing values
4. **No Exceptions**: `Result<T, E>` for explicit error handling
5. **Immutable by Default**: Must use `mut` keyword
6. **Pattern Matching**: Exhaustive, compiler-checked
7. **Traits**: Similar to interfaces, but more powerful
8. **Zero-Cost Abstractions**: High-level code compiles to fast machine code

### Advantages Over C++:

- **Memory Safety**: No segfaults, no dangling pointers
- **Thread Safety**: Data races impossible (caught at compile time)
- **Modern Tools**: Cargo (build system), crates.io (packages)
- **Helpful Compiler**: Error messages guide you to solutions
- **No Undefined Behavior**: If it compiles, it's safe!

### Learning Curve:

- **First Week**: Fighting the borrow checker
- **Second Week**: Understanding ownership
- **Third Week**: "Oh, that's why it's designed this way!"
- **Month Later**: Appreciating the safety guarantees

---

## Common Gotchas When Converting

### 1. Can't modify through multiple references:
```rust
// ❌ ERROR
let player_ref = &player;
let player_mut_ref = &mut player;

// ✅ OK - One at a time
{
    let player_ref = &player;
    // Use player_ref
}
{
    let player_mut_ref = &mut player;
    // Use player_mut_ref
}
```

### 2. Vector reallocation invalidates indices:
```rust
// Be careful when removing items during iteration
for i in (0..tiles.len()).rev() {  // Iterate backwards
    if condition {
        tiles.remove(i);
    }
}

// Or use retain:
tiles.retain(|tile| !condition);
```

### 3. Must dereference mutable references:
```rust
fn increment(x: &mut i32) {
    *x += 1;  // Must use * to dereference
}
```

---

## Compilation and Running

```bash
# Build the project
cargo build

# Build optimized (release mode)
cargo build --release

# Run the game
cargo run

# Run optimized version
cargo run --release
```

---

## Further Learning

- **The Rust Book**: https://doc.rust-lang.org/book/
- **Rust by Example**: https://doc.rust-lang.org/rust-by-example/
- **Rustlings**: Small exercises to learn Rust

Happy coding! 🦀
