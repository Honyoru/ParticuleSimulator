use macroquad::prelude::*;
use macroquad::ui::{Ui, hash, root_ui, widgets};

use crate::particle::COLORS;

/// Size of one cell of the rules table, in pixels.
const RULE_CELL: f32 = 32.0;

/// Tuning values of the simulation, editable live from the settings panel.
/// Common values live here; each mode has its own sub-struct.
pub struct Settings {
    pub mode: Mode,
    /// Radius (px) of the mouse ring.
    pub mouse_radius: f32,
    /// Acceleration (px/s²) applied by the mouse.
    pub mouse_strength: f32,
    /// Number of particles.
    pub particle_count: usize,
    pub classic: ClassicSettings,
    /// Particle life: one rule per pair of types.
    pub life: LifeSettings<{ COLORS.len() }>,
    /// Color life: one rule per pair of channels (red, green, blue).
    pub color_life: LifeSettings<3>,
    pub boids: BoidsSettings,
    /// True when the Reset button was clicked; `World` sets it back to false.
    pub reset: bool,
}

/// Which simulation runs.
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Classic,
    ParticuleLife,
    ColorSpeed,
    ColorLife,
    Boids,
}

/// Settings of the classic mode.
pub struct ClassicSettings {
    /// Downward acceleration (px/s²).
    pub gravity: f32,
    /// Speed kept after bouncing off an edge (0..1).
    pub damping: f32,
}

/// Settings of a life mode, with an `N` x `N` rules table.
pub struct LifeSettings<const N: usize> {
    /// Distance (px) beyond which particles ignore each other.
    pub radius: f32,
    /// Strength of the forces (px/s²).
    pub strength: f32,
    /// Friction: time (s) for the speed to halve.
    pub half_life: f32,
    /// Attraction of type `a` toward type `b`: `rules[a][b]` in -1..1 (> 0 attract, < 0 repel).
    pub rules: [[f32; N]; N],
}

/// Settings of the boids mode.
pub struct BoidsSettings {
    /// Distance (px) at which a boid sees its neighbours.
    pub radius: f32,
    /// Strength of the rule "move away from neighbours that are too close".
    pub separation: f32,
    /// Strength of the rule "go in the same direction as the neighbours".
    pub alignment: f32,
    /// Strength of the rule "move toward the centre of the neighbours".
    pub cohesion: f32,
    /// Maximum speed (px/s).
    pub max_speed: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Classic,
            mouse_radius: 100.0,
            mouse_strength: 3500.0,
            particle_count: 1500,
            classic: ClassicSettings::default(),
            life: LifeSettings::default(),
            color_life: LifeSettings::default(),
            boids: BoidsSettings::default(),
            reset: false,
        }
    }
}

impl Default for ClassicSettings {
    fn default() -> Self {
        Self {
            gravity: 500.0,
            damping: 0.7,
        }
    }
}

impl<const N: usize> Default for LifeSettings<N> {
    fn default() -> Self {
        Self {
            radius: 80.0,
            strength: 800.0,
            half_life: 0.04,
            rules: random_rules(),
        }
    }
}

impl Default for BoidsSettings {
    fn default() -> Self {
        Self {
            radius: 50.0,
            separation: 1.5,
            alignment: 1.0,
            cohesion: 1.0,
            max_speed: 300.0,
        }
    }
}

/// Fills a rules table with random values in -1..1, rounded to one decimal
/// (`+ 0.0` turns -0.0 into 0.0).
pub fn random_rules<const N: usize>() -> [[f32; N]; N] {
    let mut rules = [[0.0; N]; N];
    for row in &mut rules {
        for rule in row {
            *rule = rand::gen_range(-10.0_f32, 10.0).round() / 10.0 + 0.0;
        }
    }
    rules
}

/// Where the "Settings" reopen button is drawn when the panel is closed.
/// `World` also uses it to ignore clicks on the button.
pub fn reopen_button_rect() -> Rect {
    Rect::new(10.0, 40.0, 90.0, 26.0)
}

/// Where the rules table is drawn: top-right corner, one header row/column
/// plus `n` x `n` cells.
fn rules_rect(n: usize) -> Rect {
    let size = RULE_CELL * (n + 1) as f32;
    Rect::new(screen_width() - size - 10.0, 10.0, size, size)
}

/// Draws the "Settings" button shown while the panel is closed.
/// Returns `true` on the frame it is clicked.
pub fn draw_reopen_button() -> bool {
    let r = reopen_button_rect();
    widgets::Button::new("Settings")
        .position(vec2(r.x, r.y))
        .size(vec2(r.w, r.h))
        .ui(&mut root_ui())
}

