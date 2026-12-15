// THE ROOOOOOOOK
//
// Click the rook. Number goes up. Don't click too fast, or Dehydrated Levy
// will slowly shuffle toward the rook. If he reaches it, he takes the rook,
// the game closes itself, and a pop-up says "Rook". That's the whole game.
//
// Audio: a looping sound that gets louder the closer Levy gets, and a one-shot
// sound when the rook is stolen (the game waits for it to finish before closing).

// No console window on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

const WIN_W: i32 = 800;
const WIN_H: i32 = 640;

const ROOK_PNG: &[u8] = include_bytes!("../assets/rook.png");
const LEVY_PNG: &[u8] = include_bytes!("../assets/levy.png");
const FONT_TTF: &[u8] = include_bytes!("../assets/font.ttf");
const APPROACH_OGG: &[u8] = include_bytes!("../assets/approach.ogg");
const ROOK_OGG: &[u8] = include_bytes!("../assets/therook.ogg");

/// How long Levy takes to walk off with the rook (seconds).
const STOLEN_WALK_SECS: f32 = 3.3;
/// When the game closes after the theft. The steal sound is ~3.55 s long, so wait for it.
const STOLEN_TOTAL_SECS: f32 = 3.8;
const ICON_16: &[u8] = include_bytes!("../assets/icon_16.rgba");
const ICON_32: &[u8] = include_bytes!("../assets/icon_32.rgba");
const ICON_64: &[u8] = include_bytes!("../assets/icon_64.rgba");

/// Everything that decides how angry Levy is. No graphics in here, so it can be unit-tested.
mod logic {
    use std::collections::VecDeque;

    /// Clicks inside the last second at which Levy starts to notice you.
    pub const CPS_LIMIT: usize = 7;
    /// How far back (seconds) we look when counting clicks.
    pub const WINDOW_SECS: f64 = 1.0;
    /// How fast Levy walks at exactly the limit (fraction of the trip per second).
    pub const BASE_APPROACH: f32 = 0.06;
    /// Extra walking speed for every click per second above the limit.
    pub const EXTRA_APPROACH: f32 = 0.03;
    /// How fast Levy gives up and wanders off when you behave.
    pub const RETREAT: f32 = 0.05;

    /// Volume (0..1) of the "Levy is coming" sound: barely there when he first
    /// appears, full blast when he's about to grab the rook.
    pub fn approach_volume(progress: f32) -> f32 {
        (0.04 + 0.96 * progress.clamp(0.0, 1.0).powf(0.8)).clamp(0.0, 1.0)
    }

    #[derive(Default)]
    pub struct Danger {
        clicks: VecDeque<f64>,
        /// 0.0 = Levy is far away, 1.0 = Levy has the rook.
        pub progress: f32,
    }

    impl Danger {
        pub fn click(&mut self, now: f64) {
            self.clicks.push_back(now);
        }

        pub fn clicks_per_sec(&mut self, now: f64) -> usize {
            while let Some(&first) = self.clicks.front() {
                if now - first > WINDOW_SECS {
                    self.clicks.pop_front();
                } else {
                    break;
                }
            }
            self.clicks.len()
        }

