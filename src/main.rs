// THE ROOOOOOOOK
//
// Click the rook. Number goes up. Don't click too fast, or Dehydrated Levy
// will slowly shuffle toward the rook. If he reaches it, he takes the rook,
// the game closes itself, and a pop-up says "Rook". That's the whole game.
//
// Rook Fragments: the ONLY way to earn them is to get caught by Levy. At the moment he
// takes the rook you're paid (points / 5) fragments, saved to disk. Next launch, a gold
// counter slides in from the top right and ticks up to your total, then slides away.
//
// The shop: press P (before your run starts, i.e. before your first click on the rook) to open the menu, click SHOP to slide the
// window open to the left. Spend Rook Fragments on Levy Protection and Glasses of Water.
//
// No escape: while Levy is carrying the rook off, the window can't be closed (X button,
// Alt+F4, taskbar). The game closes itself when he's done.
//
// Audio: a looping sound that gets louder the closer Levy gets, and a one-shot
// sound when the rook is stolen (the game waits for it to finish before closing).

// No console window on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;
use std::path::PathBuf;

const WIN_W: i32 = 800;
const WIN_H: i32 = 640;

const ROOK_PNG: &[u8] = include_bytes!("../assets/rook.png");
const LEVY_PNG: &[u8] = include_bytes!("../assets/levy.png");
const FONT_TTF: &[u8] = include_bytes!("../assets/font.ttf");
const FRAGMENTS_PNG: &[u8] = include_bytes!("../assets/rook_fragments_small.png");

const GOLD: Color = Color { r: 1.0, g: 0.80, b: 0.20, a: 1.0 };
const APPROACH_OGG: &[u8] = include_bytes!("../assets/approach.ogg");
const ROOK_OGG: &[u8] = include_bytes!("../assets/therook.ogg");
const BUY_OGG: &[u8] = include_bytes!("../assets/buy.ogg");
const NORMAL_LEVY_PNG: &[u8] = include_bytes!("../assets/normal_levy.png");
const SHIELD_PNG: &[u8] = include_bytes!("../assets/icon_shield.png");
const WATER_PNG: &[u8] = include_bytes!("../assets/icon_water.png");