impl Settings {
    /// Draws the settings panel and lets the user edit the values.
    /// Call it after drawing the world, so the panel is on top.
    /// Returns `false` if the user clicked the close button (×).
    pub fn draw_ui(&mut self) -> bool {
        widgets::Window::new(hash!(), vec2(10.0, 40.0), vec2(320.0, 250.0))
            .label("Settings")
            .close_button(true)
            .ui(&mut root_ui(), |ui| {
                // Mode selector.
                let mut index = match self.mode {
                    Mode::Classic => 0,
                    Mode::ParticuleLife => 1,
                    Mode::ColorSpeed => 2,
                    Mode::ColorLife => 3,
                    Mode::Boids => 4,
                };
                ui.combo_box(
                    hash!(),
                    "mode",
                    &[
                        "Classic",
                        "Particle life",
                        "Color speed",
                        "Color life",
                        "Boids",
                    ],
                    &mut index,
                );
                self.mode = match index {
                    0 => Mode::Classic,
                    1 => Mode::ParticuleLife,
                    2 => Mode::ColorSpeed,
                    3 => Mode::ColorLife,
                    _ => Mode::Boids,
                };

                // Reset button, to the right of the mode menu.
                if ui.button(vec2(230.0, 2.0), "Reset") {
                    self.reset = true;
                }

                // Settings of the current mode only.
                match self.mode {
                    Mode::Classic => self.classic.draw_ui(ui),
                    Mode::ParticuleLife => self.life.draw_ui(ui),
                    Mode::ColorSpeed => self.classic.draw_ui(ui),
                    Mode::ColorLife => self.color_life.draw_ui(ui),
                    Mode::Boids => self.boids.draw_ui(ui),
                }

                // Mouse: every mode.
                ui.slider(hash!(), "mouse radius", 1.0..500.0, &mut self.mouse_radius);
                ui.slider(
                    hash!(),
                    "mouse force",
                    1.0..10000.0,
                    &mut self.mouse_strength,
                );

                // Number of particles: every mode. The slider works with f32.
                let mut count = self.particle_count as f32;
                ui.slider(hash!(), "particles", 100.0..20000.0, &mut count);
                self.particle_count = count as usize;
            })
    }
}

impl Settings {
    /// Draws the rules table of the current mode, if it has one.
    pub fn draw_rules(&mut self) {
        match self.mode {
            Mode::Classic | Mode::ColorSpeed | Mode::Boids => {}
            Mode::ParticuleLife => self.life.draw_rules(),
            Mode::ColorLife => self.color_life.draw_rules(),
        }
    }

    /// True if `mouse` is over the rules table of the current mode.
    /// `World` uses it to ignore clicks on the table.
    pub fn is_over_rules(&self, mouse: Vec2) -> bool {
        match self.mode {
            Mode::Classic | Mode::ColorSpeed | Mode::Boids => false,
            Mode::ParticuleLife => rules_rect(self.life.rules.len()).contains(mouse),
            Mode::ColorLife => rules_rect(self.color_life.rules.len()).contains(mouse),
        }
    }
}

impl ClassicSettings {
    /// Draws the classic mode sliders.
    pub fn draw_ui(&mut self, ui: &mut Ui) {
        ui.slider(hash!(), "gravity", -1000.0..1000.0, &mut self.gravity);
        ui.slider(hash!(), "damping", 0.0..1.0, &mut self.damping);
    }
}

impl<const N: usize> LifeSettings<N> {
    /// Draws the life sliders and the "Randomize rules" button.
    pub fn draw_ui(&mut self, ui: &mut Ui) {
        ui.slider(hash!(), "range", 20.0..200.0, &mut self.radius);
        ui.slider(hash!(), "force", 100.0..3000.0, &mut self.strength);
        ui.slider(hash!(), "friction", 0.005..0.5, &mut self.half_life);
        if ui.button(None, "Randomize rules") {
            self.rules = random_rules();
        }
    }

    /// Draws the rules table and edits it with the mouse:
    /// left click on a cell = +0.1, right click = -0.1.
    /// Row `a` = the colour that reacts, column `b` = the colour it reacts to.
    pub fn draw_rules(&mut self) {
        let r = rules_rect(N);
        let mouse = Vec2::from(mouse_position());

        // Headers: a dot of each colour above its column and left of its row.
        for (k, color) in COLORS.iter().take(N).enumerate() {
            let offset = (k + 1) as f32 * RULE_CELL + RULE_CELL / 2.0; // centre of cell k
            draw_circle(r.x + offset, r.y + RULE_CELL / 2.0, 8.0, *color); // column header
            draw_circle(r.x + RULE_CELL / 2.0, r.y + offset, 8.0, *color); // row header
        }

        // Cells.
        for (a, row) in self.rules.iter_mut().enumerate() {
            for (b, rule) in row.iter_mut().enumerate() {
                // Top-left corner of the cell (+1 to skip the header row/column).
                let x = r.x + (b + 1) as f32 * RULE_CELL;
                let y = r.y + (a + 1) as f32 * RULE_CELL;
                let v = *rule;

                // Colour: green = attraction, red = repulsion, brighter when |v| is big.
                let color = if v >= 0.0 {
                    Color::new(0.0, v * 0.7, 0.0, 1.0)
                } else {
                    Color::new(-v * 0.7, 0.0, 0.0, 1.0)
                };
                // Cell, with a 2 px gap between cells.
                draw_rectangle(x, y, RULE_CELL - 2.0, RULE_CELL - 2.0, color);

                draw_text(format!("{:.1}", v), x + 2.0, y + 20.0, 16.0, WHITE);

                // Change rule with click
                if Rect::new(x, y, RULE_CELL, RULE_CELL).contains(mouse) {
                    if is_mouse_button_pressed(MouseButton::Left) {
                        *rule += 0.1;
                    }
                    if is_mouse_button_pressed(MouseButton::Right) {
                        *rule -= 0.1;
                    }
                }
                // Keep one decimal; + 0.0 turns -0.0 into 0.0.
                *rule = (rule.clamp(-1.0, 1.0) * 10.0).round() / 10.0 + 0.0;
            }
        }
    }
}

impl BoidsSettings {
    /// Draws the boids sliders.
    pub fn draw_ui(&mut self, ui: &mut Ui) {
        ui.slider(hash!(), "range", 20.0..200.0, &mut self.radius);
        ui.slider(hash!(), "separation", 0.0..10.0, &mut self.separation);
        ui.slider(hash!(), "alignment", 0.0..10.0, &mut self.alignment);
        ui.slider(hash!(), "cohesion", 0.0..10.0, &mut self.cohesion);
        ui.slider(hash!(), "max speed", 50.0..800.0, &mut self.max_speed);
    }
}
