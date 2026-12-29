//! Mesin partikel kembang api yang digambar di canvas 2D.

use js_sys::Math;
use std::f64::consts::TAU;
use web_sys::CanvasRenderingContext2d as Ctx;

const COLORS: [&str; 6] = [
    "#ff4d5e", "#ff9f45", "#ffd56b", "#fff3d6", "#4fe08c", "#ff5f7a",
];
const GOLD: &str = "#ffc857";
const MAX_SPARKS: usize = 4_500;

fn rand(min: f64, max: f64) -> f64 {
    min + Math::random() * (max - min)
}

fn color() -> &'static str {
    COLORS[(Math::random() * COLORS.len() as f64) as usize % COLORS.len()]
}

#[derive(Clone, Copy)]
enum Kind {
    Peony,
    Ring,
    Willow,
    Crackle,
    Heart,
    Double,
}

struct Rocket {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    target_y: f64,
    color: &'static str,
    kind: Kind,
}

struct Spark {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    max_life: f64,
    gravity: f64,
    drag: f64,
    size: f64,
    color: &'static str,
    twinkle: bool,
}

struct Star {
    x: f64,
    y: f64,
    r: f64,
    phase: f64,
    speed: f64,
}

pub struct Show {
    rockets: Vec<Rocket>,
    sparks: Vec<Spark>,
    stars: Vec<Star>,
    t: f64,
    pub w: f64,
    pub h: f64,
}

impl Default for Show {
    fn default() -> Self {
        let stars = (0..90)
            .map(|_| Star {
                x: Math::random(),
                y: Math::random() * 0.72,
                r: rand(0.5, 1.5),
                phase: rand(0.0, TAU),
                speed: rand(0.4, 1.4),
            })
            .collect();
        Self { rockets: Vec::new(), sparks: Vec::new(), stars, t: 0.0, w: 0.0, h: 0.0 }
    }
}

impl Show {
    /// Skala ledakan mengikuti ukuran layar (HP vs desktop).
    fn scale(&self) -> f64 {
        (self.w.min(self.h) / 800.0).clamp(0.55, 1.5)
    }

    /// Luncurkan roket menuju titik (x, y).
    pub fn launch(&mut self, x: f64, y: f64) {
        const G: f64 = 420.0;
        let start_x = x + rand(-60.0, 60.0);
        let rise = (self.h - y).max(60.0);
        let vy = -(2.0 * G * rise).sqrt();
        let flight = -vy / G;
        let kind = match (Math::random() * 10.0) as u32 {
            0..=2 => Kind::Peony,
            3 => Kind::Ring,
            4..=5 => Kind::Willow,
            6..=7 => Kind::Crackle,
            8 => Kind::Heart,
            _ => Kind::Double,
        };
        self.rockets.push(Rocket {
            x: start_x,
            y: self.h,
            vx: (x - start_x) / flight,
            vy,
            target_y: y,
            color: color(),
            kind,
        });
    }

    pub fn launch_random(&mut self) {
        let x = rand(self.w * 0.08, self.w * 0.92);
        let y = rand(self.h * 0.08, self.h * 0.5);
        self.launch(x, y);
    }

    fn spark(&mut self, x: f64, y: f64, angle: f64, speed: f64, color: &'static str) -> &mut Spark {
        let life = rand(1.1, 1.9);
        self.sparks.push(Spark {
            x,
            y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            life,
            max_life: life,
            gravity: 110.0,
            drag: 1.6,
            size: 2.2,
            color,
            twinkle: false,
        });
        self.sparks.last_mut().expect("baru saja ditambahkan")
    }