        /// Advance Levy. Returns true once he has reached the rook.
        pub fn tick(&mut self, now: f64, dt: f32) -> bool {
            let cps = self.clicks_per_sec(now);
            if cps >= CPS_LIMIT {
                let speed = BASE_APPROACH + EXTRA_APPROACH * (cps - CPS_LIMIT) as f32;
                self.progress += speed * dt;
            } else {
                self.progress -= RETREAT * dt;
            }
            self.progress = self.progress.clamp(0.0, 1.0);
            self.progress >= 1.0
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn calm_clicking_never_summons_levy() {
            let mut d = Danger::default();
            let mut now = 0.0;
            for _ in 0..600 {
                // 3 clicks per second for 200 seconds
                d.click(now);
                for _ in 0..20 {
                    now += 1.0 / 60.0;
                    assert!(!d.tick(now, 1.0 / 60.0));
                }
            }
            assert_eq!(d.progress, 0.0);
        }

        #[test]
        fn button_mashing_eventually_loses_the_rook() {
            let mut d = Danger::default();
            let mut now = 0.0;
            let mut stolen = false;
            // 10 clicks per second
            for frame in 0..(60 * 60) {
                now += 1.0 / 60.0;
                if frame % 6 == 0 {
                    d.click(now);
                }
                if d.tick(now, 1.0 / 60.0) {
                    stolen = true;
                    break;
                }
            }
            assert!(stolen, "Levy should have stolen the rook");
            // ...but it should take a while ("slowly approach"): at least 4 seconds.
            assert!(now > 4.0, "Levy was too fast: {now}");
        }

        #[test]
        fn approach_sound_gets_louder_as_levy_gets_closer() {
            let mut last = 0.0;
            for i in 0..=100 {
                let v = approach_volume(i as f32 / 100.0);
                assert!(v >= last, "volume went down at step {i}");
                assert!((0.0..=1.0).contains(&v));
                last = v;
            }
            assert!(approach_volume(0.01) < 0.2, "should start quiet");
            assert!(approach_volume(1.0) > 0.99, "should end LOUD");
        }

        #[test]
        fn levy_gives_up_when_you_calm_down() {
            let mut d = Danger::default();
            d.progress = 0.5;
            let mut now = 10.0;
            for _ in 0..(60 * 30) {
                now += 1.0 / 60.0;
                d.tick(now, 1.0 / 60.0);
            }
            assert_eq!(d.progress, 0.0);
        }
    }
}

use logic::Danger;

#[derive(PartialEq)]
enum Phase {
    Playing,
    /// Levy is walking off with the rook. Counts seconds.
    Stolen(f32),
}

/// Where Levy comes from and where he stops (right next to the rook).
struct Path {
    start: Vec2,
    end: Vec2,
}

fn make_path(center: Vec2, angle: f32) -> Path {
    let dir = vec2(angle.cos(), angle.sin());
    // Distance from the rook to the window edge in that direction, plus a bit so he starts off-screen.
    let tx = if dir.x > 0.0 {
        (WIN_W as f32 - center.x) / dir.x
    } else if dir.x < 0.0 {
        (0.0 - center.x) / dir.x
    } else {
        f32::INFINITY
    };
    let ty = if dir.y > 0.0 {
        (WIN_H as f32 - center.y) / dir.y
    } else if dir.y < 0.0 {
        (0.0 - center.y) / dir.y
    } else {
        f32::INFINITY
    };
    let reach = tx.min(ty) + 150.0;
    Path {
        start: center + dir * reach,
        end: center + dir * 165.0,
    }
}

fn window_conf() -> Conf {
    let icon = (|| {
        Some(macroquad::miniquad::conf::Icon {
            small: ICON_16.try_into().ok()?,
            medium: ICON_32.try_into().ok()?,
            big: ICON_64.try_into().ok()?,
        })
    })();
    Conf {
        window_title: "THE ROOOOOOOOK".to_owned(),
        window_width: WIN_W,
        window_height: WIN_H,
        window_resizable: false,
        icon,
        ..Default::default()
    }
}

#[cfg(windows)]
fn show_rook_popup() {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let text = wide("Rook");
    let title = wide("Rook");
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONINFORMATION | MB_TOPMOST | MB_SETFOREGROUND,
        );
    }
}

#[cfg(not(windows))]
fn show_rook_popup() {
    // Only here so the project builds on Linux/macOS for testing.
    println!("Rook");
}

/// The game window quits by exiting the process, so the pop-up is shown by a
/// second copy of the game that does nothing except say "Rook".
fn game_over_rook() -> ! {
    let spawned = std::env::current_exe()
        .ok()
        .and_then(|exe| std::process::Command::new(exe).arg("--rook").spawn().ok());
    if spawned.is_none() {
        show_rook_popup();
    }
    std::process::exit(0);
}

fn main() {
    if std::env::args().any(|a| a == "--rook") {
        show_rook_popup();
        return;
    }
    macroquad::Window::from_config(window_conf(), game());
}

fn draw_centered_text(text: &str, font: &Font, center_x: f32, baseline_y: f32, size: u16, color: Color) {
    let dims = measure_text(text, Some(font), size, 1.0);
    draw_text_ex(
        text,
        center_x - dims.width / 2.0,
        baseline_y,
        TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        },
    );
}

