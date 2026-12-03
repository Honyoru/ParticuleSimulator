//! Color life mode: particle life where the colour itself decides the attraction.

use super::World;
use macroquad::prelude::*;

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
        let n = self.particles.len();
        for i in 0..n {
            let neighbours = self.grid.neighbours(self.particles[i].pos);
            for j in neighbours {
                if j <= i {
                    continue;
                }
                let (left, right) = self.particles.split_at_mut(j);
                let delta = right[0].pos - left[i].pos;
                let distance = delta.length();
                if distance == 0.0 || distance >= radius {
                    continue;
                }
                let dir = delta / distance; // unit vector a → b
                let r = distance / radius; // 0..1
                // Each particle reacts with its own attraction.
                let rules = &self.settings.color_life.rules;
                let rule_a = color_attraction(left[i].color, right[0].color, rules);
                let rule_b = color_attraction(right[0].color, left[i].color, rules);
                left[i].vel += dir * Self::life_force(r, rule_a) * strength * dt;
                right[0].vel -= dir * Self::life_force(r, rule_b) * strength * dt;
            }
        }
        // Friction: the speed halves every `half_life` seconds, whatever the FPS.
        let friction = 0.5_f32.powf(dt / self.settings.color_life.half_life);
        for particle in &mut self.particles {
            particle.vel *= friction;
        }
    }
}
