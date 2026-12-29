//! How fast the player drives, and how far they have: bright numbers over the road, as a car throws them on its windscreen, with nothing behind them but
//! a soft shadow. They come when the player takes the wheel and go when they let go of it, open a menu or are shown a scene.
//!
//! The numbers are the game's own ([`crate::watch`]). The way is what the speed makes of the time: that of this drive, and that of all drives, which is
//! kept in `odometer.txt` beside the saves.
//! The bow over them is the engine's: how fast it turns, up to the most it can, with the gear under the speed. What has no engine to tell of, or flies,
//! has its speed there.
//! (That a speed is eased over an eighth of a second, and what is too fast to be one, are Kerosene's, ACDevkit, MIT.)
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::Pane;
use super::glass::{between, each, faded, over};
use super::page::{ACCENT, Colour, How, Side};
use super::paint::Canvas;
use crate::settings::Speedometer;
use crate::watch::{self, Doing, Drive, Revs};

/// How much room it has, in the height of the panels' text: as high as the map it stands beside.
const SIZE: [f32; 2] = [12.2, 9.8];
const MIDDLE: f32 = SIZE[0] / 2.0;
/// The bow over it all, of the revolutions or, where there are none, of the speed: the middle of its circle, how far it is from there, and how far it goes to each side (radians).
const ROUND: [f32; 2] = [MIDDLE, 7.95];
const FAR: f32 = 7.25;
const SIDE: f32 = 0.80;
const THIN: f32 = 0.17;
/// Its marks: so many parts, each so many of them a longer one; where they begin under it, how long they are and how thick.
const PARTS: u32 = 12;
const LONGER: u32 = 3;
const UNDER: f32 = 0.34;
const MARKS: [f32; 2] = [0.36, 0.66];
const MARK: f32 = 0.11;
/// What one part stands for, in km/h or mph, on the ground and in the air.
const EACH: [[f64; 2]; 2] = [[20.0, 50.0], [12.5, 30.0]];
/// How high a number is, how wide, and how far from the next one.
const HIGH: f32 = 2.8;
const WIDE: f32 = 0.54 * HIGH;
const STEP: f32 = 0.70 * HIGH;
/// How thick one of its seven strokes is, and the gap between two of them.
const THICK: f32 = 0.130 * HIGH;
const GAP: f32 = 0.030 * HIGH;
/// Where the numbers stand, the gear under them, and the way.
const STANDS: f32 = 5.95;
const GEAR: f32 = 7.90;
const WAY: f32 = 9.25;
/// How large the gear is, to the numbers.
const SMALL: f32 = 0.48;
/// The bow shows how fast the engine turns, if the vehicle tells, up to the thousand over the most it can. From so much of the most on it is red.
const RED: f32 = 0.9;
const TOO_MANY: Colour = [0xff, 0x4d, 0x5e];
/// How far under the bow the thousands stand.
const THOUSANDS: f32 = 1.52;
/// The bow's end.
const LAST: Colour = [0xd8, 0xb8, 0xff];
/// How much the numbers lean over to the right.
const LEANS: f32 = 0.13;
/// How far the shadow reaches, and how dark it is.
const REACHES: f32 = 0.34;
const DARK: f32 = 0.60;
/// How bright the numbers are, the way under them, and what is out.
const BRIGHT: f32 = 0.95;
const QUIET: f32 = 0.80;
const OUT: f32 = 0.30;
/// Where it stands in a picture `high` high, by its corner (at the right, at the bottom): free of all the game's own interface can show, by the plan of it
/// in the game's settings (UI, HUD notifications). At the lower left that is beside the map: over the map are the turns to take, the street, and the
/// vehicle's name with its fuel. In the other corners it is beside the health, beside the weapon and over the phone.
fn place(corner: [bool; 2], picture: [u32; 2], size: [u32; 2]) -> [u32; 2] {
    let high = picture[1] as f32;
    let [side, top] = match corner {
        [false, true] => [0.322, 0.980 * high - size[1] as f32],
        [false, false] => [0.205, 0.028 * high],
        [true, false] => [0.265, 0.028 * high],
        [true, true] => [0.0245, 0.695 * high - size[1] as f32],
    };
    // (In a wider picture the interface stands in the middle, but for the map if the player wants it at the edge.)
    let beside = if corner == [false, true] && !crate::wide::radar_is_at_the_edge() { (picture[0] as f32 - high * 16.0 / 9.0).max(0.0) / 2.0 } else { 0.0 };
    let side = (side * high + beside) as u32;
    [if corner[0] { picture[0].saturating_sub(size[0] + side) } else { side }, top.max(0.0) as u32]
}

