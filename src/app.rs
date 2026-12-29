//! Menghubungkan DOM, jam, dan pertunjukan kembang api.

use crate::{fireworks::Show, time};
use js_sys::{Date, Math};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement, PointerEvent, Window};

/// Lama pesta besar setelah pergantian tahun (detik).
const FINALE_SECONDS: f64 = 3600.0;

struct App {
    window: Window,
    document: Document,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    show: Show,
    /// Selisih jam simulasi untuk mode demo (0 pada mode normal).
    offset_ms: f64,
    target_year: i32,
    last_frame: f64,
    last_second: i64,
    /// Detik terakhir yang ditampilkan (untuk memutuskan jadwal kembang api).
    second: i64,
    next_launch: f64,
    finale: f64,
    /// Faktor intensitas; lebih kecil bila pengguna memilih "reduce motion".
    calm: f64,
}

/// Tengah malam 1 Januari menurut zona waktu perangkat pengunjung.
fn new_year_ms(year: i32) -> f64 {
    Date::new_with_year_month_day(year as u32, 0, 1).get_time()
}

impl App {
    fn now(&self) -> Date {
        Date::new(&JsValue::from_f64(Date::now() + self.offset_ms))
    }

    fn set_text(&self, id: &str, text: &str) {
        if let Some(el) = self.document.get_element_by_id(id) {
            el.set_text_content(Some(text));
        }
    }

    fn resize(&mut self) {
        let w = self.window.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
        let h = self.window.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(720.0);
        let dpr = self.window.device_pixel_ratio().min(2.0);
        self.canvas.set_width((w * dpr) as u32);
        self.canvas.set_height((h * dpr) as u32);
        let _ = self.ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        self.show.w = w;
        self.show.h = h;
    }

    fn tick_clock(&mut self) {
        let now = self.now();
        let now_ms = now.get_time();

        // Sudah lewat tengah malam: pesta, lalu langsung hitung ke tahun berikutnya.
        let target_ms = new_year_ms(self.target_year);
        if now_ms >= target_ms {
            if now_ms - target_ms < 86_400_000.0 {
                self.finale = FINALE_SECONDS;
                self.next_launch = 0.0;
            }
            self.target_year = now.get_full_year() as i32 + 1;
            self.last_second = -1;
        }

        let remaining = new_year_ms(self.target_year) - now_ms;
        let second = (remaining / 1000.0).ceil() as i64;
        if second == self.last_second {
            return;
        }
        self.last_second = second;
        self.second = second;

        let (d, h, m, s) = time::split(remaining);
        self.set_text("days", &format!("{d:02}"));
        self.set_text("hours", &format!("{h:02}"));
        self.set_text("minutes", &format!("{m:02}"));
        self.set_text("seconds", &format!("{s:02}"));

        let greet = time::greeting_year(now.get_full_year() as i32, now.get_month());
        self.set_text("year", &greet.to_string());
        self.set_text("target", &format!("Menuju 1 Januari {}", self.target_year));
        self.document.set_title(&format!("Selamat Tahun Baru {greet}"));

        if let Some(body) = self.document.body() {
            let list = body.class_list();
            let _ = list.toggle_with_force("finale", self.finale > 0.0);
            let _ = list.toggle_with_force("last-ten", second <= 10);
            // Ucapan tahun baru hanya tampil sepanjang Januari.
            let _ = list.toggle_with_force("celebrate", now.get_month() == 0);
        }
    }

    fn frame(&mut self, timestamp: f64) {
        let dt = ((timestamp - self.last_frame) / 1000.0).clamp(0.0, 0.05);
        self.last_frame = timestamp;
        self.tick_clock();

        if self.finale > 0.0 {
            self.finale -= dt;
            if self.finale <= 0.0 {
                self.last_second = -1; // perbarui class "finale"
            }
        }

        // Kembang api hanya saat detik terakhir (23:59:59) dan saat pergantian tahun.
        let show_now = self.finale > 0.0 || self.second <= 1;
        if show_now {
            self.next_launch -= dt;
            if self.next_launch <= 0.0 {
                let (min, extra, wait) = if self.finale > 0.0 {
                    (3, 3.0, 0.28)
                } else {
                    (1, 2.0, 0.35)
                };
                let count = min + (Math::random() * extra) as u32;
                for _ in 0..if self.calm > 1.0 { 1 } else { count } {
                    self.show.launch_random();
                }
                self.next_launch = wait * (0.6 + Math::random()) * self.calm;
            }
        } else {
            // Siapkan timer supaya luncuran pertama langsung jalan saat momen tiba.
            self.next_launch = 0.0;
        }

        self.show.update(dt);
        self.show.draw(&self.ctx, dt);
    }
}

fn request_frame(window: &Window, f: &Closure<dyn FnMut(f64)>) {
    let _ = window.request_animation_frame(f.as_ref().unchecked_ref());
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("window tidak ada")?;
    let document = window.document().ok_or("document tidak ada")?;
    let canvas: HtmlCanvasElement = document
        .get_element_by_id("sky")
        .ok_or("canvas #sky tidak ada")?
        .dyn_into()?;
    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")?
        .ok_or("canvas 2d tidak didukung")?
        .dyn_into()?;

    // ?demo => jam disimulasikan 10 detik sebelum tahun baru berikutnya.
    let demo = window.location().search()?.contains("demo");
    let next_year = Date::new_0().get_full_year() as i32 + 1;
    let offset_ms = if demo {
        new_year_ms(next_year) - 10_000.0 - Date::now()
    } else {
        0.0
    };

    let reduced = window
        .match_media("(prefers-reduced-motion: reduce)")?
        .is_some_and(|m| m.matches());

    let mut app = App {
        window: window.clone(),
        document,
        canvas: canvas.clone(),
        ctx,
        show: Show::default(),
        offset_ms,
        target_year: next_year,
        last_frame: 0.0,
        last_second: -1,
        second: -1,
        next_launch: 0.0,
        finale: 0.0,
        calm: if reduced { 4.0 } else { 1.0 },
    };
    app.resize();
    let app = Rc::new(RefCell::new(app));

    let a = app.clone();
    let on_resize = Closure::<dyn FnMut()>::new(move || a.borrow_mut().resize());
    window.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref())?;
    on_resize.forget();

    let a = app.clone();
    let on_tap = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
        let mut app = a.borrow_mut();
        app.show.launch(e.client_x() as f64, e.client_y() as f64);
    });
    window.add_event_listener_with_callback("pointerdown", on_tap.as_ref().unchecked_ref())?;
    on_tap.forget();

    let callback: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::default();
    let again = callback.clone();
    let win = window.clone();
    *callback.borrow_mut() = Some(Closure::new(move |ts: f64| {
        app.borrow_mut().frame(ts);
        request_frame(&win, again.borrow().as_ref().expect("callback ada"));
    }));
    request_frame(&window, callback.borrow().as_ref().expect("callback ada"));
    Ok(())
}
