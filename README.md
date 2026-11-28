# Chaikin Curve

A small desktop app for drawing control points and watching an open curve smooth
with Chaikin's corner-cutting algorithm.

## Run

```sh
cargo run
```

Click to add points, press **Enter** with at least three points to animate seven
iterations, and press **Escape** to close the window. One point stays a point;
two points are displayed as a straight line.

## Modules

- `chaikin_algo`: pure Chaikin iteration and its unit tests.
- `geometrical_shapes`: points, lines, circles, and raster drawing.
- `display`: window creation, input, and framebuffer presentation.
- `main.rs`: connects input, rendering, and the seven-step animation.

Run the algorithm tests with `cargo test`.
