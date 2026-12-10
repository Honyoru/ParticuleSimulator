//! Particle life mode: forces between particle types.

use super::World;
use macroquad::prelude::*;
use rayon::prelude::*;

/// Particle life: below this fraction of `life.radius`, particles always repel.
const BETA: f32 = 0.3;

impl World {
    /// Particle life force between two particles.
    /// `r` = distance / life.radius (0..1), `rule` = rules[a][b] in -1..1.
    /// Returns > 0 for attraction, < 0 for repulsion.
    pub(super) fn life_force(r: f32, rule: f32) -> f32 {
        if r < BETA {
            r / BETA - 1.0 // too close: always repel (-1 at contact, 0 at BETA)
        } else if r < 1.0 {
            rule * (1.0 - (2.0 * r - 1.0 - BETA).abs() / (1.0 - BETA)) // triangle peak
        } else {
            0.0 // too far: no effect
        }
    }

    /// Particle life mode: each pair of nearby particles attracts or repels
    /// according to `rules[a.kind][b.kind]`, plus friction.
    pub(super) fn particles_life(&mut self, dt: f32) {
        let radius = self.settings.life.radius;
        let strength = self.settings.life.strength;
        let rules = &self.settings.life.rules;
        let particles = &self.particles;
        let grid = &self.grid;

        // 1. Read only, in parallel: the speed change of each particle `a`,
        // from all its neighbours `b`. Each thread only reads, so they can't conflict.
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
                    // `a` reacts with its own rule toward `b`.
                    change += dir * Self::life_force(r, rules[a.kind][b.kind]);
                }
                change * strength * dt
            })
            .collect();

        // 2. Write, in parallel: apply the changes, then the friction
        // (the speed halves every `half_life` seconds, whatever the FPS).
        let friction = 0.5_f32.powf(dt / self.settings.life.half_life);
        self.particles
            .par_iter_mut()
            .zip(changes)
            .for_each(|(particle, change)| {
                particle.vel = (particle.vel + change) * friction;
            });
    }
}
