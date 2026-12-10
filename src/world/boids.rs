//! Boids mode: particles that move like a flock of birds.

use super::World;
use macroquad::prelude::*;

const MIN_SPEED_RATIO: f32 = 0.25;

impl World {
    /// Boids mode: each boid steers according to its neighbours
    /// (cohesion, alignment, separation).
    pub(super) fn boids(&mut self, dt: f32) {
        let radius = self.settings.boids.radius;
        let mut changes = Vec::with_capacity(self.particles.len());

        // 1. Read only: compute the speed change of each boid.
        for (i, boid) in self.particles.iter().enumerate() {
            let mut count = 0;
            let mut sum_pos = Vec2::ZERO;
            let mut sum_vel = Vec2::ZERO;
            let mut push = Vec2::ZERO;
            for j in self.grid.neighbours(boid.pos) {
                if j == i {
                    continue; // not its own neighbour
                }
                let other = &self.particles[j];
                let distance = boid.pos.distance(other.pos);
                if distance == 0.0 || distance >= radius {
                    continue; // same place (no direction) or too far
                }
                count += 1;
                sum_pos += other.pos;
                sum_vel += other.vel;
                push += (boid.pos - other.pos) * (radius / distance - 1.0);
            }

            let mut change = Vec2::ZERO;
            if count > 0 {
                let center = sum_pos / count as f32;
                let avg_vel = sum_vel / count as f32;
                // Cohesion: turn toward the centre.
                change += (center - boid.pos) * self.settings.boids.cohesion;
                // Alignment: match the neighbours' speed.
                change += (avg_vel - boid.vel) * self.settings.boids.alignment;
                // Separation: move away from the neighbours that are too close.
                change += push * self.settings.boids.separation;
            }
            changes.push(change * dt);
        }

        // 2. Write: apply all the changes.
        let max_speed = self.settings.boids.max_speed;
        let min_speed = max_speed * MIN_SPEED_RATIO;
        for (particle, change) in self.particles.iter_mut().zip(changes) {
            particle.vel += change;
            if particle.vel != Vec2::ZERO {
                particle.vel = particle.vel.clamp_length(min_speed, max_speed);
            }
        }
    }
}