/// How far the window slides open to the left when the shop is up (pixels).
const SIDEBAR_W: f32 = 380.0;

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

    // ---------------------------------------------------------------- Rook Fragments

    /// Points you need per Rook Fragment when Levy catches you.
    pub const POINTS_PER_FRAGMENT: u64 = 5;
    /// How long the gold counter slides in / out (seconds).
    pub const BANNER_SLIDE_SECS: f32 = 0.6;
    /// How long the gold counter sits there once it has finished counting.
    pub const BANNER_HOLD_SECS: f32 = 0.9;

    /// Fragments paid out when the rook is stolen after a session worth `points`.
    pub fn fragments_for(points: u64) -> u64 {
        points / POINTS_PER_FRAGMENT
    }

    /// Read the fragment total out of the save file's text. Anything weird counts as 0.
    pub fn parse_save(text: &str) -> u64 {
        text.lines()
            .filter_map(|l| l.trim().strip_prefix("fragments="))
            .filter_map(|v| v.trim().parse::<u64>().ok())
            .next()
            .unwrap_or(0)
    }

    pub fn format_save(fragments: u64) -> String {
        format!("fragments={fragments}\n")
    }

    /// Seconds the number spends counting up: a bit longer for bigger totals.
    pub fn count_secs(total: u64) -> f32 {
        (0.8 + 0.5 * (total.max(1) as f32).log10()).clamp(0.8, 3.0)
    }

    #[derive(Debug, PartialEq)]
    pub struct BannerFrame {
        /// 0.0 = fully hidden above the window, 1.0 = fully slid in.
        pub slide: f32,
        /// The number to show right now (counts up from 0 to the total).
        pub shown: u64,
    }

    /// The gold banner, `t` seconds after launch: slides down while counting up,
    /// holds, then slides back up. `None` when there's nothing (more) to show.
    pub fn banner_frame(t: f32, total: u64) -> Option<BannerFrame> {
        if total == 0 || t < 0.0 {
            return None;
        }
        let count = count_secs(total);
        let hold_end = count + BANNER_HOLD_SECS;
        let end = hold_end + BANNER_SLIDE_SECS;
        if t >= end {
            return None;
        }
        let ease_out = |x: f32| 1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3);
        let ease_in = |x: f32| x.clamp(0.0, 1.0).powi(2);
        let slide_in = ease_out(t / BANNER_SLIDE_SECS);
        let slide = if t < hold_end { slide_in } else { 1.0 - ease_in((t - hold_end) / BANNER_SLIDE_SECS) };
        let shown = if t >= count {
            total
        } else {
            ((total as f64) * (ease_out(t / count) as f64)) as u64
        };
        Some(BannerFrame { slide, shown })
    }

    // ---------------------------------------------------------------- The shop

    pub const SHIELD_PRICE: u64 = 75;
    pub const SHIELD_MAX: u32 = 3;
    pub const WATER_PRICE: u64 = 60;
    /// Each Glass of Water removes this fraction of the remaining "still dehydrated" odds.
    pub const WATER_STEP: f32 = 0.20;
    /// The Normal Levy chance from glasses of water never goes above this, and you can't buy past it.
    pub const WATER_CHANCE_CAP: f32 = 0.90;
    /// Every Normal Levy strike wears the water down by a random amount in this range (percentage points).
    pub const RUNDOWN_MIN: u32 = 5;
    pub const RUNDOWN_MAX: u32 = 10;
    /// When a shield bounces Levy away, he lands this far along his path (not all the way home).
    pub const REPEL_TO: f32 = 0.25;

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Item {
        Shield,
        Water,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Inventory {
        pub shields: u32,
        pub water: u32,
        /// How fresh the glasses are, in percent. Starts at 100 each run and runs down with every Normal Levy.
        pub water_potency: u32,
    }

    impl Default for Inventory {
        fn default() -> Self {
            Inventory { shields: 0, water: 0, water_potency: 100 }
        }
    }

    #[derive(Debug, PartialEq)]
    pub enum BuyResult {
        Bought,
        TooPoor,
        Maxed,
    }

    pub fn price(item: Item) -> u64 {
        match item {
            Item::Shield => SHIELD_PRICE,
            Item::Water => WATER_PRICE,
        }
    }

    /// Try to buy one of `item`. Only changes anything on `Bought`.
    pub fn try_buy(item: Item, fragments: &mut u64, inv: &mut Inventory) -> BuyResult {
        if is_maxed(item, inv) {
            return BuyResult::Maxed;
        }
        let cost = price(item);
        if *fragments < cost {
            return BuyResult::TooPoor;
        }
        *fragments -= cost;
        match item {
            Item::Shield => inv.shields += 1,
            Item::Water => inv.water += 1,
        }
        BuyResult::Bought
    }

    /// Chance from `glasses` of brand-new water with no cap applied: every glass helps a bit less
    /// than the one before. Only used to decide where the cap bites.
    fn raw_water_chance(glasses: u32) -> f32 {
        1.0 - (1.0 - WATER_STEP).powi(glasses.min(60) as i32)
    }

    /// Chance (0..1) from `glasses` of fresh water, never above the 90% cap.
    pub fn water_chance(glasses: u32) -> f32 {
        raw_water_chance(glasses).min(WATER_CHANCE_CAP)
    }

    /// Chance (0..1) that a freshly spawned Levy is the hydrated, Normal kind: the glasses' chance,
    /// scaled by how fresh the water still is (`potency_pct` 100 = fresh, 0 = all used up).
    pub fn normal_levy_chance(glasses: u32, potency_pct: u32) -> f32 {
        water_chance(glasses) * potency_pct.min(100) as f32 / 100.0
    }

    /// True once the glasses you hold have reached the 90% chance cap: no more water for you.
    pub fn water_maxed(glasses: u32) -> bool {
        raw_water_chance(glasses) >= WATER_CHANCE_CAP
    }

    /// How many glasses it takes to reach the cap (and so the most you can hold).
    pub fn water_max_glasses() -> u32 {
        (1..).find(|&n| water_maxed(n)).unwrap_or(u32::MAX)
    }

    /// Is `item` already at its purchase limit for this run?
    pub fn is_maxed(item: Item, inv: &Inventory) -> bool {
        match item {
            Item::Shield => inv.shields >= SHIELD_MAX,
            Item::Water => water_maxed(inv.water),
        }
    }

    /// The water after one Normal Levy strike. `roll` (any number) is clamped into 5..=10 percentage points.
    pub fn run_down(potency_pct: u32, roll: u32) -> u32 {
        potency_pct.saturating_sub(roll.clamp(RUNDOWN_MIN, RUNDOWN_MAX))
    }

    /// Normal Levy multiplies your points by 1.1, rounded up so he's always worth at least +1.
    pub fn boosted_points(points: u64) -> u64 {
        points.saturating_add(points / 10 + u64::from(points % 10 != 0))
    }

    /// The menu can only be opened BEFORE the run starts. The run starts with your first click on
    /// the rook, and from then on P does nothing (no shopping, and no pausing your way out of a chase).
    pub fn menu_allowed(run_started: bool) -> bool {
        !run_started
    }

    /// The rook is shoved away from Levy along whichever axis he's closest to, like a rook would move.
    /// `(dx, dy)` is where Levy is relative to the rook. Returns the unit direction the rook is pushed.
    pub fn cardinal_push(dx: f32, dy: f32) -> (f32, f32) {
        if dx.abs() >= dy.abs() {
            (if dx > 0.0 { -1.0 } else { 1.0 }, 0.0)
        } else {
            (0.0, if dy > 0.0 { -1.0 } else { 1.0 })
        }
    }

    pub const PUSH_SCROLL_SECS: f32 = 1.1;
    pub const PUSH_TOTAL_SECS: f32 = 1.9;

    #[derive(Debug, PartialEq)]
    pub struct PushFrame {
        /// 0..1: how far the chessboard has slid (1.0 = exactly one square).
        pub scroll: f32,
        /// 0..1: how visible the chessboard is.
        pub board_alpha: f32,
        /// 0..1: how far Normal Levy has walked away afterwards.
        pub levy_leave: f32,
    }

    /// The "Normal Levy pushes the rook one square" animation, `t` seconds after the strike.
    pub fn push_frame(t: f32) -> PushFrame {
        let t = t.clamp(0.0, PUSH_TOTAL_SECS);
        let k = (t / PUSH_SCROLL_SECS).clamp(0.0, 1.0);
        let scroll = k * k * (3.0 - 2.0 * k); // smoothstep
        let fade_in = (t / 0.25).clamp(0.0, 1.0);
        let fade_out = ((PUSH_TOTAL_SECS - t) / 0.5).clamp(0.0, 1.0);
        let levy_leave = ((t - PUSH_SCROLL_SECS) / (PUSH_TOTAL_SECS - PUSH_SCROLL_SECS)).clamp(0.0, 1.0);
        PushFrame { scroll, board_alpha: fade_in.min(fade_out), levy_leave }
    }

    // ---------------------------------------------------------------- Window slide-open maths

    /// How many pixels wider the window is when the sidebar is `t` (0..1) of the way open.
    pub fn sidebar_extra(t: f32, width: f32) -> i32 {
        let t = t.clamp(0.0, 1.0);
        (width * t * t * (3.0 - 2.0 * t)).round() as i32
    }

    /// Where the window's left edge goes when it grows `extra` px to the left.
    /// If that would push it off the left edge of the main screen, stop at the edge instead.
    pub fn window_x_for(base_x: i32, extra: i32) -> i32 {
        let x = base_x - extra;
        if base_x >= 0 && x < 0 {
            0
        } else {
            x
        }
    }

    /// Move `cur` toward `target` by at most `delta`.
    pub fn step_toward(cur: f32, target: f32, delta: f32) -> f32 {
        if cur < target {
            (cur + delta).min(target)
        } else {
            (cur - delta).max(target)
        }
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

        /// A shield just bounced Levy: knock him back and give the player a breather.
        pub fn repel(&mut self) {
            self.progress = REPEL_TO;
            self.clicks.clear();
        }

        /// Levy is done for now (Normal Levy after his visit): send him home.
        pub fn reset(&mut self) {
            self.progress = 0.0;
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
        fn fragments_are_paid_per_five_points() {
            assert_eq!(fragments_for(0), 0);
            assert_eq!(fragments_for(4), 0);
            assert_eq!(fragments_for(5), 1);
            assert_eq!(fragments_for(61), 12);
            assert_eq!(fragments_for(1000), 200);
        }

        #[test]
        fn save_file_round_trips_and_shrugs_off_garbage() {
            assert_eq!(parse_save(&format_save(0)), 0);
            assert_eq!(parse_save(&format_save(1234)), 1234);
            assert_eq!(parse_save(&format_save(u64::MAX)), u64::MAX);
            assert_eq!(parse_save(""), 0);
            assert_eq!(parse_save("rook rook rook"), 0);
            assert_eq!(parse_save("fragments=banana"), 0);
            assert_eq!(parse_save("fragments=-5"), 0);
            assert_eq!(parse_save("  fragments= 42 \n"), 42);
        }

        #[test]
        fn gold_banner_slides_in_counts_up_holds_and_leaves() {
            // nothing to show with no fragments
            assert_eq!(banner_frame(0.5, 0), None);

            let total = 250;
            let first = banner_frame(0.0, total).unwrap();
            assert_eq!(first.slide, 0.0);
            assert_eq!(first.shown, 0);

            // while it's counting, the number only ever goes up, and the slide stays in 0..=1
            let count = count_secs(total);
            let mut last = 0;
            let mut t = 0.0;
            while t < count {
                let f = banner_frame(t, total).unwrap();
                assert!(f.shown >= last, "number went down at t={t}");
                assert!((0.0..=1.0).contains(&f.slide));
                last = f.shown;
                t += 0.01;
            }

            // finished counting: exactly the total, fully slid in
            let held = banner_frame(count + 0.3, total).unwrap();
            assert_eq!(held.shown, total);
            assert_eq!(held.slide, 1.0);

            // slides back up and then it's gone
            let leaving = banner_frame(count + BANNER_HOLD_SECS + 0.3, total).unwrap();
            assert!(leaving.slide < 1.0 && leaving.slide > 0.0);
            assert_eq!(leaving.shown, total);
            assert_eq!(banner_frame(count + BANNER_HOLD_SECS + BANNER_SLIDE_SECS + 0.01, total), None);
        }

        #[test]
        fn shop_prices_caps_and_purchases() {
            let mut inv = Inventory::default();
            let mut rf = 74;
            assert_eq!(try_buy(Item::Shield, &mut rf, &mut inv), BuyResult::TooPoor);
            assert_eq!((rf, inv.shields), (74, 0), "a failed purchase must not cost anything");

            rf = 1000;
            for i in 1..=3 {
                assert_eq!(try_buy(Item::Shield, &mut rf, &mut inv), BuyResult::Bought);
                assert_eq!(inv.shields, i);
            }
            assert_eq!(rf, 1000 - 3 * SHIELD_PRICE);
            let before = rf;
            assert_eq!(try_buy(Item::Shield, &mut rf, &mut inv), BuyResult::Maxed);
            assert_eq!((rf, inv.shields), (before, 3), "the 4th shield is refused and free");

            // Glasses of water stack, but only until the chance hits the 90% cap
            let mut bought = 0;
            for _ in 0..100 {
                rf = 60;
                match try_buy(Item::Water, &mut rf, &mut inv) {
                    BuyResult::Bought => {
                        bought += 1;
                        assert_eq!(rf, 0);
                    }
                    BuyResult::Maxed => {
                        assert_eq!(rf, 60, "a refused glass costs nothing");
                        break;
                    }
                    BuyResult::TooPoor => panic!("had exactly enough"),
                }
            }
            assert_eq!(bought, water_max_glasses());
            assert_eq!(inv.water, water_max_glasses());
            assert!(is_maxed(Item::Water, &inv));
        }

        #[test]
        fn glasses_of_water_raise_the_chance_up_to_a_ninety_percent_cap() {
            assert_eq!(water_chance(0), 0.0);
            let mut last = 0.0;
            for g in 1..=water_max_glasses() {
                let c = water_chance(g);
                assert!(c > last, "chance should grow with every glass (g={g})");
                assert!(c <= WATER_CHANCE_CAP);
                last = c;
            }
            assert!((water_chance(1) - 0.20).abs() < 1e-5);
            assert!((water_chance(3) - 0.488).abs() < 1e-3);
            // the cap: it lands exactly on 90% and never goes past it, however much water there is
            assert_eq!(water_chance(water_max_glasses()), WATER_CHANCE_CAP);
            assert_eq!(water_chance(500), WATER_CHANCE_CAP);
            // one short of the limit you can still buy; at the limit you can't
            assert_eq!(water_max_glasses(), 11);
            assert!(!water_maxed(10));
            assert!(water_maxed(11));
        }

        #[test]
        fn stale_water_makes_normal_levy_rarer() {
            assert_eq!(normal_levy_chance(5, 100), water_chance(5));
            assert!((normal_levy_chance(5, 50) - water_chance(5) * 0.5).abs() < 1e-6);
            assert_eq!(normal_levy_chance(5, 0), 0.0);
            assert_eq!(normal_levy_chance(5, 250), water_chance(5), "potency can't be over 100%");
            assert_eq!(normal_levy_chance(0, 100), 0.0);
        }

        #[test]
        fn water_runs_down_five_to_ten_percent_per_normal_levy() {
            assert_eq!(run_down(100, 5), 95);
            assert_eq!(run_down(100, 7), 93);
            assert_eq!(run_down(100, 10), 90);
            assert_eq!(run_down(100, 1), 95, "a too-small roll is bumped up to 5");
            assert_eq!(run_down(100, 99), 90, "a too-big roll is cut down to 10");
            assert_eq!(run_down(3, 10), 0, "it stops at 0%, never below");
            assert_eq!(run_down(0, 10), 0);
            // fewest and most strikes it takes to drain a fresh stack: 10 and 20
            let strikes_to_empty = |roll: u32| {
                let (mut p, mut n) = (100, 0);
                while p > 0 {
                    p = run_down(p, roll);
                    n += 1;
                }
                n
            };
            assert_eq!(strikes_to_empty(10), 10);
            assert_eq!(strikes_to_empty(5), 20);
            assert_eq!(Inventory::default().water_potency, 100, "every run starts with fresh water");
        }

        #[test]
        fn normal_levy_multiplies_points_by_one_point_one_rounding_up() {
            assert_eq!(boosted_points(0), 0);
            assert_eq!(boosted_points(1), 2);
            assert_eq!(boosted_points(10), 11);
            assert_eq!(boosted_points(11), 13);
            assert_eq!(boosted_points(100), 110);
            assert_eq!(boosted_points(250), 275);
            assert_eq!(boosted_points(u64::MAX), u64::MAX);
        }

        #[test]
        fn menu_only_opens_before_the_run_starts() {
            assert!(menu_allowed(false), "before the first click the shop is open for business");
            assert!(!menu_allowed(true), "once the run has started, P does nothing");
        }

        #[test]
        fn a_shield_knocks_levy_back_and_clears_the_click_spree() {
            let mut d = Danger::default();
            for i in 0..20 {
                d.click(i as f64 * 0.05);
            }
            d.progress = 1.0;
            d.repel();
            assert_eq!(d.progress, REPEL_TO);
            assert_eq!(d.clicks_per_sec(1.0), 0);
            d.reset();
            assert_eq!(d.progress, 0.0);
        }

        #[test]
        fn normal_levy_pushes_the_rook_like_a_rook_would_move() {
            assert_eq!(cardinal_push(-170.0, 20.0), (1.0, 0.0)); // Levy on the left -> rook goes right
            assert_eq!(cardinal_push(170.0, -20.0), (-1.0, 0.0));
            assert_eq!(cardinal_push(10.0, -170.0), (0.0, 1.0)); // Levy above -> rook goes down
            assert_eq!(cardinal_push(-10.0, 170.0), (0.0, -1.0));
        }

        #[test]
        fn push_animation_slides_exactly_one_square_then_levy_leaves() {
            let a = push_frame(0.0);
            assert_eq!((a.scroll, a.board_alpha, a.levy_leave), (0.0, 0.0, 0.0));
            let mid = push_frame(0.5);
            assert!(mid.scroll > 0.0 && mid.scroll < 1.0);
            assert_eq!(mid.board_alpha, 1.0);
            let done_scroll = push_frame(PUSH_SCROLL_SECS);
            assert_eq!(done_scroll.scroll, 1.0);
            assert_eq!(done_scroll.levy_leave, 0.0);
            let end = push_frame(PUSH_TOTAL_SECS);
            assert_eq!((end.scroll, end.board_alpha, end.levy_leave), (1.0, 0.0, 1.0));
            // scrolling never goes backwards
            let mut last = 0.0;
            let mut t = 0.0;
            while t <= PUSH_TOTAL_SECS {
                let f = push_frame(t);
                assert!(f.scroll >= last);
                last = f.scroll;
                t += 0.01;
            }
        }

        #[test]
        fn window_slides_open_smoothly_and_stays_on_screen() {
            assert_eq!(sidebar_extra(0.0, 380.0), 0);
            assert_eq!(sidebar_extra(1.0, 380.0), 380);
            let mut last = 0;
            for i in 0..=100 {
                let e = sidebar_extra(i as f32 / 100.0, 380.0);
                assert!(e >= last);
                last = e;
            }
            assert_eq!(window_x_for(900, 380), 520); // plenty of room: grows leftward
            assert_eq!(window_x_for(100, 380), 0); // near the screen edge: stops at the edge
            assert_eq!(window_x_for(-1500, 380), -1880); // on a monitor left of the main one: no clamping
            assert_eq!(step_toward(0.0, 1.0, 0.25), 0.25);
            assert_eq!(step_toward(0.9, 1.0, 0.25), 1.0);
            assert_eq!(step_toward(0.1, 0.0, 0.25), 0.0);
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

use logic::{Danger, Item};

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Playing,
    /// Levy is walking off with the rook. Counts seconds.
    Stolen(f32),
    /// Normal Levy "moved" the rook one square: `dir` is the way the rook went. Counts seconds.
    Pushed { t: f32, dir: Vec2 },
}

#[derive(Clone, Copy, PartialEq)]
enum LevyKind {
    /// The usual. Takes the rook.
    Dehydrated,
    /// Hydrated by a Glass of Water. Multiplies your points and shoves the rook a square.
    Normal,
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

/// Where the save file lives (`ROOOK_SAVE_DIR` overrides the folder, handy for testing).
fn save_path() -> Option<PathBuf> {
    let dir = if let Some(d) = std::env::var_os("ROOOK_SAVE_DIR") {
        PathBuf::from(d)
    } else if cfg!(windows) {
        PathBuf::from(std::env::var_os("APPDATA")?).join("THE_ROOOOOOOOK")
    } else if let Some(x) = std::env::var_os("XDG_DATA_HOME") {
        PathBuf::from(x).join("THE_ROOOOOOOOK")
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".local/share/THE_ROOOOOOOOK")
    };
    Some(dir.join("save.txt"))
}

fn load_fragments() -> u64 {
    save_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| logic::parse_save(&t))
        .unwrap_or(0)
}

/// Best effort: if the disk says no, the rook just doesn't get remembered.
fn store_fragments(total: u64) {
    let Some(path) = save_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, logic::format_save(total)).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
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
        window_title: WINDOW_TITLE.to_owned(),
        window_width: WIN_W,
        window_height: WIN_H,
        window_resizable: false,
        icon,
        ..Default::default()
    }
}

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn message_box(title: &str, text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let text = wide(text);
    let title = wide(title);
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONINFORMATION | MB_TOPMOST | MB_SETFOREGROUND);
    }
}

