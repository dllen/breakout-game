# 🎮 Breakout Game

A modern, visually stunning Breakout-style game built with the Bevy game engine in Rust. Features advanced 3D graphics, dynamic lighting, particle effects, and an engaging power-up system.

![Game Screenshot](screenshot.png)

## ✨ Features

### 🎯 Core Gameplay
- **Classic Breakout mechanics** with modern 3D graphics
- **Physics-based ball movement** with realistic collision detection
- **Dynamic paddle control** with tilt effects and visual feedback
- **Multi-level progression** with increasing difficulty
- **Life system** - 3 lives per level for strategic gameplay

### 🎨 Visual Effects
- **Ultra-bright paddle** with liquid chrome finish and dynamic glow
- **Colorful rainbow bricks** with metallic materials and animations
- **Glowing ball** with trail effects and color variations
- **3D environment** with atmospheric lighting and shadows
- **Particle effects** and smooth animations throughout

### 🎁 Power-Up System
- **Speed Boost** (Blue Diamond) - Increases ball speed by 20%
- **Extra Life** (Red Heart) - Adds an additional life
- **Random drop chance** - 15% chance when destroying bricks
- **Physics-based collection** - Power-ups fall at 15-60° angles

### 🎵 Advanced Features
- **Dynamic material animations** - Breathing effects and color shifts
- **Responsive paddle physics** - Tilts and scales based on movement
- **Smart collision system** - Sphere-AABB collision detection
- **Progressive difficulty** - Each level presents new challenges

## 🚀 Getting Started

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (latest stable version)
- [Cargo](https://doc.rust-lang.org/cargo/) (comes with Rust)

### Installation & Running

1. **Clone the repository:**
   ```bash
   git clone <repository-url>
   cd breakout-game
   ```

2. **Run the game:**
   ```bash
   cargo run
   ```

3. **For optimized performance:**
   ```bash
   cargo run --release
   ```

## 🎮 Controls

| Key | Action |
|-----|--------|
| `A` / `←` | Move paddle left |
| `D` / `→` | Move paddle right |
| `ESC` | Exit game |

## 🎯 How to Play

### Objective
Break all the colorful bricks by bouncing the ball off your paddle. Clear each level to progress to the next!

### Gameplay Mechanics

1. **Ball Physics**
   - Ball bounces realistically off walls, paddle, and bricks
   - Paddle hit position affects ball angle
   - Ball maintains consistent speed with slight variations

2. **Life System**
   - Start each level with **3 lives**
   - Lose a life when the ball falls off the bottom
   - Game over when all lives are lost (level restarts)
   - Lives reset to 3 when advancing to next level

3. **Power-Ups**
   - **Blue Diamonds** 🔷: Speed boost (70% drop rate)
   - **Red Hearts** ❤️: Extra life (30% drop rate)
   - Power-ups fall at random angles (15-60°)
   - Catch them with your paddle to activate

4. **Scoring**
   - Different colored bricks award different points
   - Score and level displayed at top of screen
   - Lives remaining shown in red

### Strategy Tips
- 💡 **Aim for corners** to create interesting ball angles
- 💡 **Prioritize red power-ups** to extend gameplay
- 💡 **Use paddle edges** for sharp angle shots
- 💡 **Position strategically** to catch falling power-ups

## 🛠️ Technical Details

### Built With
- **[Bevy Engine](https://bevyengine.org/)** - Modern Rust game engine
- **3D Graphics** - PBR materials with metallic and emissive properties
- **Physics** - Custom collision detection and response
- **Audio Ready** - Framework supports future audio integration

### Architecture
- **Entity Component System (ECS)** - Bevy's powerful architecture
- **Resource Management** - Efficient asset and state handling
- **System Scheduling** - Optimized update loops
- **Component-based Design** - Modular and extensible code

### Performance
- **Optimized Rendering** - Efficient 3D pipeline
- **Smart Updates** - Only necessary calculations per frame
- **Memory Efficient** - Rust's zero-cost abstractions
- **Cross-platform** - Runs on Windows, macOS, and Linux

## 🎨 Customization

The game is highly customizable through constants in `src/main.rs`:

```rust
// Gameplay tuning
const PADDLE_SPEED: f32 = 500.0;
const BALL_SPEED: f32 = 400.0;
const PADDLE_SIZE: Vec3 = Vec3::new(140.0, 18.0, 35.0);

// Visual effects
const BALL_SIZE: Vec3 = Vec3::new(30.0, 30.0, 30.0);
const BRICK_SIZE: Vec3 = Vec3::new(100.0, 30.0, 20.0);
```

## 🤝 Contributing

Contributions are welcome! Here are some ideas:
- 🎵 Add sound effects and music
- 🎯 Create new power-up types
- 🏆 Implement high score system
- 🎨 Add more visual effects
- 🎮 Create level editor

## 📝 License

This project is open source and available under the [MIT License](LICENSE).

## 🙏 Acknowledgments

- **Bevy Community** - For the amazing game engine
- **Rust Community** - For the powerful programming language
- **Classic Breakout** - For the timeless game concept

---

**Enjoy breaking those bricks!** 🧱💥
