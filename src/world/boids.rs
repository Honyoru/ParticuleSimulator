//! Boids mode: particles that move like a flock of birds.

use super::World;
use macroquad::prelude::*;
use rayon::prelude::*;

const MIN_SPEED_RATIO: f32 = 0.25;

impl World {
    /// Boids mode: each boid steers according to its neighbours
    /// (cohesion, alignment, separation).
    pub(super) fn boids(&mut self, dt: f32) {
        let settings = &self.settings.boids;
        let radius = settings.radius;
        let particles = &self.particles;
        let grid = &self.grid;

        // 1. Read only, in parallel: compute the speed change of each boid.
        // Each thread only reads, so they can't conflict.
        let changes: Vec<Vec2> = particles
            .par_iter()
            .enumerate()
            .map(|(i, boid)| {
                let mut count = 0;
                let mut sum_pos = Vec2::ZERO;
                let mut sum_vel = Vec2::ZERO;
                let mut push = Vec2::ZERO;
                for j in grid.neighbours(boid.pos) {
                    if j == i {
                        continue; // not its own neighbour
                    }
                    let other = &particles[j];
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
                    change += (center - boid.pos) * settings.cohesion;
                    // Alignment: match the neighbours' speed.
                    change += (avg_vel - boid.vel) * settings.alignment;
                    // Separation: move away from the neighbours that are too close.
                    change += push * settings.separation;
                }
                change * dt
            })
            .collect();

        // 2. Write, in parallel: apply all the changes, then keep the speed between min and max.
        let max_speed = self.settings.boids.max_speed;
        let min_speed = max_speed * MIN_SPEED_RATIO;
        self.particles
            .par_iter_mut()
            .zip(changes)
            .for_each(|(particle, change)| {
                particle.vel += change;
                if particle.vel != Vec2::ZERO {
                    particle.vel = particle.vel.clamp_length(min_speed, max_speed);
                }
            });
    }
}