/// How large it is in a picture so high.
fn size(high: u32) -> [usize; 2] {
    SIZE.map(|n| (n * high as f32 / 64.0).round() as usize)
}

/// Where it stands and how large it is.
#[cfg(test)]
pub(super) fn stands(corner: [bool; 2], picture: [u32; 2]) -> [[u32; 2]; 2] {
    let size = size(picture[1]).map(|n| n as u32);
    [place(corner, picture, size), size]
}

/// How far words in the middle of the picture may go to each side without coming to it, if they stand between these two heights (parts of the picture's).
pub(super) fn leaves(wants: Speedometer, picture: [u32; 2], between: [f32; 2]) -> Option<f32> {
    let size = size(picture[1]).map(|n| n as u32);
    let at = place(wants.corner, picture, size);
    let [top, bottom] = [at[1], at[1] + size[1]].map(|y| y as f32 / picture[1] as f32);
    let middle = picture[0] as f32 / 2.0;
    let far = if wants.corner[0] { at[0] as f32 - middle } else { middle - (at[0] + size[0]) as f32 };
    (top < between[1] && bottom > between[0]).then_some(far - picture[1] as f32 * 0.008)
}

/// Letters made for such things; where Windows has none of them it takes others.
const LETTERS: &str = "Bahnschrift";

/// What is seen of it: painted anew when any of this is another.
#[derive(Clone, PartialEq, Debug)]
struct Shows {
    picture: [u32; 2],
    corner: [bool; 2],
    speed: u32,
    unit: &'static str,
    /// The gear it is in, if the vehicle tells.
    gear: Option<u8>,
    /// For how many thousand turns there is room on the bow, and at how many hundred of them it gets red; `None`: it shows the speed.
    revs: Option<[u32; 2]>,
    way: String,
    /// How much of the bow is lit, in 256 parts, and how much of it all is there, in 16.
    bow: u32,
    there: u32,
}

pub(super) struct Speedo {
    file: PathBuf,
    /// The ways, in metres: of this drive, of all, and of all as it is in the file.
    trip: f64,
    total: f64,
    kept: f64,
    kept_at: Option<Instant>,
    looked: Option<Instant>,
    drives: bool,
    flies: bool,
    /// Since when nobody drives.
    left: Option<Instant>,
    /// Where the vehicle was a while ago.
    mark: Option<(Instant, u64, [f64; 3])>,
    by_the_way: f32,
    speed: f32,
    gear: Option<u8>,
    revs: Option<Revs>,
    /// How much of it is there, from nought to one.
    there: f32,
    shows: Option<Shows>,
    pane: Option<Arc<Pane>>,
}

impl Speedo {
    const DRIVING: Duration = Duration::from_millis(50);
    const OTHERWISE: Duration = Duration::from_millis(400);
    /// Whoever drives on before so long goes on with the same drive.
    const REST: Duration = Duration::from_secs(60);
    const KEEP: Duration = Duration::from_secs(30);
    const NAME: &'static str = "odometer.txt";

    pub(super) fn of(folder: &Path) -> Speedo {
        let file = folder.join(Self::NAME);
        let total = std::fs::read_to_string(&file).ok().and_then(|text| metres(&text)).unwrap_or(0.0);
        Speedo {
            file,
            trip: 0.0,
            total,
            kept: total,
            kept_at: None,
            looked: None,
            drives: false,
            flies: false,
            left: None,
            mark: None,
            by_the_way: 0.0,
            speed: 0.0,
            gear: None,
            revs: None,
            there: 0.0,
            shows: None,
            pane: None,
        }
    }

    /// When it wants to be looked at again.
    pub(super) fn next_wake(&self, now: Instant) -> Option<Instant> {
        crate::settings::speedometer()?;
        let every = if self.drives || self.there > 0.0 { Self::DRIVING } else { Self::OTHERWISE };
        Some(self.looked.map_or(now, |last| last + every))
    }

    pub(super) fn pane(&self) -> Option<Arc<Pane>> {
        self.pane.clone()
    }

    /// Goes on with it, for a picture of this size. Whether it looks any different now.
    pub(super) fn tick(&mut self, now: Instant, picture: [u32; 2]) -> bool {
        let Some(wants) = crate::settings::speedometer() else {
            self.keep(now, true);
            (self.drives, self.there, self.looked, self.shows) = (false, 0.0, None, None);
            return self.pane.take().is_some();
        };
        if self.next_wake(now).is_some_and(|next| now < next) {
            return false;
        }
        self.goes(watch::doing(), now);
        self.paint(wants, picture)
    }

