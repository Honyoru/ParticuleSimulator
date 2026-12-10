use crate::grid::*;
use crate::particle::*;
use crate::settings::*;
use macroquad::prelude::*;
use macroquad::ui::root_ui;
use rayon::prelude::*;

// One file per mode, in src/world/.
mod boids;
mod classic;
mod color_life;
mod color_speed;
mod life;

pub struct World {
    particles: Vec<Particle>,
    grid: Grid,
    /// Window size the grid was built for; the grid is rebuilt when it
    /// (or the cell size needed by the mode) changes.
    grid_size: Vec2,
    /// Mouse action this frame: 1.0 = attract, -1.0 = repel, 0.0 = none.
    mouse_factor: f32,
    /// True if the current click started on the UI (it then belongs to the UI until released).
    click_on_ui: bool,
    pub settings: Settings,
    /// Mode of the last frame, to notice when it changes.
    last_mode: Mode,
}

impl World {
    /// Creates a world with random particles (as many as the settings say).
    pub fn new() -> Self {
        let settings = Settings::default();
        let mut particles = Vec::new();
        let grid_size = vec2(screen_width(), screen_height());
        let grid = Grid::new(grid_size.x, grid_size.y, 2.0 * MAX_RADIUS);
        for _ in 0..settings.particle_count {
            particles.push(Self::new_particle(settings.mode));
        }
        Self {
            particles,
            grid,
            grid_size,
            mouse_factor: 0.0,
            click_on_ui: false,
            last_mode: settings.mode,
            settings,
        }
    }

    /// Creates a random particle, with the colour of `mode`.
    fn new_particle(mode: Mode) -> Particle {
        let mut particle = Particle::new();
        match mode {
            Mode::Classic => {}
            Mode::ParticuleLife => particle.color = COLORS[particle.kind],
            Mode::ColorSpeed => {}
            Mode::ColorLife => {}
            Mode::Boids => {}
        }
        particle
    }

    /// Replaces every particle with a new random one.
    fn reset(&mut self) {
        for particle in &mut self.particles {
            *particle = Self::new_particle(self.settings.mode);
        }
    }

    /// Pulls (left click) or pushes (right click) the particles inside the mouse ring.
    /// Used by every mode.
    fn mouse_force(&mut self, dt: f32, mouse: Vec2) {
        if self.mouse_factor == 0.0 {
            return; // no click: nothing to do
        }
        let radius = self.settings.mouse_radius;
        let accel = self.mouse_factor * self.settings.mouse_strength * dt;
        // In parallel: each particle only changes itself.
        self.particles.par_iter_mut().for_each(|particle| {
            if particle.pos.distance(mouse) < radius {
                let dir = (mouse - particle.pos).normalize_or_zero();
                particle.vel += dir * accel;
            }
        });
    }

    /// Advances the simulation by `dt` seconds: moves the particles, rebuilds the grid,
    /// applies the mouse force, then the current mode's interactions.
    pub fn update(&mut self, dt: f32) {
        // New particles when the mode changes or the Reset button is clicked.
        if self.settings.mode != self.last_mode || self.settings.reset {
            self.last_mode = self.settings.mode;
            self.settings.reset = false;
            self.reset();
        }

        // Add or remove particles when the slider changes.
        let count = self.settings.particle_count;
        while self.particles.len() < count {
            self.particles.push(Self::new_particle(self.settings.mode));
        }
        self.particles.truncate(count);

        // Rebuild the grid if the window size or the mode's cell size changed
        // (fullscreen, resize, mode switch, range slider). The cell must cover the interaction distance.
        let screen = vec2(screen_width(), screen_height());
        let cell_size = match self.settings.mode {
            Mode::Classic | Mode::ColorSpeed => 2.0 * MAX_RADIUS, // collisions: up to one diameter
            Mode::ParticuleLife => self.settings.life.radius,     // forces: up to the radius
            Mode::ColorLife => self.settings.color_life.radius,
            Mode::Boids => self.settings.boids.radius, // a boid sees up to the radius
        };
        if screen != self.grid_size || cell_size != self.grid.cell_size {
            self.grid = Grid::new(screen.x, screen.y, cell_size);
            self.grid_size = screen;
        }
        let mouse = Vec2::from(mouse_position());
        let left_click = is_mouse_button_down(MouseButton::Left);
        let right_click = is_mouse_button_down(MouseButton::Right);

        // A click belongs to whatever it started on: the UI or the particles.
        // Decided once, on the frame the button goes down.
        if is_mouse_button_pressed(MouseButton::Left) || is_mouse_button_pressed(MouseButton::Right)
        {
            // Over the settings panel, the "Settings" reopen button, or the rules table.
            self.click_on_ui = root_ui().is_mouse_over(mouse)
                || reopen_button_rect().contains(mouse)
                || self.settings.is_over_rules(mouse);
        }

        self.mouse_factor = if self.click_on_ui {
            0.0
        } else if left_click && !right_click {
            1.0
        } else if right_click && !left_click {
            -1.0
        } else {
            0.0
        };

        // Update the particles. Each mode decides the gravity and edge damping.
        let (gravity, damping) = match self.settings.mode {
            Mode::Classic | Mode::ColorSpeed => {
                (self.settings.classic.gravity, self.settings.classic.damping)
            }
            Mode::ParticuleLife | Mode::ColorLife | Mode::Boids => (0.0, 1.0), // no gravity, elastic edges (friction slows them)
        };
        // Boids have no borders: they leave on one side and come back on the other.
        let wrap = self.settings.mode == Mode::Boids;
        // In parallel: each particle only changes itself.
        self.particles.par_iter_mut().for_each(|particle| {
            if wrap {
                particle.update_wrap(dt, screen);
            } else {
                particle.update(dt, gravity, damping, screen);
            }
        });

        // Update the grid (one thread: every particle writes into the same grid).
        self.grid.clear();
        for (i, particle) in self.particles.iter().enumerate() {
            self.grid.insert(i, particle.pos);
        }

        // Mouse force: every mode.
        self.mouse_force(dt, mouse);

        // Mode-specific interactions.
        match self.settings.mode {
            Mode::Classic => self.classic(),
            Mode::ParticuleLife => self.particles_life(dt),
            Mode::ColorSpeed => {
                self.classic();
                self.color_speed();
            }
            Mode::ColorLife => self.color_life(dt),
            Mode::Boids => self.boids(dt),
        }
    }

    /// Draw everything.
    pub fn draw(&self) {
        // Draw particles.
        for particle in &self.particles {
            particle.draw();
        }

        // Draw the mouse circle.
        let (x, y) = mouse_position();
        let color = if self.mouse_factor > 0.0 {
            Color::new(0.2, 0.3, 1.0, 0.6) // attract: blue
        } else if self.mouse_factor < 0.0 {
            Color::new(1.0, 0.3, 0.2, 0.6) // repel: red
        } else {
            Color::new(1.0, 1.0, 1.0, 0.3) // idle: white
        };
        let thickness = if self.mouse_factor != 0.0 { 4.0 } else { 3.0 };
        draw_circle_lines(x, y, self.settings.mouse_radius, thickness, color);
    }
}
