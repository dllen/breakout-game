# Development Guide

This guide helps developers understand and contribute to the Breakout game.

## 🏗️ Project Structure

```
breakout-game/
├── src/
│   └── main.rs          # Main game code
├── assets/              # Game assets (fonts, textures, etc.)
├── Cargo.toml          # Rust project configuration
├── README.md           # Project documentation
├── LICENSE             # MIT license
└── CHANGELOG.md        # Version history
```

## 🔧 Development Setup

1. **Install Rust:**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Clone and run:**
   ```bash
   git clone <repository-url>
   cd breakout-game
   cargo run
   ```

3. **Development mode:**
   ```bash
   cargo run    # Debug mode (faster compilation)
   cargo run --release  # Release mode (better performance)
   ```

## 🎮 Game Architecture

### Core Components
- `Ball` - Ball entity with velocity
- `Paddle` - Player-controlled paddle
- `Brick` - Destructible blocks with point values
- `PowerUpBall` - Collectible power-ups with types
- `Size` - Collision bounds for entities
- `Collider` - Marks entities for collision detection

### Key Systems
- `move_ball` - Ball physics and wall bouncing
- `move_paddle` - Player input handling
- `check_for_collisions` - Ball-brick-paddle collisions
- `collect_power_ups` - Power-up collection logic
- `handle_ball_lost` - Life management
- `animate_*` - Visual effect systems

### Resources
- `GameState` - Score, level, and lives tracking
- `Score` - Current score display
- Various Bevy resources (Time, Assets, etc.)

## 🎨 Customization Guide

### Visual Tweaks
```rust
// In main.rs, modify these constants:
const PADDLE_SIZE: Vec3 = Vec3::new(140.0, 18.0, 35.0);
const BALL_SIZE: Vec3 = Vec3::new(30.0, 30.0, 30.0);
const BRICK_SIZE: Vec3 = Vec3::new(100.0, 30.0, 20.0);
```

### Gameplay Balance
```rust
const PADDLE_SPEED: f32 = 500.0;  // Paddle movement speed
const BALL_SPEED: f32 = 400.0;    // Ball movement speed
const PADDLE_PADDING: f32 = 10.0; // Distance from screen edge
```

### Power-Up System
```rust
// In spawn_power_up_ball function:
let power_type = if rand::random::<f32>() < 0.3 {
    PowerUpType::ExtraLife  // 30% chance
} else {
    PowerUpType::SpeedBoost // 70% chance
};
```

## 🚀 Adding New Features

### New Power-Up Type
1. Add variant to `PowerUpType` enum
2. Update `spawn_power_up_ball` for visual appearance
3. Handle in `collect_power_ups` system

### New Brick Type
1. Add fields to `Brick` component
2. Update `generate_level` function
3. Modify collision handling if needed

### Visual Effects
1. Create new animation system
2. Add to main app systems
3. Use Bevy's material and transform systems

## 🐛 Debugging Tips

### Performance
```bash
cargo run --release --features bevy/trace  # Enable tracing
```

### Common Issues
- **Ball stuck**: Check collision detection logic
- **Power-ups not spawning**: Verify random chance values
- **Visual glitches**: Check material properties and lighting

### Logging
```rust
println!("Debug info: {:?}", value);  // Simple debugging
// Or use Bevy's logging system
```

## 📦 Building for Distribution

### Release Build
```bash
cargo build --release
```

### Cross-Platform
```bash
# Windows (from Linux/Mac)
cargo build --release --target x86_64-pc-windows-gnu

# macOS (from Linux/Windows) 
cargo build --release --target x86_64-apple-darwin
```

## 🤝 Contributing

1. **Fork the repository**
2. **Create feature branch**: `git checkout -b feature/amazing-feature`
3. **Commit changes**: `git commit -m 'Add amazing feature'`
4. **Push to branch**: `git push origin feature/amazing-feature`
5. **Open Pull Request**

### Code Style
- Follow Rust conventions
- Use `cargo fmt` for formatting
- Run `cargo clippy` for linting
- Add comments for complex logic

### Testing
```bash
cargo test      # Run tests
cargo check     # Quick syntax check
cargo clippy    # Linting
```

## 📚 Resources

- [Bevy Engine Documentation](https://bevyengine.org/learn/)
- [Rust Programming Language](https://doc.rust-lang.org/book/)
- [Game Development Patterns](https://gameprogrammingpatterns.com/)

Happy coding! 🎮✨