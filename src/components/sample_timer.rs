//! The number of a sample inside a ring that shows its time.

use std::time::Duration;

use leptos::prelude::*;

/// How long before its end a limit shows its minutes.
const NEAR: Duration = Duration::from_mins(10);

/// What the time of a sample means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleTimeKind {
    /// The sample must be handled before the time ends.
    Limit,
    /// The sample is ready once the time ends.
    Wait,
}

/// The time of a sample, as of the moment the host gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleTime {
    /// What it means.
    pub kind: SampleTimeKind,
    /// How much of it has gone.
    pub elapsed: Duration,
    /// How long it is.
    pub length: Duration,
}

impl SampleTime {
    /// Whether the time has ended.
    fn over(self) -> bool {
        self.elapsed >= self.length
    }

    /// Whether the end is within [`NEAR`].
    fn near(self) -> bool {
        self.length.saturating_sub(self.elapsed) <= NEAR
    }

    /// Whether its limit has passed.
    pub(super) fn late(self) -> bool {
        self.kind == SampleTimeKind::Limit && self.over()
    }

    /// The part of the ring that is drawn, from 0 to 1. A limit drains, a
    /// wait fills, and both are full once over.
    #[must_use]
    pub fn filled(self) -> f64 {
        if self.over() {
            return 1.0;
        }
        let gone = self.elapsed.div_duration_f64(self.length);
        match self.kind {
            SampleTimeKind::Limit => 1.0 - gone,
            SampleTimeKind::Wait => gone,
        }
    }

    /// The time in words, where it shows.
    #[must_use]
    pub fn label(self) -> Option<String> {
        match (self.kind, self.over()) {
            (SampleTimeKind::Limit, true) => {
                Some(format!("+{}", words(self.elapsed.abs_diff(self.length))))
            }
            (SampleTimeKind::Wait, true) => None,
            (SampleTimeKind::Limit, false) if !self.near() => None,
            (_, false) => Some(words(self.length.abs_diff(self.elapsed))),
        }
    }

    /// The stroke class of the ring.
    fn stroke(self) -> &'static str {
        match (self.kind, self.over()) {
            (SampleTimeKind::Limit, true) => "stroke-situation-aborted",
            (SampleTimeKind::Limit, false) if self.near() => "stroke-text",
            (SampleTimeKind::Limit, false) => "stroke-muted",
            (SampleTimeKind::Wait, _) => "stroke-situation-in-progress",
        }
    }
}

/// `duration` in started minutes, at least one.
fn words(duration: Duration) -> String {
    let minutes = duration.as_nanos().div_ceil(Duration::from_mins(1).as_nanos()).max(1);
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

/// The number of a sample, counted from 1, in the ring of its `time`.
#[component]
pub fn SampleTimer(
    /// The number the sample shows.
    #[prop(into)]
    number: Signal<usize>,
    /// Its time, if one runs.
    #[prop(into)]
    time: Signal<Option<SampleTime>>,
) -> impl IntoView {
    let ring = move || {
        time.get().map(|time| {
            view! {
                <svg class="absolute inset-0 size-full -rotate-90 fill-none" viewBox="0 0 40 40" aria-hidden="true">
                    <circle cx="20" cy="20" r="17" class="stroke-border" stroke-width="3" />
                    <circle
                        cx="20"
                        cy="20"
                        r="17"
                        class=time.stroke()
                        stroke-width="3"
                        pathLength="1"
                        stroke-dasharray=format!("{:.4} 1", time.filled())
                    />
                </svg>
            }
        })
    };
    let label = move || {
        let time = time.get()?;
        let colour = if time.late() { "text-situation-aborted" } else { "text-text" };
        Some(view! { <span class=format!("text-sm tabular-nums {colour}")>{time.label()?}</span> })
    };
    view! {
        <span class="inline-flex items-center gap-1.5">
            <span class="relative inline-flex size-10 items-center justify-center">
                {ring} <b class="text-base tabular-nums">{number}</b>
            </span>
            {label}
        </span>
    }
}
