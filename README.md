# Breakout Game

This is a classic Breakout-style game built with the Bevy game engine in Rust.

## How to Play

### Building and Running

To run the game, you need to have Rust and Cargo installed. You can find instructions on how to install them at [rust-lang.org](https://www.rust-lang.org/tools/install).

Once Rust is installed, you can clone this repository and run the game with the following command:

```bash
cargo run
```

### Controls

- **Move Paddle Left:** Left Arrow or 'A'
- **Move Paddle Right:** Right Arrow or 'D'
- **Exit Game:** Escape Key

### Gameplay

The objective is to break all the bricks on the screen by hitting them with the ball. 

- The angle of the ball's bounce off the paddle depends on where it strikes.
- Some bricks will drop power-ups when destroyed. Catch them with your paddle to gain an advantage!
- Clear all the bricks to advance to the next level.