async fn game() {
    rand::srand((macroquad::miniquad::date::now() * 1000.0) as u64);

    let rook_tex = Texture2D::from_file_with_format(ROOK_PNG, Some(ImageFormat::Png));
    let levy_tex = Texture2D::from_file_with_format(LEVY_PNG, Some(ImageFormat::Png));
    rook_tex.set_filter(FilterMode::Linear);
    levy_tex.set_filter(FilterMode::Linear);
    let font = load_ttf_font_from_bytes(FONT_TTF).expect("font");

    // Audio is optional: if a sound can't load for some reason, the game simply runs silently.
    let approach_snd: Option<Sound> = load_sound_from_bytes(APPROACH_OGG).await.ok();
    let rook_snd: Option<Sound> = load_sound_from_bytes(ROOK_OGG).await.ok();
    let mut approach_playing = false;

    let center = vec2(WIN_W as f32 / 2.0, 365.0);
    let rook_size = vec2(rook_tex.width() * 1.15, rook_tex.height() * 1.15);
    let levy_size = vec2(210.0, 210.0);

    let mut count: u64 = 0;
    let mut danger = Danger::default();
    let mut phase = Phase::Playing;
    let mut path = make_path(center, 0.0);
    let mut was_hidden = true;
    let mut squish = 0.0_f32; // 1.0 right after a click, decays to 0
    let mut hint_alpha = 1.0_f32;

    loop {
        let dt = get_frame_time().min(0.1);
        let now = get_time();

        clear_background(BLACK);

        match phase {
            Phase::Playing => {
                // --- input ---
                if is_mouse_button_pressed(MouseButton::Left) {
                    let (mx, my) = mouse_position();
                    let hit = Rect::new(
                        center.x - rook_size.x / 2.0,
                        center.y - rook_size.y / 2.0,
                        rook_size.x,
                        rook_size.y,
                    )
                    .contains(vec2(mx, my));
                    if hit {
                        count += 1;
                        squish = 1.0;
                        danger.click(now);
                    }
                }

                // --- Levy ---
                let stolen = danger.tick(now, dt);
                let hidden = danger.progress <= 0.0;
                if was_hidden && !hidden {
                    // He's about to appear: pick a random side to come from.
                    path = make_path(center, rand::gen_range(0.0, std::f32::consts::TAU));
                }
                was_hidden = hidden;

                // --- the closer he gets, the louder it gets ---
                if let Some(snd) = &approach_snd {
                    if !stolen && !hidden {
                        let v = logic::approach_volume(danger.progress);
                        if approach_playing {
                            set_sound_volume(snd, v);
                        } else {
                            play_sound(snd, PlaySoundParams { looped: true, volume: v });
                            approach_playing = true;
                        }
                    } else if approach_playing {
                        stop_sound(snd);
                        approach_playing = false;
                    }
                }

                if stolen {
                    if let Some(snd) = &rook_snd {
                        play_sound(snd, PlaySoundParams { looped: false, volume: 1.0 });
                    }
                    phase = Phase::Stolen(0.0);
                }
            }
            Phase::Stolen(t) => {
                let t = t + dt;
                phase = Phase::Stolen(t);
                if t > STOLEN_TOTAL_SECS {
                    game_over_rook();
                }
            }
        }

        squish = (squish - dt * 9.0).max(0.0);
        if count > 0 {
            hint_alpha = (hint_alpha - dt * 0.8).max(0.0);
        }

        let p = danger.progress;
        let sway = (now as f32 * 2.6).sin();

        // --- rook + Levy positions ---
        let levy_pos;
        let rook_pos;
        let rook_rot;
        match phase {
            Phase::Playing => {
                // The rook trembles as Levy gets close.
                let tremble = p * p * 5.0;
                let jx = (now as f32 * 63.0).sin() * tremble;
                let jy = (now as f32 * 71.0).cos() * tremble;
                rook_pos = center + vec2(jx, jy);
                rook_rot = 0.0;
                let perp = vec2(-(path.end - path.start).y, (path.end - path.start).x).normalize_or_zero();
                levy_pos = path.start + (path.end - path.start) * p + perp * sway * 7.0 * p;
            }
            Phase::Stolen(t) => {
                // Levy turns around and leaves, carrying the rook like it's a normal thing to do.
                let k = (t / STOLEN_WALK_SECS).clamp(0.0, 1.0);
                let e = k * k;
                levy_pos = path.end + (path.start - path.end) * e;
                rook_pos = center + (levy_pos - path.end) * 1.0;
                rook_rot = 0.25 * k + sway * 0.05;
            }
        }

        // --- draw rook (squishes when clicked) ---
        let s = 1.0 - 0.07 * squish;
        let rs = rook_size * s;
        draw_texture_ex(
            &rook_tex,
            rook_pos.x - rs.x / 2.0,
            rook_pos.y - rs.y / 2.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(rs),
                rotation: rook_rot,
                ..Default::default()
            },
        );

        // --- draw Levy (only if he's actually in the picture) ---
        if p > 0.0 || phase != Phase::Playing {
            let wobble = sway * 0.06;
            draw_texture_ex(
                &levy_tex,
                levy_pos.x - levy_size.x / 2.0,
                levy_pos.y - levy_size.y / 2.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(levy_size),
                    rotation: wobble,
                    ..Default::default()
                },
            );
        }

        // --- creeping red mood lighting (drawn over everything so Levy's photo backdrop vanishes into it) ---
        if p > 0.0 {
            draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, Color::new(0.55, 0.0, 0.0, 0.28 * p * p));
        }

        // --- the number (always on top, always white) ---
        let pop = 1.0 + 0.12 * squish;
        draw_centered_text(&count.to_string(), &font, WIN_W as f32 / 2.0, 120.0, (96.0 * pop) as u16, WHITE);

        // --- tiny hint that fades after the first click ---
        if hint_alpha > 0.0 {
            draw_centered_text(
                "click the rook",
                &font,
                WIN_W as f32 / 2.0,
                WIN_H as f32 - 36.0,
                28,
                Color::new(0.6, 0.6, 0.6, hint_alpha),
            );
        }

        next_frame().await;
    }
}