#[cfg(not(windows))]
fn message_box(_title: &str, text: &str) {
    // Only here so the project builds on Linux/macOS for testing.
    println!("{text}");
}

fn show_rook_popup() {
    message_box("Rook", "Rook");
}

fn show_already_running() {
    message_box("THE ROOOOOOOOK", "THE ROOOOOOOOK is already running.\n\nOne rook is enough.");
}

/// Title of the game window (also how a second copy finds the first one).
const WINDOW_TITLE: &str = "THE ROOOOOOOOK";

/// Held for as long as the game runs; while it exists, no other copy of the game can start.
/// Dropping it (or the process exiting, however it exits) lets the next copy in.
struct InstanceGuard {
    #[cfg(windows)]
    handle: *mut core::ffi::c_void,
    #[cfg(not(windows))]
    _file: Option<std::fs::File>,
}

#[cfg(windows)]
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { windows_sys::Win32::Foundation::CloseHandle(self.handle) };
        }
    }
}

/// `None` means another copy of the game is already running.
#[cfg(windows)]
fn acquire_single_instance() -> Option<InstanceGuard> {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    // "Local\\" = one per login session, so different users on the same PC can each have a rook.
    let name = wide("Local\\THE_ROOOOOOOOK_single_instance");
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        let err = GetLastError(); // must be read right away, before anything else can overwrite it
        if handle.is_null() {
            // Couldn't make it. "Access denied" means the mutex exists and isn't ours to open: a copy is running.
            // Any other failure: don't lock the player out of their own game.
            return if err == ERROR_ACCESS_DENIED { None } else { Some(InstanceGuard { handle: std::ptr::null_mut() }) };
        }
        if err == ERROR_ALREADY_EXISTS {
            CloseHandle(handle);
            return None;
        }
        Some(InstanceGuard { handle })
    }
}