    fn explode(&mut self, x: f64, y: f64, main: &'static str, kind: Kind) {
        if self.sparks.len() > MAX_SPARKS {
            return;
        }
        let s = self.scale();
        let second = color();
        match kind {
            Kind::Peony => {
                for _ in 0..170 {
                    let speed = Math::random().sqrt() * 420.0 * s;
                    self.spark(x, y, rand(0.0, TAU), speed, main);
                }
            }
            Kind::Ring => {
                for i in 0..90 {
                    let a = i as f64 / 90.0 * TAU;
                    self.spark(x, y, a, 380.0 * s, main);
                }
                for i in 0..45 {
                    let a = i as f64 / 45.0 * TAU;
                    self.spark(x, y, a, 190.0 * s, second);
                }
            }
            Kind::Willow => {
                for _ in 0..140 {
                    let speed = rand(60.0, 300.0) * s;
                    let p = self.spark(x, y, rand(0.0, TAU), speed, GOLD);
                    p.life = rand(2.0, 3.2);
                    p.max_life = p.life;
                    p.gravity = 90.0;
                    p.drag = 1.2;
                    p.size = 1.6;
                }
            }
            Kind::Crackle => {
                for _ in 0..150 {
                    let speed = rand(80.0, 400.0) * s;
                    let p = self.spark(x, y, rand(0.0, TAU), speed, main);
                    p.twinkle = true;
                }
            }
            Kind::Heart => {
                for i in 0..110 {
                    let t = i as f64 / 110.0 * TAU;
                    let hx = 16.0 * t.sin().powi(3);
                    let hy = -(13.0 * t.cos()
                        - 5.0 * (2.0 * t).cos()
                        - 2.0 * (3.0 * t).cos()
                        - (4.0 * t).cos());
                    let speed = hx.hypot(hy) * 22.0 * s;
                    let p = self.spark(x, y, hy.atan2(hx), speed, "#ff4f81");
                    p.gravity = 50.0;
                }
            }
            Kind::Double => {
                for _ in 0..120 {
                    let speed = rand(340.0, 440.0) * s;
                    self.spark(x, y, rand(0.0, TAU), speed, main);
                }
                for _ in 0..90 {
                    let speed = rand(60.0, 200.0) * s;
                    let p = self.spark(x, y, rand(0.0, TAU), speed, second);
                    p.twinkle = true;
                }
            }
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.t += dt;
        let mut bursts = Vec::new();
        let mut trail = Vec::new();
        self.rockets.retain_mut(|r| {
            r.x += r.vx * dt;
            r.y += r.vy * dt;
            r.vy += 420.0 * dt;
            trail.push((r.x, r.y));
            let done = r.y <= r.target_y || r.vy >= 0.0;
            if done {
                bursts.push((r.x, r.y, r.color, r.kind));
            }
            !done
        });
        for (x, y) in trail {
            let p = self.spark(x, y, rand(1.2, 1.9), rand(20.0, 70.0), GOLD);
            p.life = 0.35;
            p.max_life = 0.35;
            p.size = 1.4;
        }
        for (x, y, c, k) in bursts {
            self.explode(x, y, c, k);
        }
        self.sparks.retain_mut(|p| {
            let damp = (-p.drag * dt).exp();
            p.vx *= damp;
            p.vy = p.vy * damp + p.gravity * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.life -= dt;
            p.life > 0.0
        });
    }

    pub fn draw(&self, ctx: &Ctx, dt: f64) {
        // Pudarkan frame sebelumnya supaya terbentuk ekor cahaya,
        // tanpa menutupi latar langit di CSS.
        let _ = ctx.set_global_composite_operation("destination-out");
        ctx.set_global_alpha(1.0 - (-dt * 11.0).exp());
        ctx.set_fill_style_str("#000");
        ctx.fill_rect(0.0, 0.0, self.w, self.h);

        let _ = ctx.set_global_composite_operation("lighter");
        ctx.set_line_cap("round");

        // Bintang hangat yang berkelip pelan di belakang kembang api.
        for s in &self.stars {
            let twinkle = 0.45 + 0.35 * (self.t * s.speed + s.phase).sin();
            ctx.set_global_alpha(twinkle);
            ctx.set_fill_style_str("#ffe9c9");
            ctx.begin_path();
            let _ = ctx.arc(s.x * self.w, s.y * self.h, s.r, 0.0, TAU);
            ctx.fill();
        }

        for p in &self.sparks {
            let mut alpha = (p.life / p.max_life * 1.6).min(1.0);
            if p.twinkle && p.life < p.max_life * 0.6 && Math::random() < 0.5 {
                alpha *= 0.1;
            }
            ctx.set_global_alpha(alpha);
            ctx.set_stroke_style_str(p.color);
            ctx.set_line_width(p.size);
            ctx.begin_path();
            ctx.move_to(p.x, p.y);
            ctx.line_to(p.x - p.vx * 0.022, p.y - p.vy * 0.022);
            ctx.stroke();
        }

        ctx.set_global_alpha(1.0);
        for r in &self.rockets {
            ctx.set_fill_style_str(r.color);
            ctx.begin_path();
            let _ = ctx.arc(r.x, r.y, 2.8, 0.0, TAU);
            ctx.fill();
        }
    }
}
