# Changelog

All notable changes to this Breakout game will be documented in this file.

## [1.0.0] - 2025-01-XX

### Added
- 🎮 Core breakout gameplay with 3D graphics
- 🎨 Ultra-bright paddle with liquid chrome finish
- 🌈 Colorful rainbow bricks with metallic materials
- ⚡ Glowing ball with dynamic effects
- 🎁 Power-up system with two types:
  - Blue Diamond: Speed boost (+20% ball speed)
  - Red Heart: Extra life (+1 life)
- 💖 Life system (3 lives per level)
- 📊 Score and level tracking
- 🎯 Physics-based collision detection
- ✨ Dynamic material animations and effects
- 🎮 Responsive paddle controls with tilt effects
- 🌟 3D environment with atmospheric lighting
- 📐 Angled power-up drops (15-60° from vertical)
- 🧹 Automatic cleanup of off-screen power-ups

### Technical Features
- Built with Bevy Engine in Rust
- Entity Component System (ECS) architecture
- PBR materials with metallic and emissive properties
- Sphere-AABB collision detection
- Cross-platform compatibility

### Controls
- A/← : Move paddle left
- D/→ : Move paddle right  
- ESC : Exit game

### Game Mechanics
- 15% chance for power-ups to drop when bricks are destroyed
- Power-ups fall at random angles for added challenge
- Lives reset to 3 when advancing to next level
- Game restarts current level when all lives are lost
- Progressive difficulty across levels