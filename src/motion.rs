use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, ContentMask, Div, ElementId, IntoElement,
    ParentElement, PathBuilder, Pixels, Point, Rgba, SharedString, Styled, TransformationMatrix,
    Window, canvas, div, point, px, size,
};

use crate::colors::{EmptyStateColors, mix};
use crate::illustrations::Illustration;

const CLOCK: f32 = 3_600_000.;
const BLEND: f32 = 260.;
const SETTLE: f32 = 180.;
const UNSEEN: f32 = 0.003;

/// The looping motion of an illustration, set with [`EmptyState::looping`](crate::EmptyState::looping).
///
/// Records, Projects, Organizations and FileSources move differently per variant. The other illustrations have one loop and play it for every variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IllustrationLoop {
    /// The layers rise and settle one after another.
    #[default]
    Float,
    /// The layers slide apart and back.
    Spread,
    /// The layers fade one after another.
    Pulse,
}

/// When the loop of an illustration plays, set with [`EmptyState::play`](crate::EmptyState::play).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IllustrationPlay {
    /// The loop plays for as long as the illustration is shown.
    #[default]
    Always,
    /// The loop plays while the pointer is over the empty state and finishes its round when the
    /// pointer leaves, so the illustration always comes to rest in its own drawing.
    Hover,
    /// The loop plays one round and the illustration rests.
    Once,
}

pub(crate) enum Ease {
    Linear,
    Bezier(f32, f32, f32, f32),
    Steps(u32, bool),
}

pub(crate) struct Key {
    pub at: f32,
    pub ease: Ease,
    pub value: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Local {
    pub translate: [f32; 2],
    pub scale: [f32; 2],
    pub rotate: f32,
    pub skew: f32,
    pub opacity: f32,
    pub dash: f32,
}

pub(crate) const REST: Local = Local {
    translate: [0., 0.],
    scale: [1., 1.],
    rotate: 0.,
    skew: 0.,
    opacity: 1.,
    dash: 0.,
};

pub(crate) struct Track {
    pub duration: f32,
    pub delay: f32,
    pub alternate: bool,
    pub ease: Ease,
    pub space: [f32; 6],
    pub rest: Local,
    pub translate: &'static [Key],
    pub scale: &'static [Key],
    pub rotate: &'static [Key],
    pub skew: &'static [Key],
    pub opacity: &'static [Key],
    pub dash: &'static [Key],
}

pub(crate) const TRACK: Track = Track {
    duration: 1000.,
    delay: 0.,
    alternate: false,
    ease: Ease::Linear,
    space: [1., 0., 0., 1., 0., 0.],
    rest: REST,
    translate: &[],
    scale: &[],
    rotate: &[],
    skew: &[],
    opacity: &[],
    dash: &[],
};

pub(crate) struct Line {
    pub width: f32,
    pub alpha: f32,
    pub round: bool,
    pub steady: bool,
    pub dash: &'static [f32],
    pub points: &'static [[f32; 3]],
}

pub(crate) struct Fill {
    pub alpha: f32,
    pub points: &'static [[f32; 2]],
}

pub(crate) enum Art {
    Svg(&'static str),
    Line(Line),
    Fill(Fill),
}

pub(crate) struct Mask {
    level: u8,
    tint: bool,
    tracks: &'static [usize],
    area: Option<[f32; 4]>,
    clip: Option<[f32; 4]>,
    cut: &'static [[f32; 2]],
    art: Art,
}

impl Mask {
    const fn new(level: u8, tracks: &'static [usize], art: Art) -> Self {
        Self {
            level,
            tint: false,
            tracks,
            area: None,
            clip: None,
            cut: &[],
            art,
        }
    }

    pub(crate) const fn svg(level: u8, tracks: &'static [usize], svg: &'static str) -> Self {
        Self::new(level, tracks, Art::Svg(svg))
    }

    pub(crate) const fn line(level: u8, tracks: &'static [usize], line: Line) -> Self {
        Self::new(level, tracks, Art::Line(line))
    }

    pub(crate) const fn fill(level: u8, tracks: &'static [usize], fill: Fill) -> Self {
        Self::new(level, tracks, Art::Fill(fill))
    }

    pub(crate) const fn tint(mut self) -> Self {
        self.tint = true;
        self
    }

    pub(crate) const fn area(mut self, area: [f32; 4]) -> Self {
        self.area = Some(area);
        self
    }

    pub(crate) const fn clip(mut self, clip: [f32; 4]) -> Self {
        self.clip = Some(clip);
        self
    }

