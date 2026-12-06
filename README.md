# Chaikin Curve Subdivision (Rust + macroquad)

An interactive visualization of the **Chaikin subdivision algorithm**, built in Rust with [macroquad](https://macroquad.rs). Click to place points on the canvas to form a polyline, then press `Enter` to watch the curve smooth itself through repeated Chaikin iterations.

## Overview

![Overview of the Chaikin curve visualization](assets/overview-chaikin.png)

## Example with coordinates

![Example curve with coordinate points](assets/cordinate-example.png)

## Controls

| Key / Action | Effect |
|---|---|
| Left mouse click | Add a point to the polyline (only while not animating) |
| `Enter` | Start the animation (requires at least 3 points) |
| `Esc` | Quit the application |

## How it works

The Chaikin algorithm smooths a polyline by repeatedly replacing each segment with two new points located at the quarter and three-quarter positions along the segment:

- For a segment from `P1` to `P2`:
  - `Q = 0.75·P1 + 0.25·P2`
  - `R = 0.25·P1 + 0.75·P2`
- The original endpoints are kept, and the process repeats.

> Note: unlike the classic closed-curve Chaikin subdivision, this program keeps the **first and last points fixed**, so the curve stays open and anchored at its endpoints.

Each iteration makes the curve smoother. This program runs 7 iterations before resetting to the original polyline.

## Building and running

Requires a Rust toolchain (edition 2024).

```sh
cargo run
```

## Tests

```sh
cargo test
```

## Project structure

```
.
├── Cargo.toml
├── assets/
│   ├── overview-chaikin.png
│   └── cordinate-example.png
└── src/
    ├── main.rs        # application loop & input handling
    ├── drawing.rs     # Point type and drawing helpers
    ├── chaikin.rs     # Chaikin subdivision implementation
    └── test_units.rs  # unit tests
```
