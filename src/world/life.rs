//! Particle life mode: forces between particle types.

use super::World;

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
                let dir = delta / distance; // c. unit vector a → b
                let r = distance / radius; // d. 0..1
                // e. each particle reacts with its own rule
                let kind_a = left[i].kind;
                let kind_b = right[0].kind;
                let force_a = Self::life_force(r, self.settings.life.rules[kind_a][kind_b]);
                let force_b = Self::life_force(r, self.settings.life.rules[kind_b][kind_a]);
                left[i].vel += dir * force_a * strength * dt;
                right[0].vel -= dir * force_b * strength * dt;
            }
        }
        // f. friction: the speed halves every `life_half_life` seconds, whatever the FPS.
        let friction = 0.5_f32.powf(dt / self.settings.life.half_life);
        for particle in &mut self.particles {
            particle.vel *= friction;
        }
    }
}