    /// The player does this now.
    fn goes(&mut self, doing: Doing, now: Instant) {
        let passed = self.looked.replace(now).map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
        let seconds = passed.as_secs_f32();
        let drive = if let Doing::Driving(drive) = doing { Some(drive) } else { None };
        let part = (seconds / 0.25).min(1.0);
        self.there = (self.there + if drive.is_some() { part } else { -part }).clamp(0.0, 1.0);
        let began = drive.is_some() && !self.drives;
        self.drives = drive.is_some();
        let Some(drive) = drive else {
            // (Nobody drives in a menu; that is no end of the drive either.)
            if doing == Doing::NotDriving {
                self.left.get_or_insert(now);
            }
            self.mark = None;
            return self.keep(now, true);
        };
        if self.left.take().is_some_and(|left| now.saturating_duration_since(left) >= Self::REST) {
            self.trip = 0.0;
        }
        (self.flies, self.gear) = (drive.flies, drive.gear);
        // (What flies is told by its speed.)
        self.revs = drive.revs.filter(|_| !drive.flies).map(|new| {
            let old = self.revs.filter(|old| !began && old.most == new.most).map_or(new.now, |old| old.now);
            Revs { now: new.now + (old - new.now) * (-seconds / 0.06).exp(), ..new }
        });
        let speed = self.speed_of(&drive, now);
        // It is eased, but not out of what was shown of the drive before.
        self.speed = if began { speed } else { speed + (self.speed - speed) * (-seconds / 0.12).exp() };
        // (What stands trembles a little; and after a long while without a look nobody knows how it went.)
        if speed > 0.3 && passed <= Duration::from_secs(1) {
            let way = f64::from(speed * seconds);
            self.trip += way;
            self.total += way;
        }
        self.keep(now, false);
    }

    /// How fast it is: what it says itself, or what the way it went in the last half a second does.
    fn speed_of(&mut self, drive: &Drive, now: Instant) -> f32 {
        let same = self.mark.filter(|&(_, vehicle, _)| vehicle == drive.vehicle);
        let passed = same.map(|(then, ..)| now.saturating_duration_since(then).as_secs_f32());
        match (same, passed) {
            (Some((.., from)), Some(passed)) if passed >= 0.5 => {
                let way = [0, 1, 2].map(|i| (drive.at[i] - from[i]).powi(2)).iter().sum::<f64>().sqrt() as f32;
                // (Faster than that it was put somewhere else.)
                self.by_the_way = if way / passed < 250.0 { way / passed } else { 0.0 };
                self.mark = Some((now, drive.vehicle, drive.at));
            }
            (Some(_), _) => {}
            _ => (self.by_the_way, self.mark) = (0.0, Some((now, drive.vehicle, drive.at))),
        }
        drive.speed.unwrap_or(self.by_the_way)
    }

    /// Writes the way of all drives down, if it is time.
    fn keep(&mut self, now: Instant, at_once: bool) {
        let due = at_once || self.kept_at.is_none_or(|last| now.saturating_duration_since(last) >= Self::KEEP);
        if !due || self.total - self.kept < 1.0 {
            return;
        }
        (self.kept, self.kept_at) = (self.total, Some(now));
        let new = self.file.with_extension("new");
        if let Err(e) = std::fs::write(&new, format!("metres = {:.0}\n", self.total)).and_then(|()| std::fs::rename(&new, &self.file)) {
            tracing::warn!("speedometer: {} is not written: {e}", Self::NAME);
        }
    }

    fn shown(&self, wants: Speedometer, picture: [u32; 2]) -> Shows {
        let (unit, far, each) = if wants.miles { ("mph", "mi", 1609.344) } else { ("km/h", "km", 1000.0) };
        let speed = f64::from(self.speed) * 3600.0 / each;
        Shows {
            picture,
            corner: wants.corner,
            speed: speed.round() as u32,
            unit,
            gear: self.gear,
            revs: self.revs.map(|revs| [thousands(revs), (revs.most * RED / 100.0).round() as u32]),
            way: format!(
                "{} {far}  ·  {}",
                number(self.trip / each),
                super::words::say("pc.speedometer.total", "total {0}").replace("{0}", &format!("{} {far}", number(self.total / each)))
            ),
            bow: {
                let full = match self.revs {
                    Some(revs) => f64::from(revs.now) / f64::from(thousands(revs) * 1000),
                    None => speed / (EACH[usize::from(wants.miles)][usize::from(self.flies)] * f64::from(PARTS)),
                };
                (full.min(1.0) * 256.0).round() as u32
            },
            there: (self.there * 16.0).round() as u32,
        }
    }

