// Curves and timings from ~/Projects/claude-kit/motion.md.

use std::time::{Duration, Instant};

use gpui::{App, ElementId, Entity, SharedString, Window};

pub mod duration {
    use std::time::Duration;

    pub const ENTER: Duration = Duration::from_millis(280);
    pub const EXIT: Duration = Duration::from_millis(160);
    pub const FADE: Duration = Duration::from_millis(150);
    pub const POPOVER_FADE: Duration = Duration::from_millis(250);
    pub const POPOVER_SCALE: Duration = Duration::from_millis(200);
    pub const POPOVER_CLOSE: Duration = Duration::from_millis(150);
    pub const MORPH: Duration = Duration::from_millis(300);
    pub const GLIDE: Duration = Duration::from_millis(250);
    pub const LIVE: Duration = Duration::from_millis(800);
    pub const HOVER: Duration = Duration::from_millis(150);
    pub const PRESS_UP: Duration = Duration::from_millis(100);
    pub const PRESS_BACK: Duration = Duration::from_millis(400);
    pub const PRESS_FLASH: Duration = Duration::from_millis(400);
    pub const TOGGLE: Duration = Duration::from_millis(250);
    pub const STAGGER: Duration = Duration::from_millis(25);
}

pub mod ease {
    pub fn linear(t: f32) -> f32 {
        t
    }

    pub fn out_cubic(t: f32) -> f32 {
        1. - (1. - t).powi(3)
    }

    pub fn in_cubic(t: f32) -> f32 {
        t.powi(3)
    }

    pub fn out_quint(t: f32) -> f32 {
        1. - (1. - t).powi(5)
    }

    pub fn in_quint(t: f32) -> f32 {
        t.powi(5)
    }

    pub fn out_quad(t: f32) -> f32 {
        1. - (1. - t).powi(2)
    }

    pub fn out_expo(t: f32) -> f32 {
        if t >= 1. {
            1.
        } else {
            1. - 2f32.powf(-10. * t)
        }
    }

    // Qt's OutBack with overshoot 1.25, the toggle knob's curve.
    pub fn out_back(t: f32) -> f32 {
        let s = 1.25;
        let u = t - 1.;
        1. + (s + 1.) * u.powi(3) + s * u.powi(2)
    }
}

pub fn child_id(id: &ElementId, suffix: &'static str) -> ElementId {
    ElementId::NamedChild(
        std::sync::Arc::new(id.clone()),
        SharedString::new_static(suffix),
    )
}

struct Tween {
    from: f32,
    to: f32,
    start: Instant,
    duration: Duration,
    easing: fn(f32) -> f32,
}

impl Tween {
    fn progress(&self, now: Instant) -> f32 {
        if self.duration.is_zero() {
            return 1.;
        }
        (now.duration_since(self.start).as_secs_f32() / self.duration.as_secs_f32()).min(1.)
    }

    fn value(&self, now: Instant) -> f32 {
        let t = self.progress(now);
        self.from + (self.to - self.from) * (self.easing)(t)
    }
}

/// Eases a value towards `target` across frames, restarting from wherever it is when the target
/// changes. The first render starts at the target, so nothing animates on mount.
pub fn tween(
    id: impl Into<ElementId>,
    target: f32,
    duration: Duration,
    easing: fn(f32) -> f32,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    if cx.reduce_motion() {
        return target;
    }
    let now = Instant::now();
    let state = window.use_keyed_state(id, cx, |_, _| Tween {
        from: target,
        to: target,
        start: now,
        duration: Duration::ZERO,
        easing,
    });
    let (value, running) = state.update(cx, |tween, _| {
        if tween.to != target {
            tween.from = tween.value(now);
            tween.to = target;
            tween.start = now;
            tween.duration = duration;
            tween.easing = easing;
        }
        (tween.value(now), tween.progress(now) < 1.)
    });
    if running {
        window.request_animation_frame();
    }
    value
}

/// Like `tween`, but the duration and curve depend on the direction, so exits can be faster
/// than enters.
pub fn tween_in_out(
    id: impl Into<ElementId>,
    shown: bool,
    window: &mut Window,
    cx: &mut App,
    enter: (Duration, fn(f32) -> f32),
    exit: (Duration, fn(f32) -> f32),
) -> f32 {
    let (duration, easing) = if shown { enter } else { exit };
    tween(
        id,
        if shown { 1. } else { 0. },
        duration,
        easing,
        window,
        cx,
    )
}

pub(crate) struct Press {
    at: Option<Instant>,
}

/// The press pop from motion.md: the layer scale and the strength of the text-color flash, both
/// settling back to rest. `handle.trigger` goes in the element's mouse-down handler.
pub struct PressFeedback {
    pub scale: f32,
    pub flash: f32,
    pub handle: PressHandle,
}

#[derive(Clone)]
pub struct PressHandle(Entity<Press>);

impl PressHandle {
    pub fn trigger(&self, cx: &mut App) {
        if cx.reduce_motion() {
            return;
        }
        self.0.update(cx, |press, cx| {
            press.at = Some(Instant::now());
            cx.notify();
        });
    }
}

pub fn press_feedback(
    id: impl Into<ElementId>,
    peak: f32,
    window: &mut Window,
    cx: &mut App,
) -> PressFeedback {
    let state = window.use_keyed_state(id, cx, |_, _| Press { at: None });
    let handle = PressHandle(state.clone());
    let at = state.read(cx).at;
    let elapsed = at.map(|at| at.elapsed());
    let total = (duration::PRESS_UP + duration::PRESS_BACK).max(duration::PRESS_FLASH);
    let Some(elapsed) = elapsed.filter(|elapsed| *elapsed < total && !cx.reduce_motion()) else {
        return PressFeedback {
            scale: 1.,
            flash: 0.,
            handle,
        };
    };
    window.request_animation_frame();

    let up = duration::PRESS_UP.as_secs_f32();
    let back = duration::PRESS_BACK.as_secs_f32();
    let t = elapsed.as_secs_f32();
    let lift = if t < up {
        ease::out_quad(t / up)
    } else {
        1. - ease::out_quint(((t - up) / back).min(1.))
    };
    let flash_t = (t / duration::PRESS_FLASH.as_secs_f32()).min(1.);
    PressFeedback {
        scale: 1. + (peak - 1.) * lift,
        flash: 0.2 * (1. - ease::out_expo(flash_t)),
        handle,
    }
}
