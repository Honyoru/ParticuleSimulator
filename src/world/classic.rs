//! Classic mode: collisions.

use super::World;

impl World {
    /// Classic mode: overlapping particles are pushed apart and swap velocities.
    /// Runs on one thread: each collision changes two particles at once, so two threads
    /// could change the same particle at the same time.
    pub(super) fn classic(&mut self) {
        let n = self.particles.len();
        for i in 0..n {
            let neighbours = self.grid.neighbours(self.particles[i].pos);
            for j in neighbours {
                if j <= i {
                    continue;
                }
                let (left, right) = self.particles.split_at_mut(j);
                let pos_a = left[i].pos;
                let pos_b = right[0].pos;
                let r_a = left[i].radius;
                let r_b = right[0].radius;
                let distance = pos_a.distance(pos_b);
                if distance < r_a + r_b {
                    let overlap = (r_a + r_b) - distance;
                    let dir = (pos_b - pos_a).normalize_or_zero();

                    left[i].pos -= dir * (overlap / 2.0);
                    right[0].pos += dir * (overlap / 2.0);
                    std::mem::swap(&mut left[i].vel, &mut right[0].vel)
                }
            }
        }
    }
}