    fn paint(&mut self, wants: Speedometer, picture: [u32; 2]) -> bool {
        if self.there <= 0.0 || picture[0] < 320 || picture[1] < 240 {
            self.shows = None;
            return self.pane.take().is_some();
        }
        let shows = self.shown(wants, picture);
        if self.shows.as_ref() == Some(&shows) {
            return false;
        }
        let em = picture[1] as f32 / 64.0;
        let size = size(picture[1]);
        self.pane = face(&shows, em, size).map(|texels| {
            let size = size.map(|n| n as u32);
            Arc::new(Pane { at: place(shows.corner, picture, size), size, texels })
        });
        self.shows = Some(shows);
        true
    }
}

/// For how many thousand turns there is room on the bow. (Seven thousand and a hair are seven.)
fn thousands(revs: Revs) -> u32 {
    ((revs.most - 25.0) / 1000.0).ceil().clamp(2.0, 50.0) as u32
}

/// What the file says.
fn metres(text: &str) -> Option<f64> {
    let value = text.lines().find_map(|line| line.trim_start_matches('\u{feff}').split_once('=').filter(|(key, _)| key.trim() == "metres"))?.1;
    value.trim().parse().ok().filter(|n: &f64| n.is_finite() && *n >= 0.0)
}

/// A way as it is read: with a tenth as long as it is short, as the player's language writes one.
fn number(way: f64) -> String {
    if way >= 999.95 {
        let all = format!("{way:.0}");
        let (thousands, rest) = all.split_at(all.len() - 3);
        return if thousands.len() > 1 { format!("{thousands} {rest}") } else { all };
    }
    let text = format!("{way:.1}");
    if matches!(larp_core::i18n::language(), "en" | "zh-CN" | "zh-TW") { text } else { text.replace('.', ",") }
}

/// Which strokes each number has: from the lowest bit on the top one, clockwise round to the upper left, and the middle.
const STROKES: [u8; 11] = [0b011_1111, 0b000_0110, 0b101_1011, 0b100_1111, 0b110_0110, 0b110_1101, 0b111_1101, 0b000_0111, 0b111_1111, 0b110_1111, 0b101_0000];
/// The last of them: an r, for the reverse gear.
const REVERSE: usize = 10;

/// How far a place is from the nearest stroke of a number (less than nought: in it), all in the same measure; the number begins at nought and is one
/// `HIGH` high. A stroke is a bar with pointed ends, so that two meet at a slant with a gap between.
fn off(number: usize, [x, y]: [f32; 2]) -> f32 {
    let [half, long, tall] = [THICK / 2.0, WIDE - THICK, (HIGH - THICK) / 2.0];
    let stroke = |i: usize| {
        // (Its middle, and whether it lies.)
        let (middle, lies) = match i {
            0 => ([WIDE / 2.0, half], true),
            1 => ([WIDE - half, half + tall / 2.0], false),
            2 => ([WIDE - half, half + tall * 1.5], false),
            3 => ([WIDE / 2.0, HIGH - half], true),
            4 => ([half, half + tall * 1.5], false),
            5 => ([half, half + tall / 2.0], false),
            _ => ([WIDE / 2.0, HIGH / 2.0], true),
        };
        let [across, along] = if lies { [y - middle[1], x - middle[0]] } else { [x - middle[0], y - middle[1]] }.map(f32::abs);
        let end = (if lies { long } else { tall }) / 2.0 - GAP / std::f32::consts::SQRT_2;
        (across - half).max((across + along - end) / std::f32::consts::SQRT_2)
    };
    (0..7).filter(|i| STROKES[number] >> i & 1 != 0).map(stroke).fold(f32::MAX, f32::min)
}

/// How far a place is from the bow's line, and how far along it: from nought at its left end to one at the right.
fn along([x, y]: [f32; 2]) -> [f32; 2] {
    let [x, y] = [x - ROUND[0], ROUND[1] - y];
    [x.hypot(y) - FAR, (x.atan2(y) / SIDE + 1.0) / 2.0]
}

