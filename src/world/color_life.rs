//! Color life mode: particle life where the colour itself decides the attraction.

use super::World;
use macroquad::prelude::*;
use rayon::prelude::*;

/// Attraction of colour `a` toward colour `b`, in -1..1 (> 0 attract, < 0 repel).
fn color_attraction(a: Color, b: Color, rules: &[[f32; 3]; 3]) -> f32 {
    let a = [a.r, a.g, a.b];
    let b = [b.r, b.g, b.b];

    let mut sum = 0.0;
    for (i, row) in rules.iter().enumerate() {
        for (j, rule) in row.iter().enumerate() {
            sum += a[i] * rule * b[j];
        }
    }
    sum.clamp(-1.0, 1.0)
}

impl World {
    /// Color life mode: each pair of nearby particles attracts or repels
    /// according to their colours, plus friction.
    pub(super) fn color_life(&mut self, dt: f32) {
        let radius = self.settings.color_life.radius;
        let strength = self.settings.color_life.strength;
        let rules = &self.settings.color_life.rules;
        let particles = &self.particles;
        let grid = &self.grid;

        // 1. Read only, in parallel: the speed change of each particle `a`,
        // from all its neighbours `b`.
        let changes: Vec<Vec2> = particles
            .par_iter()
            .enumerate()
            .map(|(i, a)| {
                let mut change = Vec2::ZERO;
                for j in grid.neighbours(a.pos) {
                    if j == i {
                        continue; // not its own neighbour
                    }
                    let b = &particles[j];
                    let delta = b.pos - a.pos;
                    let distance = delta.length();
                    if distance == 0.0 || distance >= radius {
                        continue;
                    }
                    let dir = delta / distance; // unit vector a → b
                    let r = distance / radius; // 0..1
                    // `a` reacts with its own attraction toward `b`.
                    let rule = color_attraction(a.color, b.color, rules);
                    change += dir * Self::life_force(r, rule);
                }
                change * strength * dt
            })
            .collect();

        // 2. Write, in parallel: apply the changes, then the friction
        // (the speed halves every `half_life` seconds, whatever the FPS).
        let friction = 0.5_f32.powf(dt / self.settings.color_life.half_life);
        self.particles
            .par_iter_mut()
            .zip(changes)
            .for_each(|(particle, change)| {
                particle.vel = (particle.vel + change) * friction;
            });
    }
}
