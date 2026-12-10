use macroquad::prelude::*;

pub const MAX_RADIUS: f32 = 4.0;
pub const MIN_RADIUS: f32 = 2.0;
/// One colour per particle type (particle life).
pub const COLORS: [Color; 4] = [RED, GREEN, BLUE, YELLOW];

/// A single particle: a disc that moves and bounces off the window edges.
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub color: Color,
    /// Type of the particle: index into `COLORS` and the rules table.
    pub kind: usize,
}

impl Particle {
    /// Creates a particle with a random position, velocity, radius, color and type
    pub fn new() -> Self {
        let kind = rand::gen_range(0, COLORS.len());
        let radius = rand::gen_range(MIN_RADIUS, MAX_RADIUS);
        let x = rand::gen_range(radius, screen_width() - radius);
        let y = rand::gen_range(radius, screen_height() - radius);
        let color = Color::new(
            rand::gen_range(0.0, 1.0),
            rand::gen_range(0.0, 1.0),
            rand::gen_range(0.0, 1.0),
            1.0,
        );
        Self {
            pos: Vec2::new(x, y),
            vel: Vec2::new(
                rand::gen_range(-200.0, 200.0),
                rand::gen_range(-200.0, 200.0),
            ),
            radius,
            color,
            kind,
        }
    }

    /// Moves the particle with no borders: leaving on one side brings it back
    /// on the opposite side (used by Boids).
    pub fn update_wrap(&mut self, dt: f32, screen: Vec2) {
        self.pos += self.vel * dt;
        // rem_euclid: the remainder, always between 0 and the screen size (even for -5 px).
        self.pos.x = self.pos.x.rem_euclid(screen.x);
        self.pos.y = self.pos.y.rem_euclid(screen.y);
    }

    /// Moves the particle: `gravity` (px/s²), movement, bouncing off the edges
    /// (keeping `damping` of the speed, 0..1). `screen` is the window size: it is passed in
    /// because macroquad functions like `screen_width()` only work on the main thread.
    pub fn update(&mut self, dt: f32, gravity: f32, damping: f32, screen: Vec2) {
        self.vel.y += gravity * dt;
        self.pos += self.vel * dt;
        if self.pos.x + self.radius > screen.x {
            self.pos.x = screen.x - self.radius;
            self.vel.x = -self.vel.x.abs() * damping;
        } else if self.pos.x - self.radius < 0.0 {
            self.pos.x = self.radius;
            self.vel.x = self.vel.x.abs() * damping;
        }
        if self.pos.y + self.radius > screen.y {
            self.pos.y = screen.y - self.radius;
            self.vel.y = -self.vel.y.abs() * damping;
        } else if self.pos.y - self.radius < 0.0 {
            self.pos.y = self.radius;
            self.vel.y = self.vel.y.abs() * damping;
        }
    }

    /// Draws the particle as a circle.
    pub fn draw(&self) {
        draw_circle(self.pos.x, self.pos.y, self.radius, self.color);
    }
}