/// How much light there is at each texel: of the numbers, the words and the marks passed, of the bow as far as it is lit, and of what is out.
fn light(shows: &Shows, em: f32, [wide, high]: [usize; 2]) -> Option<Vec<[f32; 3]>> {
    let mut canvas = Canvas::with_letters([wide, high], LETTERS).ok()?;
    canvas.texels().fill(0);
    let how = How::of([255; 3]);
    let half = (2.0 * STEP + WIDE) / 2.0;
    canvas.words([(MIDDLE + half + 0.28) * em, (STANDS - 1.0) * em], [SIZE[0] * em, (STANDS + 0.12) * em], shows.unit, 0.86 * em, &how.bold());
    let way = if shows.gear.is_some() { WAY } else { WAY - 1.45 };
    canvas.words([0.0, (way - 0.9) * em], [SIZE[0] * em, (way + 0.2) * em], &shows.way, 0.84 * em, &how.at(Side::Middle));
    // (A mark for each half thousand while there is room, and a longer one for each whole.)
    let [parts, longer] = shows.revs.map_or([PARTS, LONGER], |[most, _]| if most <= 10 { [most * 2, 2] } else { [most, 5] });
    if let Some([most, _]) = shows.revs {
        for thousand in (0..=most).step_by(if most <= 5 { 1 } else if most <= 10 { 2 } else { most.div_ceil(20) as usize * 5 }) {
            let (sin, cos) = ((thousand as f32 * 2.0 / most as f32 - 1.0) * SIDE).sin_cos();
            let [x, y] = [ROUND[0] + sin * (FAR - THOUSANDS), ROUND[1] - cos * (FAR - THOUSANDS)];
            canvas.words([(x - 1.0) * em, (y - 0.5) * em], [(x + 1.0) * em, (y + 0.5) * em], &thousand.to_string(), 0.74 * em, &how.at(Side::Middle));
        }
    }
    let words = canvas.texels();
    // (The numbers, as many as there are, in the middle.)
    let speed = shows.speed.min(999);
    let count = 1 + u32::from(speed > 9) + u32::from(speed > 99);
    let begins = MIDDLE - ((count - 1) as f32 * STEP + WIDE) / 2.0 - LEANS * HIGH / 2.0;
    let full = shows.bow as f32 / 256.0;
    let covers = |off: f32| (0.5 - off * em).clamp(0.0, 1.0);
    let texel = |i: usize| {
        let [x, y] = [(i % wide) as f32 + 0.5, (i / wide) as f32 + 0.5].map(|n| n / em);
        let mut bright = (words[i] & 255) as f32 / 255.0 * if y > STANDS + 0.5 { QUIET } else { BRIGHT };
        // Upright, this place would be here.
        let place = [x + (y - STANDS) * LEANS - begins, y - (STANDS - HIGH)];
        let cell = ((place[0] + (STEP - WIDE) / 2.0) / STEP).floor();
        if (0.0..count as f32).contains(&cell) && (-0.1..HIGH + 0.1).contains(&place[1]) {
            let number = speed / 10u32.pow(count - 1 - cell as u32) % 10;
            bright = bright.max(covers(off(number as usize, [place[0] - cell * STEP, place[1]])) * BRIGHT);
        }
        if let Some(gear) = shows.gear.filter(|_| (x - MIDDLE).abs() < 1.5 && (y - (GEAR - SMALL * HIGH / 2.0)).abs() < 1.0) {
            let place = [x + (y - GEAR) * LEANS - (MIDDLE - SMALL * (WIDE + LEANS * HIGH) / 2.0), y - (GEAR - SMALL * HIGH)];
            bright = bright.max(covers(off(if gear == 0 { REVERSE } else { usize::from(gear.min(9)) }, place.map(|n| n / SMALL)) * SMALL) * BRIGHT);
        }
        // (Most of the room is far from the bow, and that is soon told.)
        let from = (x - ROUND[0]).powi(2) + (y - ROUND[1]).powi(2);
        if !((FAR - 1.2).powi(2)..(FAR + 0.3).powi(2)).contains(&from) {
            return [bright, 0.0, 0.0];
        }
        let [far, part] = along([x, y]);
        // (Its ends are round.)
        let line = |to: f32| {
            let past = (part - to).max(-part).max(0.0) * 2.0 * SIDE * FAR;
            covers(far.hypot(past) - THIN / 2.0)
        };
        let mark = (part * parts as f32).round().clamp(0.0, parts as f32);
        let long = MARKS[usize::from(mark as u32 % longer == 0)];
        let beside = (part - mark / parts as f32) * 2.0 * SIDE * (FAR + far);
        let mark_covers = covers(beside.abs() - MARK / 2.0) * covers((far + UNDER + long / 2.0).abs() - long / 2.0);
        let passed = mark / parts as f32 <= full + 0.002;
        bright = bright.max(if passed { mark_covers * QUIET } else { 0.0 });
        [bright, if full > 0.0 { line(full) } else { 0.0 }, line(1.0).max(mark_covers) * OUT]
    };
    Some((0..wide * high).map(texel).collect())
}