    pub(crate) const fn cut(mut self, corners: &'static [[f32; 2]]) -> Self {
        self.cut = corners;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Accent {
    Last,
    Track(usize),
    Moving,
    Tint,
}

pub(crate) struct Motion {
    pub view: [f32; 4],
    pub round: Option<f32>,
    pub accent: Accent,
    pub tracks: &'static [Track],
    pub masks: &'static [Mask],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Affine([f32; 6]);

impl Affine {
    const UNIT: Self = Self([1., 0., 0., 1., 0., 0.]);

    fn then(self, inner: Self) -> Self {
        let ([a, b, c, d, e, f], [g, h, i, j, k, l]) = (self.0, inner.0);
        Self([
            a * g + c * h,
            b * g + d * h,
            a * i + c * j,
            b * i + d * j,
            a * k + c * l + e,
            b * k + d * l + f,
        ])
    }

    fn inverse(self) -> Self {
        let [a, b, c, d, e, f] = self.0;
        let area = a * d - b * c;
        let [a, b, c, d] = [d / area, -b / area, -c / area, a / area];
        Self([a, b, c, d, -(a * e + c * f), -(b * e + d * f)])
    }

    fn apply(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [a, b, c, d, e, f] = self.0;
        [a * x + c * y + e, b * x + d * y + f]
    }

    fn stretch(self) -> f32 {
        let [a, b, c, d, ..] = self.0;
        (a * d - b * c).abs().sqrt()
    }
}

impl From<Local> for Affine {
    fn from(local: Local) -> Self {
        let (sin, cos) = local.rotate.to_radians().sin_cos();
        let ([x, y], [w, h]) = (local.translate, local.scale);
        let slope = local.skew.to_radians().tan();
        Self([cos * w, sin * w, -sin * h, cos * h, x, y]).then(Self([1., slope, 0., 1., 0., 0.]))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    matrix: Affine,
    opacity: f32,
    dash: f32,
}

fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let at = |a: f32, b: f32, t: f32| {
        3. * (1. - t).powi(2) * t * a + 3. * (1. - t) * t.powi(2) * b + t.powi(3)
    };
    let (mut low, mut high) = (0., 1.);
    for _ in 0..16 {
        let mid = (low + high) / 2.;
        if at(x1, x2, mid) < x {
            low = mid;
        } else {
            high = mid;
        }
    }
    at(y1, y2, (low + high) / 2.)
}

impl Ease {
    fn apply(&self, t: f32) -> f32 {
        match *self {
            Self::Linear => t,
            Self::Bezier(x1, y1, x2, y2) => bezier(x1, y1, x2, y2, t),
            Self::Steps(count, start) => {
                let count = count as f32;
                let step = if start {
                    (t * count).floor() + 1.
                } else {
                    (t * count).floor()
                };
                (step / count).min(1.)
            }
        }
    }
}

fn sample(keys: &[Key], progress: f32) -> Option<[f32; 2]> {
    let next = keys.iter().position(|key| key.at > progress);
    let (from, to) = match next {
        Some(0) => return keys.first().map(|key| key.value),
        Some(index) => (&keys[index - 1], &keys[index]),
        None => return keys.last().map(|key| key.value),
    };
    let t = from.ease.apply((progress - from.at) / (to.at - from.at));
    Some([
        from.value[0] + (to.value[0] - from.value[0]) * t,
        from.value[1] + (to.value[1] - from.value[1]) * t,
    ])
}

#[derive(Clone, Copy)]
enum Clock {
    Still,
    Free,
    Rounds(f32),
    Blend(Option<f32>),
    Settle(f32),
}

impl Clock {
    fn weight(self, time: f32) -> f32 {
        let t = match self {
            Self::Still => return 0.,
            Self::Free | Self::Rounds(_) => return 1.,
            Self::Blend(None) => time / BLEND,
            Self::Blend(Some(end)) => time.min(end - time) / BLEND,
            Self::Settle(since) => 1. - since / SETTLE,
        }
        .clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
}

fn progress(track: &Track, time: f32, clock: Clock) -> f32 {
    let t = match clock {
        Clock::Rounds(round) => {
            ((time.rem_euclid(round) - track.delay) / track.duration).clamp(0., 1.)
        }
        _ => {
            let turns = ((time - track.delay) / track.duration).max(0.);
            if track.alternate && turns as u32 % 2 == 1 {
                1. - turns.fract()
            } else {
                turns.fract()
            }
        }
    };
    track.ease.apply(t)
}

fn round(motion: &Motion) -> f32 {
    motion.round.unwrap_or_else(|| {
        motion
            .tracks
            .iter()
            .map(|track| track.delay + track.duration)
            .fold(0., f32::max)
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Marked {
    Track(usize),
    Moving,
    Tint,
}

fn marked(motion: &Motion) -> Option<Marked> {
    match motion.accent {
        Accent::Track(track) => Some(Marked::Track(track)),
        Accent::Moving => Some(Marked::Moving),
        Accent::Tint => Some(Marked::Tint),
        Accent::Last => motion
            .masks
            .iter()
            .flat_map(|mask| mask.tracks.iter().copied())
            .max()
            .map(Marked::Track),
    }
}

fn local(track: &Track, time: f32, clock: Clock) -> Local {
    let weight = clock.weight(time);
    if weight == 0. {
        return track.rest;
    }
    let progress = progress(track, time, clock);
    let rest = track.rest;
    let blend = |keys: &[Key], rest: [f32; 2]| match sample(keys, progress) {
        Some(value) => [
            rest[0] + (value[0] - rest[0]) * weight,
            rest[1] + (value[1] - rest[1]) * weight,
        ],
        None => rest,
    };
    Local {
        translate: blend(track.translate, rest.translate),
        scale: blend(track.scale, rest.scale),
        rotate: blend(track.rotate, [rest.rotate, 0.])[0],
        skew: blend(track.skew, [rest.skew, 0.])[0],
        opacity: blend(track.opacity, [rest.opacity, 0.])[0],
        dash: blend(track.dash, [rest.dash, 0.])[0],
    }
}

fn pose(motion: &Motion, mask: &Mask, time: f32, clock: Clock) -> Pose {
    let mut pose = Pose {
        matrix: Affine::UNIT,
        opacity: 1.,
        dash: 0.,
    };
    for track in mask.tracks.iter().map(|&index| &motion.tracks[index]) {
        let local = local(track, time, clock);
        let space = Affine(track.space);
        pose.matrix = pose
            .matrix
            .then(space)
            .then(local.into())
            .then(space.inverse());
        pose.opacity *= local.opacity;
        pose.dash += local.dash;
    }
    pose
}

#[derive(Clone, Copy)]
pub(crate) struct Pace {
    pub scale: f32,
    pub speed: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Playback {
    Still,
    Free,
    Once,
    Rounds { play: u32, stop: Option<Duration> },
}

pub(crate) fn round_time(
    illustration: Illustration,
    kind: IllustrationLoop,
    speed: f32,
) -> Duration {
    Duration::from_secs_f32(round(illustration.motion(kind)) / speed / 1000.)
}

type Elapsed = Rc<dyn Fn() -> Duration>;

#[derive(Default)]
pub(crate) struct Hover {
    play: u32,
    elapsed: Option<Elapsed>,
    stop: Option<Duration>,
}

impl Hover {
    fn playing(&self) -> bool {
        match (&self.elapsed, self.stop) {
            (Some(_), None) => true,
            (Some(elapsed), Some(stop)) => elapsed() < stop,
            (None, _) => false,
        }
    }

    pub(crate) fn enter(&mut self, cx: &App) {
        if !self.playing() {
            self.play += 1;
            self.elapsed = Some(stopwatch(cx));
        }
        self.stop = None;
    }

    pub(crate) fn leave(&mut self, round: Duration) {
        let Some(elapsed) = self.elapsed.as_ref().filter(|_| self.stop.is_none()) else {
            return;
        };
        self.stop = Some(rest_after(elapsed(), round));
    }

    pub(crate) fn looped_for(&self) -> f32 {
        match &self.elapsed {
            Some(elapsed) if self.playing() => millis(elapsed),
            _ => 0.,
        }
    }

    pub(crate) fn playback(&self) -> Playback {
        match self.elapsed {
            Some(_) => Playback::Rounds {
                play: self.play,
                stop: self.stop,
            },
            None => Playback::Still,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Subject {
    pub illustration: Illustration,
    pub kind: IllustrationLoop,
    pub play: IllustrationPlay,
    pub speed: f32,
}

pub(crate) struct Presses {
    play: u32,
    start: Elapsed,
    pressed: Option<(Elapsed, f32)>,
}

fn stopwatch(cx: &App) -> Elapsed {
    let executor = cx.background_executor().clone();
    let start = executor.now();
    Rc::new(move || executor.now().duration_since(start))
}

fn millis(elapsed: &Elapsed) -> f32 {
    elapsed().as_secs_f32() * 1000.
}

fn response_span(response: &Motion, speed: f32) -> f32 {
    SETTLE + round(response) / speed
}

impl Presses {
    pub(crate) fn new(cx: &App) -> Self {
        Self {
            play: 0,
            start: stopwatch(cx),
            pressed: None,
        }
    }

    fn responding(&self, response: &Motion, speed: f32) -> Option<(Elapsed, f32)> {
        self.pressed
            .clone()
            .filter(|(elapsed, _)| millis(elapsed) < response_span(response, speed))
    }

    pub(crate) fn press(&mut self, subject: &Subject, hovered: f32, cx: &App) {
        let Some(response) = subject.illustration.response() else {
            return;
        };
        let speed = subject.speed;
        if self.responding(response, speed).is_some() {
            return;
        }
        let since = match &self.pressed {
            Some((elapsed, _)) => millis(elapsed) - response_span(response, speed),
            None => millis(&self.start),
        };
        let looped = round(subject.illustration.motion(subject.kind)) / speed;
        let at = match subject.play {
            IllustrationPlay::Always => since,
            IllustrationPlay::Hover => hovered,
            IllustrationPlay::Once if self.play == 0 && since < looped => since,
            IllustrationPlay::Once => 0.,
        };
        self.play += 1;
        self.pressed = Some((stopwatch(cx), at * speed));
    }
}

fn rest_after(elapsed: Duration, round: Duration) -> Duration {
    let rounds = (elapsed.as_secs_f32() / round.as_secs_f32()).ceil().max(1.);
    round.mul_f32(rounds)
}

fn endless() -> Animation {
    Animation::new(Duration::from_millis(CLOCK as u64)).repeat()
}

fn animation(motion: &Motion, playback: Playback, pace: Pace) -> Option<(Animation, f32, Clock)> {
    let round = round(motion);
    let rounds = |end: Option<f32>| match motion.round {
        Some(_) => Clock::Blend(end.map(|end| end * pace.speed)),
        None => Clock::Rounds(round),
    };
    match playback {
        Playback::Still => None,
        Playback::Free => Some((endless(), CLOCK, Clock::Free)),
        Playback::Once => {
            let span = round / pace.speed;
            Some((
                Animation::new(Duration::from_secs_f32(span / 1000.)),
                span,
                rounds(Some(span)),
            ))
        }
        Playback::Rounds { stop: None, .. } => Some((endless(), CLOCK, rounds(None))),
        Playback::Rounds {
            stop: Some(stop), ..
        } => {
            let span = stop.as_secs_f32() * 1000.;
            Some((Animation::new(stop), span, rounds(Some(span))))
        }
    }
}

fn shade(colors: &EmptyStateColors, mask: &Mask, rule: Option<Marked>) -> Rgba {
    let marked = match rule {
        Some(Marked::Track(track)) => mask.tracks.contains(&track),
        Some(Marked::Moving) => !mask.tracks.is_empty(),
        Some(Marked::Tint) | None => false,
    };
    let ink = match colors.accent {
        _ if mask.tint => colors.signal(),
        Some(accent) if marked => accent,
        _ => colors.foreground,
    };
    mix(ink, colors.surface, f32::from(mask.level) / 255.)
}

fn name(svg: &'static str) -> SharedString {
    thread_local! {
        static NAMES: RefCell<HashMap<(usize, usize), SharedString>> = RefCell::default();
    }
    NAMES.with_borrow_mut(|names| {
        names
            .entry((svg.as_ptr() as usize, svg.len()))
            .or_insert_with(|| {
                let mut hasher = DefaultHasher::new();
                svg.hash(&mut hasher);
                format!("gpui-empty-states/{:x}", hasher.finish()).into()
            })
            .clone()
    })
}

#[derive(Clone, Copy)]
struct Stage {
    bounds: Bounds<Pixels>,
    unit: f32,
    view: [f32; 4],
}

impl Stage {
    fn place(&self, [x, y]: [f32; 2]) -> Point<Pixels> {
        self.bounds.origin
            + point(
                px((x - self.view[0]) * self.unit),
                px((y - self.view[1]) * self.unit),
            )
    }

    fn device(&self, matrix: Affine, scale: f32) -> Affine {
        let zero = self.place([0., 0.]);
        let unit = self.unit * scale;
        let space = Affine([
            unit,
            0.,
            0.,
            unit,
            f32::from(zero.x) * scale,
            f32::from(zero.y) * scale,
        ]);
        space.then(matrix).then(space.inverse())
    }

    fn tile(&self, area: [f32; 4], scale: f32) -> (Bounds<Pixels>, Affine) {
        let [x, y, w, h] = area;
        let corner = self.place([x, y]);
        let (left, top) = (f32::from(corner.x) * scale, f32::from(corner.y) * scale);
        let width = (w * self.unit * scale).ceil().max(1.);
        let height = width * h / w;
        let grow = w * self.unit * scale / width;
        let bounds = Bounds::new(
            point(px(left.floor() / scale), px(top.floor() / scale)),
            size(px(width / scale), px(height / scale)),
        );
        let fit = Affine([
            grow,
            0.,
            0.,
            grow,
            left - left.floor() * grow,
            top - top.floor() * grow,
        ]);
        (bounds, fit)
    }
}

fn dashes(line: &Line, shift: f32) -> Vec<[f32; 2]> {
    let period = line.dash.iter().sum::<f32>();
    if period <= 0. {
        return vec![[0., 1.]];
    }
    let mut at = -shift.rem_euclid(period);
    let mut seen = Vec::new();
    for (index, length) in line.dash.iter().cycle().enumerate() {
        if at >= 1. {
            break;
        }
        let (from, to) = (at.max(0.), (at + length).min(1.));
        if index % 2 == 0 && to - from > 0.0005 {
            seen.push([from, to]);
        }
        at += length;
    }
    seen
}

fn cut(points: &[[f32; 3]], [from, to]: [f32; 2]) -> Vec<[f32; 2]> {
    let at = |t: f32| {
        let next = points
            .iter()
            .position(|point| point[0] >= t)
            .unwrap_or(points.len() - 1)
            .max(1);
        let ([t0, x0, y0], [t1, x1, y1]) = (points[next - 1], points[next]);
        let part = ((t - t0) / (t1 - t0)).clamp(0., 1.);
        [x0 + (x1 - x0) * part, y0 + (y1 - y0) * part]
    };
    let inside = points
        .iter()
        .filter(|point| point[0] > from && point[0] < to)
        .map(|&[_, x, y]| [x, y]);
    std::iter::once(at(from))
        .chain(inside)
        .chain(std::iter::once(at(to)))
        .collect()
}

fn inward(corners: &[[f32; 2]]) -> f32 {
    let area = (0..corners.len())
        .map(|index| {
            let ([ax, ay], [bx, by]) = (corners[index], corners[(index + 1) % corners.len()]);
            ax * by - bx * ay
        })
        .sum::<f32>();
    area.signum()
}

fn edges(corners: &[[f32; 2]]) -> impl Iterator<Item = impl Fn([f32; 2]) -> f32> {
    let side = inward(corners);
    (0..corners.len()).map(move |index| {
        let ([ax, ay], [bx, by]) = (corners[index], corners[(index + 1) % corners.len()]);
        move |[x, y]: [f32; 2]| side * ((bx - ax) * (y - ay) - (by - ay) * (x - ax))
    })
}

fn between(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn cut_fill(points: Vec<[f32; 2]>, corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
    edges(corners).fold(points, |points, depth| {
        let mut kept = Vec::with_capacity(points.len() + 1);
        for (index, &to) in points.iter().enumerate() {
            let from = points[(index + points.len() - 1) % points.len()];
            let (before, after) = (depth(from), depth(to));
            if (before >= 0.) != (after >= 0.) {
                kept.push(between(from, to, before / (before - after)));
            }
            if after >= 0. {
                kept.push(to);
            }
        }
        kept
    })
}

fn cut_line(points: &[[f32; 2]], corners: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    if corners.is_empty() {
        return vec![points.to_vec()];
    }
    let mut runs: Vec<Vec<[f32; 2]>> = Vec::new();
    for pair in points.windows(2) {
        let (mut from, mut to) = (0_f32, 1_f32);
        for depth in edges(corners) {
            let (start, end) = (depth(pair[0]), depth(pair[1]));
            if start < 0. && end < 0. {
                to = -1.;
            } else if start < 0. {
                from = from.max(start / (start - end));
            } else if end < 0. {
                to = to.min(start / (start - end));
            }
        }
        if to - from < 0.0005 {
            continue;
        }
        let ends = [
            between(pair[0], pair[1], from),
            between(pair[0], pair[1], to),
        ];
        match runs.last_mut() {
            Some(run) if from == 0. && run.last() == Some(&ends[0]) => run.push(ends[1]),
            _ => runs.push(ends.to_vec()),
        }
    }
    runs
}

fn stretch(points: &mut [Point<Pixels>], by: f32) {
    let push = |end: Point<Pixels>, inner: Point<Pixels>| {
        let (x, y) = (f32::from(end.x - inner.x), f32::from(end.y - inner.y));
        let length = x.hypot(y).max(0.001);
        end + point(px(x / length * by), px(y / length * by))
    };
    if let [first, second, ..] = points {
        *first = push(*first, *second);
    }
    if let [.., inner, last] = points {
        *last = push(*last, *inner);
    }
}

fn paint_line(
    line: &Line,
    corners: &[[f32; 2]],
    pose: Pose,
    stage: &Stage,
    color: Rgba,
    window: &mut Window,
) {
    let grow = if line.steady {
        1.
    } else {
        pose.matrix.stretch()
    };
    let width = line.width * grow * stage.unit;
    let mut builder = PathBuilder::stroke(px(width));
    for dash in dashes(line, pose.dash) {
        let points = cut(line.points, dash)
            .into_iter()
            .map(|point| pose.matrix.apply(point))
            .collect::<Vec<_>>();
        for run in cut_line(&points, corners) {
            let mut points = run
                .into_iter()
                .map(|point| stage.place(point))
                .collect::<Vec<_>>();
            if line.round {
                stretch(&mut points, width * 0.4);
            }
            let mut points = points.into_iter();
            if let Some(start) = points.next() {
                builder.move_to(start);
                points.for_each(|point| builder.line_to(point));
            }
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn paint_fill(
    fill: &Fill,
    corners: &[[f32; 2]],
    pose: Pose,
    stage: &Stage,
    color: Rgba,
    window: &mut Window,
) {
    let points = fill
        .points
        .iter()
        .map(|&point| pose.matrix.apply(point))
        .collect();
    let mut points = cut_fill(points, corners)
        .into_iter()
        .map(|point| stage.place(point));
    let Some(start) = points.next() else {
        return;
    };
    let mut builder = PathBuilder::fill();
    builder.move_to(start);
    points.for_each(|point| builder.line_to(point));
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn paint_svg(
    (svg, area): (&'static str, Option<[f32; 4]>),
    pose: Pose,
    stage: &Stage,
    color: Rgba,
    window: &mut Window,
    cx: &App,
) {
    let scale = window.scale_factor();
    let matrix = stage.device(pose.matrix, scale);
    let (bounds, matrix) = match area {
        Some(area) => {
            let (bounds, fit) = stage.tile(area, scale);
            (bounds, matrix.then(fit))
        }
        None => (stage.bounds, matrix),
    };
    let [a, b, c, d, e, f] = matrix.0;
    let matrix = TransformationMatrix {
        rotation_scale: [[a, c], [b, d]],
        translation: [e, f],
    };
    let _ = window.paint_svg(
        bounds,
        name(svg),
        Some(svg.as_bytes()),
        matrix,
        color.into(),
        cx,
    );
}

fn paint_mask(
    mask: &'static Mask,
    pose: Pose,
    stage: &Stage,
    mut color: Rgba,
    window: &mut Window,
    cx: &App,
) {
    let alpha = match &mask.art {
        Art::Line(line) => line.alpha,
        Art::Fill(fill) => fill.alpha,
        Art::Svg(_) => 1.,
    };
    color.a *= pose.opacity * alpha;
    if color.a < UNSEEN || pose.matrix.stretch() < UNSEEN {
        return;
    }
    let clip = mask.clip.map(|[x, y, w, h]| ContentMask {
        bounds: Bounds::from_corners(stage.place([x, y]), stage.place([x + w, y + h])),
    });
    window.with_content_mask(clip, |window| match &mask.art {
        Art::Svg(svg) => paint_svg((svg, mask.area), pose, stage, color, window, cx),
        Art::Line(line) => paint_line(line, mask.cut, pose, stage, color, window),
        Art::Fill(fill) => paint_fill(fill, mask.cut, pose, stage, color, window),
    });
}

fn drawing(motion: &'static Motion, colors: EmptyStateColors, time: f32, clock: Clock) -> Div {
    let rule = marked(motion);
    let painter = canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            let [_, _, view_w, view_h] = motion.view;
            let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let unit = (w / view_w).min(h / view_h);
            let (fit_w, fit_h) = (view_w * unit, view_h * unit);
            let stage = Stage {
                bounds: Bounds::new(
                    bounds.origin + point(px((w - fit_w) / 2.), px((h - fit_h) / 2.)),
                    size(px(fit_w), px(fit_h)),
                ),
                unit,
                view: motion.view,
            };
            for mask in motion.masks {
                let pose = pose(motion, mask, time, clock);
                paint_mask(mask, pose, &stage, shade(&colors, mask, rule), window, cx);
            }
        },
    );
    div().size_full().child(painter.size_full())
}

fn answer(
    motion: &'static Motion,
    response: &'static Motion,
    colors: EmptyStateColors,
    (elapsed, at): (Elapsed, f32),
    speed: f32,
    id: ElementId,
) -> AnyElement {
    div()
        .size_full()
        .with_animation(id, endless(), move |frame, _| {
            let since = millis(&elapsed);
            frame.child(if since < SETTLE {
                drawing(motion, colors, at, Clock::Settle(since))
            } else {
                let time = (since - SETTLE) * speed;
                drawing(response, colors, time, Clock::Rounds(round(response)))
            })
        })
        .into_any_element()
}

pub(crate) fn looped(
    illustration: Illustration,
    kind: IllustrationLoop,
    colors: &EmptyStateColors,
    root: &ElementId,
    pace: Pace,
    playback: Playback,
    presses: Option<&Presses>,
) -> Div {
    let motion = illustration.motion(kind);
    let colors = *colors;
    let (w, h) = illustration.size();
    let play = match playback {
        Playback::Rounds { play, .. } => play,
        _ => 0,
    };
    let pressed = presses.map_or(0, |presses| presses.play);
    let playback = match playback {
        Playback::Once if pressed > 0 => Playback::Still,
        playback => playback,
    };
    let answering = presses
        .zip(illustration.response())
        .and_then(|(presses, response)| {
            Some((response, presses.responding(response, pace.speed)?))
        });
    let drawing = match (answering, animation(motion, playback, pace)) {
        (Some((response, press)), _) => {
            let id = ElementId::Name(format!("{root}-response-{pressed}").into());
            answer(motion, response, colors, press, pace.speed, id)
        }
        (None, None) => drawing(motion, colors, 0., Clock::Still).into_any_element(),
        (None, Some((animation, span, clock))) => div()
            .size_full()
            .with_animation(
                ElementId::Name(format!("{root}-loop-{play}-{pressed}").into()),
                animation,
                move |frame, delta| {
                    frame.child(drawing(motion, colors, delta * span * pace.speed, clock))
                },
            )
            .into_any_element(),
    };
    div()
        .flex_none()
        .w(px(w * pace.scale))
        .h(px(h * pace.scale))
        .child(drawing)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIFT: &[Key] = &[
        Key {
            at: 0.,
            ease: Ease::Linear,
            value: [0., 0.],
        },
        Key {
            at: 0.5,
            ease: Ease::Linear,
            value: [0., -3.],
        },
        Key {
            at: 1.,
            ease: Ease::Linear,
            value: [0., 0.],
        },
    ];

    #[test]
    fn samples_between_keys() {
        assert_eq!(sample(LIFT, 0.25), Some([0., -1.5]));
        assert_eq!(sample(LIFT, 0.5), Some([0., -3.]));
        assert_eq!(sample(LIFT, 1.), Some([0., 0.]));
        assert_eq!(sample(&[], 0.5), None);
    }

    #[test]
    fn steps_jump_at_the_start_or_the_end() {
        assert_eq!(Ease::Steps(4, true).apply(0.1), 0.25);
        assert_eq!(Ease::Steps(4, false).apply(0.1), 0.);
        assert_eq!(Ease::Steps(1, false).apply(0.99), 0.);
    }

    #[test]
    fn bezier_keeps_its_ends() {
        assert!(bezier(0.77, 0., 0.175, 1., 0.).abs() < 0.001);
        assert!((bezier(0.77, 0., 0.175, 1., 1.) - 1.).abs() < 0.001);
    }

    static TRACKS: [Track; 4] = [
        Track {
            delay: 400.,
            translate: LIFT,
            ..TRACK
        },
        Track {
            translate: LIFT,
            ..TRACK
        },
        Track {
            alternate: true,
            translate: LIFT,
            ..TRACK
        },
        Track {
            space: [1., 0., 0., 1., 50., 100.],
            rest: Local {
                scale: [1., 0.5],
                opacity: 0.2,
                ..REST
            },
            translate: LIFT,
            ..TRACK
        },
    ];

    fn still(round: Option<f32>, tracks: &'static [Track]) -> Motion {
        Motion {
            view: [0., 0., 100., 100.],
            round,
            accent: Accent::Last,
            tracks,
            masks: &[],
        }
    }

    fn lift(motion: &Motion, track: &'static [usize], time: f32, clock: Clock) -> f32 {
        pose(motion, &Mask::svg(255, track, ""), time, clock)
            .matrix
            .0[5]
    }

    #[test]
    fn a_track_waits_for_its_delay() {
        let motion = still(None, &TRACKS[..1]);
        assert_eq!(lift(&motion, &[0], 200., Clock::Free), 0.);
        assert_eq!(lift(&motion, &[0], 900., Clock::Free), -3.);
        assert_eq!(round(&motion), 1400.);
        assert_eq!(lift(&motion, &[0], 1400., Clock::Rounds(1400.)), 0.);
        assert_eq!(lift(&motion, &[0], 2300., Clock::Rounds(1400.)), -3.);
    }

    #[test]
    fn a_round_holds_its_last_key_until_the_next_round() {
        let motion = still(None, &TRACKS);
        assert_eq!(lift(&motion, &[1], 1200., Clock::Rounds(1500.)), 0.);
        assert!((lift(&motion, &[1], 1200., Clock::Free) + 1.2).abs() < 0.001);
    }

    #[test]
    fn an_alternating_track_runs_back() {
        let motion = still(None, &TRACKS);
        let back = lift(&motion, &[2], 1100., Clock::Free);
        assert!((back - lift(&motion, &[2], 900., Clock::Free)).abs() < 0.001);
    }

    #[test]
    fn a_blend_starts_and_ends_in_the_still_drawing() {
        let motion = still(Some(1000.), &TRACKS);
        let mask = Mask::svg(255, &[3], "");
        let clock = Clock::Blend(Some(1000.));
        let rest = pose(&motion, &mask, 0., Clock::Still);
        assert_eq!(rest.opacity, 0.2);
        assert_eq!(rest.matrix.apply([50., 100.]), [50., 100.]);
        assert_eq!(rest.matrix.apply([50., 0.]), [50., 50.]);
        assert_eq!(pose(&motion, &mask, 0., clock), rest);
        assert_eq!(pose(&motion, &mask, 1000., clock), rest);
        assert_ne!(pose(&motion, &mask, 500., clock), rest);
    }

    #[test]
    fn dashes_march_and_draw() {
        let line = |dash| Line {
            width: 1.,
            alpha: 1.,
            round: true,
            steady: false,
            dash,
            points: &[[0., 0., 0.], [0.5, 10., 0.], [1., 10., 10.]],
        };
        assert_eq!(dashes(&line(&[]), 0.), [[0., 1.]]);
        assert_eq!(dashes(&line(&[1., 1.]), 1.), [] as [[f32; 2]; 0]);
        assert_eq!(dashes(&line(&[1., 1.]), 0.25), [[0., 0.75]]);
        assert_eq!(dashes(&line(&[1., 1.]), -0.25), [[0.25, 1.]]);
        assert_eq!(dashes(&line(&[0.25, 0.25]), 0.), [[0., 0.25], [0.5, 0.75]]);
        assert_eq!(
            cut(line(&[]).points, [0.25, 0.75]),
            [[5., 0.], [10., 0.], [10., 5.]]
        );
    }

    #[test]
    fn a_skew_slants_along_the_vertical() {
        let matrix = Affine::from(Local {
            skew: 45.,
            scale: [2., 1.],
            ..REST
        });
        let [x, y] = matrix.apply([3., 1.]);
        assert!((x - 6.).abs() < 0.001 && (y - 4.).abs() < 0.001);
    }

    #[test]
    fn settling_goes_from_the_loop_to_the_still_drawing() {
        let motion = still(None, &TRACKS);
        assert_eq!(lift(&motion, &[1], 500., Clock::Settle(0.)), -3.);
        assert_eq!(lift(&motion, &[1], 500., Clock::Settle(SETTLE / 2.)), -1.5);
        assert_eq!(lift(&motion, &[1], 500., Clock::Settle(SETTLE)), 0.);
    }

    #[test]
    fn a_slanted_edge_cuts_lines_and_fills() {
        let corners = [[0., 0.], [10., 5.], [10., 25.], [0., 20.]];
        let mirrored = [[0., 20.], [10., 25.], [10., 5.], [0., 0.]];
        for corners in [corners, mirrored] {
            assert_eq!(
                cut_line(&[[4., -8.], [4., 12.]], &corners),
                [[[4., 2.], [4., 12.]]]
            );
            assert!(cut_line(&[[-5., 0.], [-5., 9.]], &corners).is_empty());
            let cut = cut_fill(vec![[2., -5.], [8., -5.], [8., 10.], [2., 10.]], &corners);
            assert_eq!(cut.len(), 4);
            assert!(cut.contains(&[2., 1.]) && cut.contains(&[8., 4.]));
        }
        assert_eq!(cut_line(&[[0., 0.], [1., 1.]], &[]), [[[0., 0.], [1., 1.]]]);
    }

    #[test]
    fn a_response_starts_and_ends_in_the_still_drawing() {
        for illustration in Illustration::ALL {
            let Some(response) = illustration.response() else {
                continue;
            };
            let looped = illustration.motion(IllustrationLoop::Float);
            for motion in [response, looped] {
                let end = round(motion);
                for mask in motion.masks {
                    let rest = pose(motion, mask, 0., Clock::Still);
                    for time in [0., end - 0.01] {
                        let shown = pose(motion, mask, time, Clock::Rounds(end));
                        if rest.opacity < UNSEEN && shown.opacity < UNSEEN {
                            continue;
                        }
                        let off = (0..6)
                            .map(|index| (rest.matrix.0[index] - shown.matrix.0[index]).abs())
                            .fold((rest.opacity - shown.opacity).abs(), f32::max);
                        assert!(off < 0.1, "{illustration:?} jumps by {off} at {time}");
                    }
                }
            }
        }
    }

    #[test]
    fn leaving_rests_at_the_end_of_the_current_round() {
        let round = Duration::from_millis(1000);
        assert_eq!(rest_after(Duration::from_millis(0), round), round);
        assert_eq!(rest_after(Duration::from_millis(1200), round), round * 2);
        assert_eq!(rest_after(Duration::from_millis(2000), round), round * 2);
    }

    #[test]
    fn the_accent_goes_to_the_marked_layers() {
        let colors = EmptyStateColors::dark().accent(gpui::rgb(0xff0000));
        let moving = Mask::svg(255, &[2], "");
        let still = Mask::svg(255, &[], "");
        let signal = Mask::svg(255, &[], "").tint();
        let lead = Some(Marked::Track(2));
        assert_eq!(shade(&colors, &moving, lead), gpui::rgb(0xff0000));
        assert_eq!(shade(&colors, &still, lead), colors.foreground);
        assert_eq!(
            shade(&colors, &moving, Some(Marked::Track(1))),
            colors.foreground
        );
        assert_eq!(
            shade(&colors, &moving, Some(Marked::Moving)),
            gpui::rgb(0xff0000)
        );
        assert_eq!(
            shade(&EmptyStateColors::dark(), &moving, lead),
            EmptyStateColors::dark().foreground
        );
        assert_eq!(shade(&colors, &signal, None), gpui::rgb(0xff0000));
        assert_eq!(
            shade(&EmptyStateColors::dark(), &signal, None),
            EmptyStateColors::dark().signal()
        );
    }

    #[test]
    fn every_motion_has_masks_and_valid_tracks() {
        for illustration in Illustration::ALL {
            for kind in [
                IllustrationLoop::Float,
                IllustrationLoop::Spread,
                IllustrationLoop::Pulse,
            ] {
                let motion = illustration.motion(kind);
                assert!(!motion.masks.is_empty(), "{illustration:?} has no masks");
                for mask in motion.masks {
                    match &mask.art {
                        Art::Svg(svg) => {
                            assert!(svg.starts_with("<svg"), "{illustration:?} is not an svg");
                            assert!(!svg.contains("{{"), "{illustration:?} mask has a color");
                        }
                        Art::Line(line) => {
                            assert!(line.points.len() > 1, "{illustration:?} has an empty line");
                        }
                        Art::Fill(fill) => {
                            assert!(fill.points.len() > 2, "{illustration:?} has an empty fill");
                        }
                    }
                    assert!(
                        mask.tracks.iter().all(|&index| index < motion.tracks.len()),
                        "{illustration:?} points at a missing track"
                    );
                }
            }
        }
    }
}
