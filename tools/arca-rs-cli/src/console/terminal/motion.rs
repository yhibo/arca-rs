//! Pure terminal animation clock. Time is supplied by the event loop so input
//! can interrupt every transition, including the first frame of the intro.
use super::{BASE, BLUE, Colors, Frame, Ink, TEAL, Tone, WHITE};
use std::time::Duration;
use unicode_width::UnicodeWidthStr;

const REVEAL: Duration = Duration::from_millis(600);
const TRAVEL: Duration = Duration::from_millis(120);
const FRAME: Duration = Duration::from_millis(40);
const IDLE: Duration = Duration::from_millis(280);
const HALF_PERIOD: u128 = 3_200;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scene {
    Home,
    Palette,
    Work,
    Still,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Mark {
    left: usize,
    right: usize,
    top: usize,
    bottom: usize,
}

fn logo(tone: Tone) -> bool {
    matches!(
        tone,
        Tone::LogoWhite | Tone::LogoSky | Tone::LogoBlue | Tone::LogoGold
    )
}

fn focus(tone: Tone) -> bool {
    matches!(
        tone,
        Tone::ActiveKey | Tone::ActiveValue | Tone::Marker | Tone::Focus
    )
}

impl Mark {
    fn find(frame: &Frame) -> Option<Self> {
        let mut mark: Option<Self> = None;
        for (y, line) in frame.lines.iter().enumerate() {
            if mark.is_some_and(|m| y > m.bottom + 1) {
                break;
            }
            let mut start = 0;
            for &(end, tone) in &line.runs {
                let text = &line.text[start..end];
                if (logo(tone) || tone == Tone::Brand && text.contains(['█', '▀', '▄']))
                    && !text.trim().is_empty()
                {
                    let offset = line.text[..start].width();
                    let left = offset + text.width() - text.trim_start().width();
                    let right = offset + text.trim_end().width();
                    let m = mark.get_or_insert(Self {
                        left,
                        right,
                        top: y,
                        bottom: y,
                    });
                    m.left = m.left.min(left);
                    m.right = m.right.max(right);
                    m.bottom = y;
                }
                start = end;
            }
        }
        mark
    }
}

fn fraction(elapsed: Duration, duration: Duration) -> u8 {
    (elapsed.as_millis().min(duration.as_millis()) * 255 / duration.as_millis()) as u8
}

fn glow(elapsed: Duration) -> u8 {
    // Smoothstep over a mirrored ramp. Only a small tint changes at rest.
    let phase = elapsed.as_millis() % (2 * HALF_PERIOD);
    let p = phase.min(2 * HALF_PERIOD - phase);
    (p * p * (3 * HALF_PERIOD - 2 * p) * 23 / HALF_PERIOD.pow(3)) as u8
}

pub(super) struct Timeline {
    enabled: bool,
    fluid: bool,
    scene: Option<Scene>,
    mark: Option<Mark>,
    selected: Option<usize>,
    focus_at: Option<Duration>,
    opening: bool,
}

impl Timeline {
    pub(super) fn new(colors: Colors, setting: &str) -> Self {
        Self {
            enabled: matches!(colors, Colors::True | Colors::Indexed)
                && !matches!(
                    setting.trim().to_ascii_lowercase().as_str(),
                    "off" | "0" | "false"
                ),
            fluid: colors == Colors::True,
            scene: None,
            mark: None,
            selected: None,
            focus_at: None,
            opening: false,
        }
    }

    pub(super) fn enabled(&self) -> bool {
        self.enabled
    }

    pub(super) fn enter(&mut self, scene: Scene, frame: &Frame, now: Duration) {
        if !self.enabled {
            return;
        }
        self.mark = if scene == Scene::Home {
            Mark::find(frame)
        } else {
            None
        };
        self.opening = self.scene.is_none() && self.mark.is_some();
        let selected = [Tone::ActiveKey, Tone::Marker, Tone::ActiveValue]
            .into_iter()
            .find_map(|key| {
                frame
                    .lines
                    .iter()
                    .position(|line| line.runs.iter().any(|&(_, tone)| tone == key))
            });
        if scene == Scene::Still {
            self.focus_at = None;
        } else if self.scene != Some(scene) || selected != self.selected {
            self.focus_at = selected.map(|_| now);
        }
        self.scene = Some(scene);
        self.selected = selected;
    }

    pub(super) fn sample(&self, now: Duration) -> Sample {
        Sample {
            mark: self.mark,
            intro: if self.opening {
                fraction(now, REVEAL)
            } else {
                255
            },
            focus: self
                .focus_at
                .map_or(255, |start| fraction(now.saturating_sub(start), TRAVEL)),
            glow: if self.fluid && self.scene == Some(Scene::Home) {
                glow(now)
            } else {
                0
            },
        }
    }

    pub(super) fn next(&self, now: Duration) -> Option<Duration> {
        let phase = self.sample(now);
        if phase.intro < 255 || phase.focus < 255 {
            Some(FRAME)
        } else if self.fluid && self.scene == Some(Scene::Home) {
            Some(IDLE)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Sample {
    mark: Option<Mark>,
    intro: u8,
    focus: u8,
    glow: u8,
}

impl Sample {
    fn in_logo(self, row: usize, tone: Tone) -> bool {
        (logo(tone) || tone == Tone::Brand)
            && self.mark.is_some_and(|m| (m.top..=m.bottom).contains(&row))
    }

    pub(super) fn changed(self, old: Self, row: usize, runs: &[(usize, Tone)]) -> bool {
        let mark = self.mark != old.mark || self.intro != old.intro || self.glow != old.glow;
        runs.iter().any(|&(_, tone)| {
            (self.focus != old.focus && focus(tone))
                || (mark && (self.in_logo(row, tone) || old.in_logo(row, tone)))
                || (row == 0 && matches!(tone, Tone::Badge | Tone::Brand) && self.glow != old.glow)
        })
    }

    pub(super) fn revealing(self, row: usize, tone: Tone) -> bool {
        self.intro < 255 && self.in_logo(row, tone)
    }

    pub(super) fn shade(self, row: usize, tone: Tone, fg: &mut Ink, bg: &mut Ink) {
        if self.focus < 255 && focus(tone) {
            let remaining = u32::from(255 - self.focus);
            let fade = (remaining * remaining / 255) as u8;
            *bg = if tone == Tone::ActiveKey {
                bg.mix(BLUE, fade)
            } else {
                bg.mix(BASE, fade / 2)
            };
        }
        if self.in_logo(row, tone) || (row == 0 && matches!(tone, Tone::Badge | Tone::Brand)) {
            *fg = fg.mix(
                if tone == Tone::LogoWhite { TEAL } else { WHITE },
                self.glow,
            );
        }
    }

    // A diagonal six-cell leading edge reaches white then settles into the
    // wordmark's own ink. Text, hit targets and cursor never move.
    pub(super) fn cell(self, column: usize, row: usize, target: Ink) -> Ink {
        let Some(mark) = self.mark else { return target };
        let span = mark.right - mark.left + (mark.bottom - mark.top) / 2 + 12;
        let front = mark.left + span * usize::from(self.intro) / 255;
        let offset = column + row.saturating_sub(mark.top) / 2;
        let phase = front.saturating_sub(offset);
        match phase {
            0..=6 => BASE.mix(WHITE, (phase * 255 / 6) as u8),
            7..=11 => WHITE.mix(target, ((phase - 6) * 255 / 6) as u8),
            _ => target,
        }
    }
}

impl Ink {
    fn mix(self, target: Self, ratio: u8) -> Self {
        if ratio == 0 {
            return self;
        }
        if ratio == 255 {
            return target;
        }
        let weight = u32::from(ratio);
        let component = |shift: u32| {
            let a = (self.0 >> shift) & 255;
            let b = (target.0 >> shift) & 255;
            ((a * (255 - weight) + b * weight + 127) / 255) << shift
        };
        let quantized = if ratio < 128 { self } else { target };
        Self(
            component(16) | component(8) | component(0),
            quantized.1,
            quantized.2,
        )
    }
}

pub(super) fn spinner(elapsed: Duration) -> char {
    const STEPS: [char; 8] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧'];
    STEPS[((elapsed.as_millis() / 80) % STEPS.len() as u128) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::{App, Code, view};

    fn home(keys: &[Code]) -> Frame {
        let mut dispatch = |_: &[String]| Ok(serde_json::json!({}));
        let mut app = App::start(&mut dispatch).unwrap();
        for key in keys {
            app.key(*key, 20).unwrap();
        }
        view::render(&app, 110, 33)
    }

    #[test]
    fn reveal_and_focus_are_interruptible_without_restarting_the_intro() {
        let mut timeline = Timeline::new(Colors::True, "");
        let initial = home(&[]);
        timeline.enter(Scene::Home, &initial, Duration::ZERO);
        let sample = timeline.sample(Duration::ZERO);
        let mark = sample.mark.expect("logo on the welcome screen");
        assert_eq!(sample.cell(mark.left, mark.top, WHITE).0, BASE.0);
        assert_eq!(timeline.next(Duration::ZERO), Some(FRAME));
        let mid = timeline.sample(REVEAL / 2);
        assert_eq!(mid.cell(mark.left, mark.top, WHITE).0, WHITE.0);
        assert_eq!(mid.cell(mark.right, mark.top, WHITE).0, BASE.0);
        assert_eq!(timeline.next(REVEAL), Some(IDLE));
        timeline.enter(Scene::Home, &home(&[Code::Down]), TRAVEL);
        let moved = timeline.sample(TRAVEL);
        assert_eq!(moved.intro, 255);
        assert_eq!(moved.focus, 0);
        assert_eq!(timeline.sample(TRAVEL * 2).focus, 255);
        timeline.enter(Scene::Palette, &home(&[Code::Char('/')]), TRAVEL * 2);
        assert_eq!(timeline.next(TRAVEL * 3), None);
    }

    #[test]
    fn disabled_motion_and_private_prompts_never_schedule_ticks() {
        let welcome = home(&[]);
        for (colors, setting, scene) in [
            (Colors::Mono, "", Scene::Home),
            (Colors::True, "OFF", Scene::Home),
            (Colors::True, "", Scene::Still),
        ] {
            let mut clock = Timeline::new(colors, setting);
            clock.enter(scene, &welcome, Duration::ZERO);
            assert_eq!(clock.next(Duration::ZERO), None);
        }
    }

    #[test]
    fn motion_paints_only_changed_rows_and_never_clears_a_stable_frame() {
        let scene = home(&[]);
        let mut clock = Timeline::new(Colors::True, "");
        clock.enter(Scene::Home, &scene, Duration::ZERO);
        let mut output = Vec::new();
        let initial = clock.sample(Duration::ZERO);
        let frame = clock.sample(FRAME);
        super::super::paint(
            &mut output,
            &scene,
            Some(&scene),
            Colors::True,
            initial,
            frame,
        )
        .unwrap();
        assert!(!output.is_empty());
        let text = String::from_utf8(output).unwrap();
        assert!(!text.contains("\x1b[2J"));
        let mut unchanged = Vec::new();
        super::super::paint(
            &mut unchanged,
            &scene,
            Some(&scene),
            Colors::True,
            frame,
            frame,
        )
        .unwrap();
        assert!(unchanged.is_empty());
    }

    #[test]
    fn only_unattended_actions_can_start_a_worker() {
        use super::super::unattended;
        use crate::console::args;
        for cmd in [
            "login",
            "points",
            "activities",
            "taxpayer",
            "rates",
            "readiness",
        ] {
            assert!(unattended(&args(&["--profile", "demo", cmd])).is_none());
        }
        assert!(
            unattended(&args(&[
                "--profile",
                "demo",
                "invoice",
                "create-json",
                "{}",
                "--submit"
            ]))
            .is_none()
        );
        assert!(unattended(&args(&["invoice", "pdf", "record"])).is_some());
        assert_ne!(spinner(Duration::ZERO), spinner(Duration::from_millis(80)));
    }
}