/// The same light spread out softly, as far as `reach` texels.
fn spread(light: &[f32], [wide, high]: [usize; 2], reach: usize) -> Vec<f32> {
    let (mut from, mut to) = (light.to_vec(), vec![0.0; light.len()]);
    // (The mean of a row's neighbours, then of a column's, twice.)
    for (step, count, next, rows) in [(1, wide, wide, high), (wide, high, 1, wide)].repeat(2) {
        for row in 0..rows {
            let at = |i: usize| row * next + i * step;
            let mut sum: f32 = (0..reach.min(count)).map(|i| from[at(i)]).sum();
            for i in 0..count {
                sum += if i + reach < count { from[at(i + reach)] } else { 0.0 };
                to[at(i)] = sum / (2 * reach + 1) as f32;
                sum -= if i >= reach { from[at(i - reach)] } else { 0.0 };
            }
        }
        std::mem::swap(&mut from, &mut to);
    }
    from
}

/// The colour of what is lit at a place of the bow, and of what is out.
fn tint(shows: &Shows, at: [f32; 2]) -> [Colour; 2] {
    let part = along(at)[1].clamp(0.0, 1.0);
    match shows.revs {
        Some([most, red]) if part * most as f32 * 10.0 > red as f32 => [TOO_MANY; 2],
        _ => [between(ACCENT, LAST, part), [255; 3]],
    }
}