#[cfg(not(windows))]
fn acquire_single_instance() -> Option<InstanceGuard> {
    let path = std::env::temp_dir().join("THE_ROOOOOOOOK.lock");
    let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(path).ok();
    if let Some(f) = &file {
        if let Err(std::fs::TryLockError::WouldBlock) = f.try_lock() {
            return None;
        }
    }
    Some(InstanceGuard { _file: file })
}

/// The second copy was refused: drag the first copy's window to the front so the player can see it.
#[cfg(windows)]
fn focus_running_game() {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let title = wide(WINDOW_TITLE);
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if !hwnd.is_null() {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(not(windows))]
fn focus_running_game() {}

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

    // Only one rook at a time: a second copy refuses to start.
    let Some(_guard) = acquire_single_instance() else {
        focus_running_game();
        show_already_running();
        return;
    };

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

// ------------------------------------------------------------------ UI helpers

#[cfg(any(windows, target_os = "linux"))]
fn window_pos() -> (i32, i32) {
    let (x, y) = macroquad::miniquad::window::get_window_position();
    (x as i32, y as i32) // negative positions (monitors left of the main one) wrap in the u32, so cast back
}

#[cfg(not(any(windows, target_os = "linux")))]
fn window_pos() -> (i32, i32) {
    (0, 0)
}

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

fn draw_left_text(text: &str, font: &Font, x: f32, baseline_y: f32, size: u16, color: Color) {
    draw_text_ex(text, x, baseline_y, TextParams { font: Some(font), font_size: size, color, ..Default::default() });
}

fn wrap_text(text: &str, font: &Font, size: u16, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let trial = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if cur.is_empty() || measure_text(&trial, Some(font), size, 1.0).width <= max_w {
            cur = trial;
        } else {
            lines.push(std::mem::take(&mut cur));
            cur = word.to_string();
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// The chessboard that slides past when Normal Levy moves the rook a square.
/// `off` is how far the whole board has slid; one square of `sq` px is the rook's own square.
fn draw_board(center: Vec2, sq: f32, off: Vec2, alpha: f32, extra: f32) {
    if alpha <= 0.0 {
        return;
    }
    let ox = center.x - sq / 2.0 + off.x;
    let oy = center.y - sq / 2.0 + off.y;
    let i0 = ((-extra - sq - ox) / sq).floor() as i32;
    let i1 = ((WIN_W as f32 + sq - ox) / sq).ceil() as i32;
    let j0 = ((-sq - oy) / sq).floor() as i32;
    let j1 = ((WIN_H as f32 + sq - oy) / sq).ceil() as i32;
    for i in i0..=i1 {
        for j in j0..=j1 {
            let light = (i + j).rem_euclid(2) == 0;
            let c = if light { Color::new(0.26, 0.26, 0.31, alpha) } else { Color::new(0.09, 0.09, 0.115, alpha) };
            draw_rectangle(ox + i as f32 * sq, oy + j as f32 * sq, sq, sq, c);
        }
    }
}

struct Floaty {
    text: String,
    pos: Vec2,
    t: f32,
    color: Color,
    size: u16,
}

const FLOATY_SECS: f32 = 1.4;

// Shop layout (sidebar space has negative x: it's the strip to the left of the game area).
const CARD_Y0: f32 = 112.0;
const CARD_H: f32 = 244.0;
const CARD_GAP: f32 = 12.0;

fn card_y(i: usize) -> f32 {
    CARD_Y0 + i as f32 * (CARD_H + CARD_GAP)
}

fn buy_rect(i: usize) -> Rect {
    Rect::new(-14.0 - 14.0 - 120.0, card_y(i) + CARD_H - 14.0 - 40.0, 120.0, 40.0)
}

fn shop_btn_rect(btn_t: f32) -> Rect {
    Rect::new(18.0, WIN_H as f32 - 62.0 + (1.0 - ease_out(btn_t)) * 90.0, 130.0, 44.0)
}

async fn game() {
    rand::srand((macroquad::miniquad::date::now() * 1000.0) as u64);

    let load_tex = |bytes: &[u8]| {
        let t = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
        t.set_filter(FilterMode::Linear);
        t
    };
    let rook_tex = load_tex(ROOK_PNG);
    let levy_tex = load_tex(LEVY_PNG);
    let normal_tex = load_tex(NORMAL_LEVY_PNG);
    let frag_tex = load_tex(FRAGMENTS_PNG);
    let shield_tex = load_tex(SHIELD_PNG);
    let water_tex = load_tex(WATER_PNG);
    let font = load_ttf_font_from_bytes(FONT_TTF).expect("font");

    // Audio is optional: if a sound can't load for some reason, the game simply runs silently.
    let approach_snd: Option<Sound> = load_sound_from_bytes(APPROACH_OGG).await.ok();
    let rook_snd: Option<Sound> = load_sound_from_bytes(ROOK_OGG).await.ok();
    let buy_snd: Option<Sound> = load_sound_from_bytes(BUY_OGG).await.ok();
    let mut approach_playing = false;

    // We decide when the window closes: usually right away, but not while Levy has the rook.
    prevent_quit();

    let center = vec2(WIN_W as f32 / 2.0, 365.0);
    let rook_size = vec2(rook_tex.width() * 1.15, rook_tex.height() * 1.15);
    let levy_size = vec2(210.0, 210.0);
    let normal_size = vec2(normal_tex.width() * 210.0 / normal_tex.height(), 210.0);
    let rook_rect = Rect::new(center.x - rook_size.x / 2.0, center.y - rook_size.y / 2.0, rook_size.x, rook_size.y);
    const SQ: f32 = 170.0; // size of a chessboard square

    let shop_items: [(Item, &str, &str, &Texture2D); 2] = [
        (Item::Shield, "Levy Protection", "Blocks Levy for one strike, then it breaks. Hold up to 3 per run.", &shield_tex),
        (
            Item::Water,
            "Glass of Water",
            "Hydrates Levy so a Normal Levy can show up. He multiplies your points by 1.1 and pushes the rook a square. Wears off with each visit.",
            &water_tex,
        ),
    ];

    let mut count: u64 = 0;

    // Rook Fragments: loaded once at launch; the gold banner replays this total.
    let mut fragments = load_fragments();
    let banner_total = fragments;
    let banner_start = get_time();
    let mut disp_value: f64 = 0.0; // the number shown in the gold currency text

    let mut danger = Danger::default();
    let mut inv = logic::Inventory::default();
    let mut levy_kind = LevyKind::Dehydrated;
    let mut phase = Phase::Playing;
    let mut path = make_path(center, 0.0);
    let mut was_hidden = true;
    let mut shown_p = 0.0_f32; // Levy's drawn progress (drops fast when a shield knocks him back)
    let mut squish = 0.0_f32; // 1.0 right after a click, decays to 0
    let mut hint_alpha = 1.0_f32;
    let mut sub_alpha = 1.0_f32;
    let mut first_click_at: Option<f64> = None;
    let mut menu_ever_opened = false;

    // --- menu / shop state ---
    let mut menu_open = false; // "P mode": the game is frozen and the shop button is showing
    let mut shop_open = false; // the sidebar is open (window slid out to the left)
    let mut btn_t = 0.0_f32; // shop button sliding up from the bottom
    let mut cur_t = 0.0_f32; // gold currency text sliding down from the top
    let mut side_t = 0.0_f32; // window sliding open
    let mut was_resizing = false;
    let mut base_pos = (0_i32, 0_i32); // where the window sits when it is NOT slid open
    let mut applied_pos: Option<(i32, i32)> = None;
    let mut applied_extra = 0_i32;
    let mut deny_t = [0.0_f32; 2];
    let mut bought_t = [0.0_f32; 2];

    let mut shield_flash = 0.0_f32;
    let mut floaties: Vec<Floaty> = Vec::new();

    loop {
        let dt = get_frame_time().min(0.1);
        let now = get_time();

        // The window can be wider than the game: the game area stays 800 wide at the right,
        // and the strip to its left (negative x in our coordinates) is the shop sidebar.
        let extra = (screen_width() - WIN_W as f32).max(0.0);
        let mut cam = Camera2D::from_display_rect(Rect::new(-extra, 0.0, WIN_W as f32 + extra, WIN_H as f32));
        cam.zoom.y = -cam.zoom.y; // from_display_rect is y-up here; the game is drawn y-down
        set_camera(&cam);
        clear_background(BLACK);

        let (mx, my) = mouse_position();
        let mouse = vec2(mx - extra, my);
        let clicked = is_mouse_button_pressed(MouseButton::Left);

        // ================================================================ menu input
        let resizing = side_t > 0.0 && side_t < 1.0;
        let paused_before = menu_open || btn_t > 0.0 || cur_t > 0.0 || side_t > 0.0;
        if is_key_pressed(KeyCode::P) && !resizing {
            if menu_open {
                // P again closes every menu.
                menu_open = false;
                shop_open = false;
            } else if !paused_before
                && phase == Phase::Playing
                && logic::menu_allowed(first_click_at.is_some())
            {
                menu_open = true;
                menu_ever_opened = true;
            }
        }
        if clicked && menu_open && !resizing {
            if btn_t >= 0.99 && shop_btn_rect(btn_t).contains(mouse) {
                shop_open = !shop_open;
            } else if shop_open && side_t >= 0.999 {
                for (i, (item, ..)) in shop_items.iter().enumerate() {
                    if buy_rect(i).contains(mouse) {
                        match logic::try_buy(*item, &mut fragments, &mut inv) {
                            logic::BuyResult::Bought => {
                                store_fragments(fragments); // spending is permanent, no refund-by-quitting
                                if let Some(snd) = &buy_snd {
                                    play_sound(snd, PlaySoundParams { looped: false, volume: 0.9 });
                                }
                                bought_t[i] = 1.0;
                            }
                            _ => deny_t[i] = 1.0,
                        }
                    }
                }
            }
        }

        btn_t = logic::step_toward(btn_t, if menu_open { 1.0 } else { 0.0 }, dt / 0.25);
        cur_t = logic::step_toward(cur_t, if shop_open { 1.0 } else { 0.0 }, dt / 0.35);
        side_t = logic::step_toward(side_t, if shop_open { 1.0 } else { 0.0 }, dt / 0.30);

        // ---- slide the real window open to the left (and back) ----
        let resizing_now = side_t > 0.0 && side_t < 1.0;
        let want_extra = logic::sidebar_extra(side_t, SIDEBAR_W);
        if resizing_now && !was_resizing {
            // A slide is starting from a settled window: note where the closed window lives
            // (this also notices if the player dragged it around while the shop was open).
            let cur = window_pos();
            base_pos = match applied_pos {
                None => cur,
                Some(ap) => (base_pos.0 + cur.0 - ap.0, base_pos.1 + cur.1 - ap.1),
            };
        }
        was_resizing = resizing_now;
        if want_extra != applied_extra {
            let nx = logic::window_x_for(base_pos.0, want_extra);
            macroquad::miniquad::window::set_window_position(nx as u32, base_pos.1 as u32);
            macroquad::miniquad::window::set_window_size((WIN_W + want_extra) as u32, WIN_H as u32);
            applied_pos = Some((nx, base_pos.1));
            applied_extra = want_extra;
        }

        // In P mode (until every menu has finished closing) the game is frozen.
        let paused = menu_open || btn_t > 0.0 || cur_t > 0.0 || side_t > 0.0;

        // ================================================================ gameplay
        if !paused && clicked && matches!(phase, Phase::Playing | Phase::Pushed { .. }) && rook_rect.contains(mouse) {
            count += 1;
            squish = 1.0;
            danger.click(now);
            if first_click_at.is_none() {
                first_click_at = Some(now);
            }
        }

        match phase {
            Phase::Playing => {
                if !paused {
                    // --- Levy ---
                    if danger.tick(now, dt) {
                        match levy_kind {
                            LevyKind::Dehydrated if inv.shields > 0 => {
                                // A shield breaks and bounces him back.
                                inv.shields -= 1;
                                danger.repel();
                                shield_flash = 1.0;
                                floaties.push(Floaty {
                                    text: "BLOCKED!".into(),
                                    pos: center + vec2(0.0, -150.0),
                                    t: 0.0,
                                    color: Color::new(0.5, 0.82, 1.0, 1.0),
                                    size: 46,
                                });
                            }
                            LevyKind::Dehydrated => {
                                // The ONLY way to earn Rook Fragments: get caught. Paid and saved right now,
                                // so it counts even if you close the game during the getaway.
                                fragments = fragments.saturating_add(logic::fragments_for(count));
                                store_fragments(fragments);

                                if let Some(snd) = &rook_snd {
                                    play_sound(snd, PlaySoundParams { looped: false, volume: 1.0 });
                                }
                                phase = Phase::Stolen(0.0);
                            }
                            LevyKind::Normal => {
                                // A hydrated Levy: points x1.1, and he shoves the rook one square.
                                count = logic::boosted_points(count);
                                squish = 1.0;
                                let rel = path.end - center;
                                let (px, py) = logic::cardinal_push(rel.x, rel.y);
                                floaties.push(Floaty {
                                    text: "x1.1".into(),
                                    pos: vec2(WIN_W as f32 / 2.0 + 130.0, 92.0),
                                    t: 0.0,
                                    color: GOLD,
                                    size: 54,
                                });
                                // The water wears off a little every time a Normal Levy gets his visit.
                                if inv.water > 0 {
                                    let roll = rand::gen_range(logic::RUNDOWN_MIN, logic::RUNDOWN_MAX + 1);
                                    let before = inv.water_potency;
                                    inv.water_potency = logic::run_down(before, roll);
                                    let lost = before - inv.water_potency;
                                    if lost > 0 {
                                        let water_x = 16.0 + if inv.shields > 0 { 108.0 } else { 0.0 } + 46.0 + 28.0;
                                        floaties.push(Floaty {
                                            text: format!("-{lost}%"),
                                            pos: vec2(water_x, 132.0),
                                            t: 0.0,
                                            color: Color::new(0.45, 0.78, 1.0, 1.0),
                                            size: 30,
                                        });
                                    }
                                }
                                danger.reset();
                                phase = Phase::Pushed { t: 0.0, dir: vec2(px, py) };
                            }
                        }
                    }

                    let hidden = danger.progress <= 0.0;
                    if was_hidden && !hidden && phase == Phase::Playing {
                        // He's about to appear: pick a random side to come from, and whether
                        // the glasses of water have worked on him.
                        path = make_path(center, rand::gen_range(0.0, std::f32::consts::TAU));
                        levy_kind = if rand::gen_range(0.0, 1.0) < logic::normal_levy_chance(inv.water, inv.water_potency) {
                            LevyKind::Normal
                        } else {
                            LevyKind::Dehydrated
                        };
                    }
                    was_hidden = hidden;
                }
            }
            Phase::Stolen(t) => {
                let t = t + dt;
                phase = Phase::Stolen(t);
                if t > STOLEN_TOTAL_SECS {
                    game_over_rook();
                }
            }
            Phase::Pushed { t, dir } => {
                let t = t + dt;
                phase = if t >= logic::PUSH_TOTAL_SECS { Phase::Playing } else { Phase::Pushed { t, dir } };
            }
        }

        // --- the window's close button / Alt+F4 / taskbar close ---
        if is_quit_requested() && !matches!(phase, Phase::Stolen(_)) {
            // Fine, leave. (If Levy is mid-theft the request is simply ignored: there's no escape.)
            macroquad::miniquad::window::order_quit();
        }

        // --- the closer he gets, the louder it gets (and it's silent while you're in the menu) ---
        if let Some(snd) = &approach_snd {
            if phase == Phase::Playing && !paused && danger.progress > 0.0 {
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

        // --- little per-frame animations ---
        if danger.progress < shown_p {
            shown_p = (shown_p - dt * 2.5).max(danger.progress);
        } else {
            shown_p = danger.progress;
        }
        squish = (squish - dt * 9.0).max(0.0);
        if count > 0 {
            hint_alpha = (hint_alpha - dt * 0.8).max(0.0);
        }
        let sub_should_fade = menu_ever_opened || first_click_at.is_some(); // P stops working at your first click
        if sub_should_fade {
            sub_alpha = (sub_alpha - dt * 0.8).max(0.0);
        }
        shield_flash = (shield_flash - dt / 0.7).max(0.0);
        for f in floaties.iter_mut() {
            f.t += dt;
        }
        floaties.retain(|f| f.t < FLOATY_SECS);
        for v in deny_t.iter_mut().chain(bought_t.iter_mut()) {
            *v = (*v - dt / 0.35).max(0.0);
        }

        // --- the gold currency text: replays your total at launch, and shows your balance in the shop ---
        let banner = logic::banner_frame((now - banner_start) as f32, banner_total);
        let banner_slide = banner.as_ref().map_or(0.0, |b| b.slide);
        if let Some(b) = &banner {
            disp_value = b.shown as f64;
        } else {
            let diff = fragments as f64 - disp_value;
            disp_value = if diff.abs() < 0.5 { fragments as f64 } else { disp_value + diff * (1.0 - (-9.0 * dt as f64).exp()) };
        }
        let currency_slide = banner_slide.max(ease_out(cur_t));

        // ================================================================ drawing
        let p = shown_p;
        let threat = if levy_kind == LevyKind::Dehydrated { p } else { 0.0 };
        let sway = (now as f32 * 2.6).sin();

        // --- rook + Levy positions ---
        let levy_pos;
        let rook_pos;
        let rook_rot;
        let perp = vec2(-(path.end - path.start).y, (path.end - path.start).x).normalize_or_zero();
        match phase {
            Phase::Playing => {
                // The rook trembles as (Dehydrated) Levy gets close.
                let tremble = threat * threat * 5.0;
                let jx = (now as f32 * 63.0).sin() * tremble;
                let jy = (now as f32 * 71.0).cos() * tremble;
                rook_pos = center + vec2(jx, jy);
                rook_rot = 0.0;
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
            Phase::Pushed { t, .. } => {
                // The rook stays put; the board slides, then Normal Levy strolls off.
                let f = logic::push_frame(t);
                let e = f.levy_leave * f.levy_leave;
                rook_pos = center;
                rook_rot = 0.0;
                levy_pos = path.end + (path.start - path.end) * e + perp * sway * 5.0;
            }
        }

        // --- the chessboard that slides by when Normal Levy moves the rook ---
        if let Phase::Pushed { t, dir } = phase {
            let f = logic::push_frame(t);
            draw_board(center, SQ, -dir * SQ * f.scroll, f.board_alpha, extra);
        }

        // --- draw rook (squishes when clicked) ---
        let s = 1.0 - 0.07 * squish;
        let rs = rook_size * s;
        draw_texture_ex(
            &rook_tex,
            rook_pos.x - rs.x / 2.0,
            rook_pos.y - rs.y / 2.0,
            WHITE,
            DrawTextureParams { dest_size: Some(rs), rotation: rook_rot, ..Default::default() },
        );

        // --- draw Levy (only if he's actually in the picture) ---
        if p > 0.0 || phase != Phase::Playing {
            let (tex, size) = match levy_kind {
                LevyKind::Dehydrated => (&levy_tex, levy_size),
                LevyKind::Normal => (&normal_tex, normal_size),
            };
            draw_texture_ex(
                tex,
                levy_pos.x - size.x / 2.0,
                levy_pos.y - size.y / 2.0,
                WHITE,
                DrawTextureParams { dest_size: Some(size), rotation: sway * 0.06, ..Default::default() },
            );
        }

        // --- shield burst when Levy Protection soaks a strike ---
        if shield_flash > 0.0 {
            let k = 1.0 - shield_flash;
            draw_circle_lines(center.x, center.y, 120.0 + 140.0 * ease_out(k), 4.0 + 10.0 * shield_flash, Color::new(0.5, 0.82, 1.0, shield_flash));
            draw_circle(center.x, center.y, 120.0 + 60.0 * ease_out(k), Color::new(0.4, 0.7, 1.0, 0.18 * shield_flash));
        }

        // --- creeping red mood lighting, only for the dehydrated kind (drawn over everything
        //     so Levy's photo backdrop vanishes into it) ---
        if threat > 0.0 {
            draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, Color::new(0.55, 0.0, 0.0, 0.28 * threat * threat));
        }

        // --- the number (always on top, always white) ---
        let pop = 1.0 + 0.12 * squish;
        draw_centered_text(&count.to_string(), &font, WIN_W as f32 / 2.0, 120.0, (96.0 * pop) as u16, WHITE);

        for f in &floaties {
            let k = f.t / FLOATY_SECS;
            let y = f.pos.y - 46.0 * ease_out(k);
            let a = (1.0 - k * k).clamp(0.0, 1.0);
            let w = measure_text(&f.text, Some(&font), f.size, 1.0).width;
            draw_left_text(&f.text, &font, f.pos.x - w / 2.0 + 2.0, y + 2.0, f.size, Color::new(0.0, 0.0, 0.0, 0.6 * a));
            draw_left_text(&f.text, &font, f.pos.x - w / 2.0, y, f.size, with_alpha(f.color, a));
        }

        // --- what you're carrying this run (top left) ---
        let mut hx = 16.0;
        if inv.shields > 0 {
            draw_texture_ex(&shield_tex, hx, 14.0, WHITE, DrawTextureParams { dest_size: Some(vec2(40.0, 40.0)), ..Default::default() });
            draw_left_text(&format!("x{}", inv.shields), &font, hx + 46.0, 44.0, 28, WHITE);
            hx += 108.0;
        }
        if inv.water > 0 {
            draw_texture_ex(&water_tex, hx, 14.0, WHITE, DrawTextureParams { dest_size: Some(vec2(40.0, 40.0)), ..Default::default() });
            draw_left_text(&format!("x{}", inv.water), &font, hx + 46.0, 44.0, 28, WHITE);
            // how fresh the water still is: starts at 100%, runs down with every Normal Levy
            draw_left_text(&format!("{}%", inv.water_potency), &font, hx + 46.0, 64.0, 18, Color::new(0.45, 0.78, 1.0, 1.0));
        }

        // --- dim the game while it's frozen in P mode ---
        if btn_t > 0.0 {
            draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, Color::new(0.0, 0.0, 0.0, 0.45 * ease_out(btn_t)));
        }

        // --- Rook Fragments text: gold, top right. Slides in counting up at launch, and slides down when the shop opens ---
        if currency_slide > 0.0 {
            let size = 54u16;
            let icon = 64.0;
            let gap = 10.0;
            let right = WIN_W as f32 - 22.0;
            let top = -90.0 + (16.0 + 90.0) * currency_slide;

            let shown = disp_value.round().max(0.0) as u64;
            let widest = shown.max(fragments).max(banner_total);
            let final_w = measure_text(&widest.to_string(), Some(&font), size, 1.0).width;
            let text = shown.to_string();
            let dims = measure_text(&text, Some(&font), size, 1.0);

            draw_texture_ex(
                &frag_tex,
                right - final_w - gap - icon,
                top,
                WHITE,
                DrawTextureParams { dest_size: Some(vec2(icon, icon)), ..Default::default() },
            );
            let baseline = top + icon * 0.5 + dims.height * 0.5;
            let x = right - dims.width;
            draw_left_text(&text, &font, x + 2.0, baseline + 2.0, size, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_left_text(&text, &font, x, baseline, size, GOLD);
        }

        // --- tiny hints: "click the rook" fades after your first click; the P hint hangs around a bit longer ---
        if hint_alpha > 0.0 {
            draw_centered_text("click the rook", &font, WIN_W as f32 / 2.0, WIN_H as f32 - 40.0, 28, Color::new(0.6, 0.6, 0.6, hint_alpha));
        }
        if sub_alpha > 0.0 {
            draw_centered_text("press P to open menu", &font, WIN_W as f32 / 2.0, WIN_H as f32 - 16.0, 18, Color::new(0.5, 0.5, 0.5, sub_alpha));
        }

        // --- the SHOP button (bottom left), only while in P mode ---
        if btn_t > 0.0 {
            let r = shop_btn_rect(btn_t);
            let hover = r.contains(mouse) && btn_t >= 0.99;
            let fill = if shop_open { Color::new(0.20, 0.17, 0.07, 1.0) } else if hover { Color::new(0.20, 0.20, 0.26, 1.0) } else { Color::new(0.11, 0.11, 0.15, 1.0) };
            let border = if shop_open || hover { GOLD } else { Color::new(0.4, 0.4, 0.46, 1.0) };
            draw_rectangle(r.x, r.y, r.w, r.h, fill);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, border);
            let w = measure_text("SHOP", Some(&font), 26, 1.0).width;
            draw_left_text("SHOP", &font, r.x + (r.w - w) / 2.0, r.y + 31.0, 26, WHITE);
        }

        // ================================================================ the shop sidebar
        if extra > 0.5 {
            let px = -SIDEBAR_W;
            draw_rectangle(px, 0.0, SIDEBAR_W, WIN_H as f32, Color::new(0.047, 0.047, 0.063, 1.0));
            draw_line(-1.5, 0.0, -1.5, WIN_H as f32, 3.0, Color::new(0.42, 0.34, 0.12, 1.0));
            draw_left_text("SHOP", &font, px + 22.0, 64.0, 48, WHITE);
            draw_left_text("spend your Rook Fragments", &font, px + 24.0, 90.0, 16, Color::new(0.55, 0.55, 0.6, 1.0));

            let can_hover = side_t >= 0.999;
            for (i, (item, name, desc, tex)) in shop_items.iter().enumerate() {
                let cy = card_y(i);
                let price = logic::price(*item);
                draw_rectangle(px + 14.0, cy, SIDEBAR_W - 28.0, CARD_H, Color::new(0.08, 0.08, 0.10, 1.0));
                draw_rectangle_lines(px + 14.0, cy, SIDEBAR_W - 28.0, CARD_H, 2.0, Color::new(0.2, 0.2, 0.24, 1.0));
                draw_texture_ex(tex, px + 28.0, cy + 16.0, WHITE, DrawTextureParams { dest_size: Some(vec2(64.0, 64.0)), ..Default::default() });
                draw_left_text(name, &font, px + 106.0, cy + 42.0, 26, WHITE);

                let owned_text = match item {
                    Item::Shield => format!("owned {}/{}", inv.shields, logic::SHIELD_MAX),
                    Item::Water => format!("owned {}/{}", inv.water, logic::water_max_glasses()),
                };
                draw_left_text(&owned_text, &font, px + 106.0, cy + 68.0, 17, Color::new(0.6, 0.6, 0.66, 1.0));

                let mut ty = cy + 104.0;
                for line in wrap_text(desc, &font, 15, SIDEBAR_W - 28.0 - 28.0) {
                    draw_left_text(&line, &font, px + 28.0, ty, 15, Color::new(0.78, 0.78, 0.82, 1.0));
                    ty += 20.0;
                }
                if *item == Item::Water {
                    let chance = logic::normal_levy_chance(inv.water, inv.water_potency) * 100.0;
                    draw_left_text(&format!("Normal Levy chance: {chance:.0}%"), &font, px + 28.0, ty + 4.0, 15, Color::new(0.45, 0.78, 1.0, 1.0));
                }

                // price + BUY
                let afford = fragments >= price;
                let maxed = logic::is_maxed(*item, &inv);
                let r = buy_rect(i);
                draw_texture_ex(&frag_tex, px + 26.0, r.y + 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(36.0, 36.0)), ..Default::default() });
                let price_col = if afford { GOLD } else { Color::new(0.85, 0.35, 0.3, 1.0) };
                draw_left_text(&price.to_string(), &font, px + 68.0, r.y + 29.0, 28, price_col);

                let base = if maxed {
                    Color::new(0.18, 0.18, 0.2, 1.0)
                } else if afford {
                    Color::new(0.16, 0.52, 0.27, 1.0)
                } else {
                    Color::new(0.27, 0.2, 0.2, 1.0)
                };
                let hovered = can_hover && r.contains(mouse) && afford && !maxed;
                let mut col = if hovered { lerp_color(base, WHITE, 0.18) } else { base };
                col = lerp_color(col, Color::new(0.85, 0.15, 0.15, 1.0), deny_t[i]);
                col = lerp_color(col, Color::new(1.0, 0.95, 0.6, 1.0), bought_t[i] * 0.8);
                draw_rectangle(r.x, r.y, r.w, r.h, col);
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.0, 0.0, 0.0, 0.45));
                let label = if maxed { "MAX" } else { "BUY" };
                let lw = measure_text(label, Some(&font), 24, 1.0).width;
                draw_left_text(label, &font, r.x + (r.w - lw) / 2.0, r.y + 28.0, 24, if maxed || !afford { Color::new(0.7, 0.7, 0.72, 1.0) } else { WHITE });
            }
            draw_centered_text("press P to close", &font, px + SIDEBAR_W / 2.0, WIN_H as f32 - 14.0, 16, Color::new(0.5, 0.5, 0.55, 1.0));
        }

        next_frame().await;
    }
}

#[cfg(test)]
mod instance_tests {
    use super::*;

    #[test]
    fn only_one_copy_of_the_game_can_run_at_a_time() {
        let first = acquire_single_instance();
        assert!(first.is_some(), "the first copy should get in");
        assert!(acquire_single_instance().is_none(), "a second copy must be refused");
        assert!(acquire_single_instance().is_none(), "...and a third");
        drop(first);
        let again = acquire_single_instance();
        assert!(again.is_some(), "once the first copy is gone, a new one can start");
    }
}
