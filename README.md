# Particule

A real-time 2D particle simulation written in Rust, built as a project to learn the language.

![Latest demo: boids wrap-around](assets/demo-08-boids-wrap.gif)

## Features

- [x] Window, render loop and FPS counter
- [x] Particles with gravity and edge bounces
- [x] Particle-particle collisions (naive O(n²))
- [x] Spatial grid to speed up collisions and forces
- [x] Mouse attract / repel
- [x] Settings panel with sliders
- [x] Mode menu: Classic / Particle life / Color speed / Color life / Boids
- [x] Reset button, and new particles on each mode change
- [x] Particle count slider (100 to 20 000)
- [x] Particle life: colour types with random attraction rules
- [x] Editable rules table
- [x] Color speed: the colour shows the speed
- [x] Color life: continuous-colour particle life
- [x] Boids: flocking with separation, alignment and cohesion, on a wrap-around screen
- [x] Multithreading with rayon

## Progress

Demos recorded along the way, newest first.

### 08 · Boids wrap-around and particle count

In Boids mode the screen now wraps around: a boid leaving on one side comes back on the other, so flocks never pile up against a wall.
A new slider changes the number of particles live (100 to 20 000), and the heavy modes run on every CPU core with rayon (see [Performance](#performance)).

![Boids wrap-around](assets/demo-08-boids-wrap.gif)

### 07 · Boids

A fifth mode where the particles fly like a flock of birds. Each boid looks at its neighbours and follows three rules:
**separation** (move away from boids that are too close), **alignment** (fly in the same direction) and **cohesion** (move toward the centre of the group).
The speed stays between a minimum and a maximum, so boids never stop. Each rule has its own slider.

![Boids](assets/demo-07-boids.gif)

### 06 · Color modes

Two new modes. **Color speed** is the Classic mode with colours that show the speed, from blue (slow) to red (fast).
**Color life** is particle life without types: each particle has its own random colour, and a 3×3 table says how much red, green and blue attract or repel each other.
The rules tables can be edited live (left click: +0.1, right click: −0.1), and a Reset button creates new particles.

![Color modes](assets/demo-06-color-modes.gif)

### 05 · Particle life

A second mode, picked from the settings panel. Each particle has one of 4 colours, and a random 4×4 table says how much each colour is attracted to or repelled by each other one.
The rules are not symmetric, so cells, membranes and chasing chains appear on their own. "Randomize rules" creates a new universe; range, force and friction are live sliders.

![Particle life](assets/demo-05-particle-life.gif)

### 04 · Live settings panel

A settings window with sliders changes gravity, bounce damping, mouse radius and mouse strength while the simulation runs.
Negative gravity makes everything fall up.

![Live settings panel](assets/demo-04-settings.gif)

### 03 · Mouse attract and repel

Hold left click to pull the particles inside the ring toward the cursor, right click to push them away.
Collisions now use a spatial grid, so only nearby particles are compared.

![Mouse attract and repel](assets/demo-03-mouse.gif)

### 02 · Particle collisions

Particles bounce off each other and stack up instead of passing through (naive O(n²) check).

![Collisions](assets/demo-02-collisions.gif)

### 01 · Gravity and edge bounces

500 random particles falling with gravity, bouncing off the window edges with damping.

![Gravity and bounces](assets/demo-01-gravity.gif)

## Performance

Measured in release mode, 1280×720 window, VSync off, on an Intel Core i5-9300H (4 cores, 8 threads).
"Update" is the time the simulation takes per frame; the rest of the frame is drawing.

### Spatial grid (Classic mode, collisions)

Without the grid, every particle is compared with every other one (O(n²)). With it, only the particles in the 9 nearby cells are compared.
Measured when the grid was added, on an earlier version of the code.

| Particles | Naive O(n²) | Spatial grid |
|---:|---:|---:|
| 1 000 | 500 FPS | 850 FPS |
| 2 000 | 160 FPS | 350 FPS |
| 5 000 | 33 FPS | 130 FPS |
| 20 000 | – | 30 FPS |

### Multithreading with rayon

The forces of Particle life, Color life and Boids are computed in two passes: every thread first **reads** the particles to compute their speed changes, then each particle **applies** its own change. No two threads ever write to the same particle.
Classic collisions stay on one thread, because each collision changes two particles at once.

| Mode | Particles | Update before | Update after | FPS before | FPS after |
|---|---:|---:|---:|---:|---:|
| Particle life | 1 000 | 1.4 ms | 0.7 ms | 299 | 365 |
| Particle life | 5 000 | 23.8 ms | 6.9 ms | 35 | 78 |
| Particle life | 20 000 | 292 ms | 73 ms | 4 | 11 |
| Boids | 1 000 | 1.0 ms | 0.6 ms | 385 | 436 |
| Boids | 5 000 | 10.2 ms | 3.0 ms | 66 | 118 |
| Boids | 20 000 | 119 ms | 26 ms | 8 | 23 |
| Classic | 20 000 | 26 ms | 26 ms | 23 | 24 |

About **4× faster** for the heavy modes. With 20 000 particles, Classic is limited by drawing, not by the simulation.

## Running

Requires [Rust](https://rustup.rs/).

```bash
cargo run --release
```

### Controls

| Input | Action |
|---|---|
| Left click (hold) | Attract particles inside the ring |
| Right click (hold) | Repel particles inside the ring |
| Tab | Show / hide the settings panel |
| F11 | Toggle fullscreen |

## Built with

- [macroquad](https://github.com/not-fl3/macroquad): window, rendering, input, settings panel
- [rayon](https://github.com/rayon-rs/rayon): multithreading