/// All of it.
fn face(shows: &Shows, em: f32, size: [usize; 2]) -> Option<Vec<u32>> {
    let light = light(shows, em, size)?;
    let shines: Vec<f32> = light.iter().map(|[bright, bow, out]| bright.max(*bow).max(*out)).collect();
    let shadow = spread(&shines, size, ((REACHES * em / 2.0) as usize).max(1));
    let mut texels = vec![0; light.len()];
    let there = shows.there as f32 / 16.0;
    each(&mut texels, size[0], |[x, y], _| {
        let i = y as usize * size[0] + x as usize;
        let [bright, bow, out] = light[i];
        if bright.max(bow).max(out).max(shadow[i]) <= 0.0 {
            return 0;
        }
        let [lit, dull] = if bow.max(out) > 0.0 { tint(shows, [x / em, y / em]) } else { [[255; 3]; 2] };
        let ground = over(over(0, [8, 8, 16], (shadow[i] * 1.9).min(1.0) * DARK), dull, if dull == TOO_MANY { out * 1.7 } else { out });
        faded(over(over(ground, lit, bow), [255; 3], bright), there)
    });
    Some(texels)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("speedo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    const WANTS: Speedometer = Speedometer { miles: false, corner: [true, true] };
    const CAR: Drive = Drive { vehicle: 7, flies: false, speed: Some(20.0), gear: None, revs: None, at: [0.0; 3] };

    #[test]
    fn a_drive_has_its_way_and_all_have_theirs() {
        let folder = folder("way");
        let mut s = Speedo::of(&folder);
        let mut now = Instant::now();
        let mut goes = |s: &mut Speedo, doing, ms: u64, times| {
            for _ in 0..times {
                now += Duration::from_millis(ms);
                s.goes(doing, now);
            }
        };
        goes(&mut s, Doing::NotDriving, 400, 3);
        assert_eq!((s.there, s.trip), (0.0, 0.0));
        goes(&mut s, Doing::Driving(CAR), 50, 1001);
        assert!((s.trip - 1000.0).abs() < 25.0 && s.there == 1.0 && s.speed == 20.0, "{} {}", s.trip, s.speed);
        // The pause is no end of it, and neither is a short walk; a long one is.
        let trip = s.trip;
        goes(&mut s, Doing::Away, 400, 500);
        goes(&mut s, Doing::Driving(CAR), 50, 1);
        assert!(s.trip >= trip && s.trip < trip + 25.0);
        goes(&mut s, Doing::NotDriving, 400, 100);
        goes(&mut s, Doing::Driving(CAR), 50, 1);
        assert!(s.trip >= trip);
        goes(&mut s, Doing::NotDriving, 400, 151);
        assert_eq!(s.there, 0.0);
        goes(&mut s, Doing::Driving(CAR), 50, 2);
        assert!(s.trip < 25.0 && s.total > 1000.0);
        // Another game goes on with what all have.
        goes(&mut s, Doing::NotDriving, 50, 1);
        assert_eq!(Speedo::of(&folder).total, s.total.round());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn one_that_says_no_speed_has_that_of_its_way() {
        let mut s = Speedo::of(Path::new("there is no such folder"));
        let begins = Instant::now();
        let at = |s: &mut Speedo, ms: u64, x: f64| s.speed_of(&Drive { speed: None, at: [x, 0.0, 0.0], ..CAR }, begins + Duration::from_millis(ms));
        assert_eq!([at(&mut s, 0, 0.0), at(&mut s, 250, 5.0)], [0.0; 2]);
        assert!((at(&mut s, 500, 10.0) - 20.0).abs() < 0.01 && (at(&mut s, 700, 11.0) - 20.0).abs() < 0.01);
        assert_eq!(at(&mut s, 1000, 5000.0), 0.0, "it was put there");
        assert_eq!(s.speed_of(&CAR, begins), 20.0);
    }

    #[test]
    fn numbers_and_the_file_are_read_as_they_are_written() {
        assert_eq!((metres("metres = 1234\n"), metres("\u{feff}metres=5"), metres("metres = -1"), metres("x")), (Some(1234.0), Some(5.0), None, None));
        let point = number(0.04).replace("0", "");
        assert_eq!([number(12.34), number(999.9), number(1234.4), number(12345.6)], [format!("12{point}3"), format!("999{point}9"), "1234".into(), "12 346".into()]);
    }

    #[test]
    fn numbers_are_made_of_seven_strokes() {
        assert_eq!(STROKES.map(u8::count_ones), [6, 2, 5, 5, 4, 5, 6, 3, 7, 6, 2]);
        let middle = [WIDE / 2.0, HIGH / 2.0];
        assert!(off(8, middle) < 0.0 && off(0, middle) > 0.0 && off(1, [WIDE - THICK / 2.0, HIGH / 4.0]) < 0.0 && off(1, [THICK / 2.0, HIGH / 4.0]) > 0.0);
        // Two that meet leave a gap.
        assert!(off(8, [THICK / 2.0, THICK / 2.0]) > 0.0);
    }

    #[test]
    fn light_spreads_and_none_is_lost() {
        let mut light = vec![0.0; 21 * 15];
        light[7 * 21 + 10] = 1.0;
        let soft = spread(&light, [21, 15], 2);
        assert!((soft.iter().sum::<f32>() - 1.0).abs() < 1e-4 && soft[7 * 21 + 10] < 0.2 && soft[0].abs() < 1e-6);
        assert!((soft[7 * 21 + 8] - soft[7 * 21 + 12]).abs() < 1e-5 && (soft[5 * 21 + 10] - soft[7 * 21 + 8]).abs() < 1e-5);
    }

    /// What the game's interface can show, by the plan of it in the game's settings (left, top, right, bottom; parts of the picture).
    const PLAN: [[f32; 4]; 14] = [
        [0.016, 0.028, 0.105, 0.116],
        [0.348, 0.025, 0.652, 0.050],
        [0.379, 0.102, 0.622, 0.227],
        [0.858, 0.025, 0.986, 0.235],
        [0.016, 0.262, 0.250, 0.379],
        [0.783, 0.287, 0.985, 0.380],
        [0.839, 0.410, 0.988, 0.508],
        [0.016, 0.568, 0.175, 0.677],
        [0.016, 0.688, 0.175, 0.728],
        [0.016, 0.738, 0.175, 0.806],
        [0.016, 0.815, 0.175, 0.975],
        [0.424, 0.857, 0.576, 0.900],
        [0.777, 0.709, 0.985, 0.912],
        [0.868, 0.935, 0.985, 0.975],
    ];

    #[test]
    fn it_covers_nothing_of_the_games_own() {
        for picture in [[1280, 720], [1920, 1080], [2560, 1440], [3840, 2160]] {
            let size = SIZE.map(|n| (n * picture[1] as f32 / 64.0).round() as u32);
            for corner in [[false, true], [false, false], [true, true], [true, false]] {
                let at = place(corner, picture, size);
                let [from, to] = [at, [at[0] + size[0], at[1] + size[1]]].map(|p| [p[0] as f32 / picture[0] as f32, p[1] as f32 / picture[1] as f32]);
                assert!(to[0] <= 1.0 && to[1] <= 1.0);
                for [left, top, right, bottom] in PLAN {
                    assert!(to[0] <= left || from[0] >= right || to[1] <= top || from[1] >= bottom, "{corner:?} {picture:?}: {from:?} {to:?} over {left} {top}");
                }
            }
        }
        // The map is in the middle's left of a wide picture.
        assert_eq!(place([false, true], [3440, 1440], [275, 137])[0], 463 + 440);
    }

    #[test]
    fn it_is_painted_into_its_corner_and_only_when_it_changes() {
        let mut s = Speedo::of(Path::new("there is no such folder"));
        assert!(!s.paint(WANTS, [2560, 1440]) && s.pane().is_none());
        (s.there, s.speed, s.trip, s.total) = (1.0, 27.7, 12_400.0, 1_284_000.0);
        assert!(s.paint(WANTS, [2560, 1440]) && !s.paint(WANTS, [2560, 1440]));
        let pane = s.pane().unwrap();
        let [w, h] = pane.size.map(|n| n as usize);
        assert_eq!((pane.texels.len(), pane.at), (w * h, [2560 - w as u32 - 35, 1000 - h as u32]));
        assert_eq!((pane.texels[0], pane.texels[w * h - 1]), (0, 0), "there is nothing behind it");
        // The colours are multiplied by how much is there.
        assert!(pane.texels.iter().all(|t| [0, 8, 16].iter().all(|shift| t >> shift & 255 <= t >> 24)));
        assert!(pane.texels.iter().filter(|&&t| t >> 16 & 255 > 230).count() > 100, "there are bright letters");
        s.speed = 40.0;
        assert!(s.paint(Speedometer { miles: true, corner: [false, false] }, [2560, 1440]) && s.pane().unwrap().at == [295, 40]);
        assert_eq!(s.shows.as_ref().map(|s| (s.speed, s.unit)), Some((89, "mph")));
        assert!(s.paint(Speedometer { miles: false, corner: [false, true] }, [2560, 1440]) && s.pane().unwrap().at == [463, 1411 - h as u32], "beside the map");
        // The bow is the engine's where there is one, with room up to the next thousand.
        (s.gear, s.revs) = (Some(0), Some(Revs { now: 3600.0, most: 7200.0 }));
        assert!(s.paint(WANTS, [2560, 1440]));
        assert_eq!(s.shows.as_ref().map(|s| (s.gear, s.revs, s.bow)), Some((Some(0), Some([8, 65]), 115)));
        assert_eq!([6999.0, 7000.01, 7200.0, 13_500.0].map(|most| thousands(Revs { now: 0.0, most })), [7, 7, 8, 14]);
        s.there = 0.0;
        assert!(s.paint(WANTS, [2560, 1440]) && s.pane().is_none());
    }

    #[test]
    #[ignore = "says how long the words take"]
    fn what_the_words_cost() {
        let began = Instant::now();
        for _ in 0..200 {
            let mut canvas = Canvas::with_letters([275, 221], LETTERS).unwrap();
            canvas.texels().fill(0);
            let how = How::of([255; 3]);
            canvas.words([200.0, 100.0], [275.0, 140.0], "km/h", 19.0, &how.bold());
            canvas.words([0.0, 180.0], [275.0, 210.0], "12,4 km  ·  total 1284 km", 19.0, &how);
            (0..5).for_each(|n| canvas.words([20.0 * n as f32, 50.0], [20.0 * n as f32 + 40.0, 80.0], "4", 17.0, &how));
        }
        println!("words {:?} each", began.elapsed() / 200);
    }

    /// `SPEEDO_PICTURE=<file>`: writes what it looks like (raw blue, green, red, alpha), to be looked at.
    #[test]
    #[ignore = "writes a picture"]
    fn a_picture_of_it() {
        let mut s = Speedo::of(Path::new("there is no such folder"));
        (s.there, s.speed, s.trip, s.total) = (1.0, std::env::var("SPEEDO_SPEED").map_or(36.4, |v| v.parse().unwrap()), 12_400.0, 1_284_000.0);
        s.revs = std::env::var("SPEEDO_REVS").ok().and_then(|revs| Some(Revs { now: revs.parse().ok()?, most: std::env::var("SPEEDO_MOST").map_or(7200.0, |most| most.parse().unwrap()) }));
        s.gear = std::env::var("SPEEDO_GEAR").ok().and_then(|gear| gear.parse().ok());
        s.paint(Speedometer { miles: false, corner: [false, true] }, [2560, 1440]);
        let pane = s.pane().unwrap();
        let bytes: Vec<u8> = pane.texels.iter().flat_map(|t| t.to_le_bytes()).collect();
        std::fs::write(format!("{}-{}x{}.bgra", std::env::var("SPEEDO_PICTURE").unwrap(), pane.size[0], pane.size[1]), bytes).unwrap();
    }
}
