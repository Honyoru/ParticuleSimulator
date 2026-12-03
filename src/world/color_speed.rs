//! Color speed mode: Classic, with a colour that shows the speed.

use super::World;
use macroquad::prelude::*;

/// Speed (px/s) at which a particle is fully red.
const MAX_SPEED: f32 = 800.0;

impl World {
    /// Gives each particle a color that shows its speed: blue = slow, red = fast.
    pub(super) fn color_speed(&mut self) {
        for particle in &mut self.particles {
            let speed = particle.vel.length();
            let speed_ratio = (speed / MAX_SPEED).clamp(0.0, 1.0);
            particle.color = Color::new(speed_ratio, 0.2, 1.0 - speed_ratio, 1.0);
        }
    }
}
