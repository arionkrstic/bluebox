//! Bounded, in-memory resource history. The caller supplies observations; this module never
//! samples, starts timers, interpolates a gap, or writes to disk.
use std::{
    collections::VecDeque,
    time::{SystemTime, UNIX_EPOCH},
};

const RECENT: u64 = 15 * 60;
const WEEK: u64 = 7 * 24 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    Cpu,
    Memory,
    Disk,
    Network,
}
impl Metric {
    pub const ALL: [Self; 4] = [Self::Cpu, Self::Memory, Self::Disk, Self::Network];
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Memory => "Memory",
            Self::Disk => "Disk I/O",
            Self::Network => "Network",
        }
    }
    /// Display rules, not diagnoses. With no running guest there is no observed memory budget.
    pub fn threshold(self) -> Option<f64> {
        match self {
            Self::Cpu => Some(36.),
            Self::Disk => Some(7_000_000.),
            Self::Network => Some(4_000_000.),
            Self::Memory => None,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MetricReading {
    pub bluebox: Option<f64>,
    pub system: Option<f64>,
}
impl MetricReading {
    fn clean(self, metric: Metric) -> Self {
        let accept = |n: &f64| n.is_finite() && *n >= 0. && (metric != Metric::Cpu || *n <= 100.);
        Self {
            bluebox: self.bluebox.filter(accept),
            system: self.system.filter(accept),
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Observation {
    pub captured_at: SystemTime,
    pub readings: [MetricReading; 4],
}
impl From<crate::resources::ResourceSample> for Observation {
    fn from(s: crate::resources::ResourceSample) -> Self {
        Self {
            captured_at: s.captured_at,
            readings: [s.cpu, s.memory, s.disk, s.network].map(|p| MetricReading {
                bluebox: p.bluebox,
                system: p.system,
            }),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Range {
    #[default]
    Minute,
    FiveMinutes,
    FifteenMinutes,
    Hour,
    ThreeHours,
    Day,
    Week,
}
impl Range {
    pub const SHORT: [Self; 3] = [Self::Minute, Self::FiveMinutes, Self::FifteenMinutes];
    pub const LONG: [Self; 4] = [Self::Hour, Self::ThreeHours, Self::Day, Self::Week];
    pub fn seconds(self) -> u64 {
        match self {
            Self::Minute => 60,
            Self::FiveMinutes => 300,
            Self::FifteenMinutes => 900,
            Self::Hour => 3600,
            Self::ThreeHours => 10800,
            Self::Day => 86400,
            Self::Week => 604800,
        }
    }
    pub fn step(self) -> u64 {
        if self.seconds() <= RECENT { 1 } else { 60 }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Minute => "1m",
            Self::FiveMinutes => "5m",
            Self::FifteenMinutes => "15m",
            Self::Hour => "1h",
            Self::ThreeHours => "3h",
            Self::Day => "24h",
            Self::Week => "7d",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peak {
    pub second: u64,
    pub value: f64,
    pub system: Option<f64>,
}
#[derive(Clone, Copy, Default, Debug)]
struct Summary {
    mean: MetricReading,
    coverage: [u8; 2],
    peak: Option<Peak>,
}
impl Summary {
    fn add(&mut self, second: u64, r: MetricReading) {
        for ((v, mean), count) in [
            (r.bluebox, &mut self.mean.bluebox),
            (r.system, &mut self.mean.system),
        ]
        .into_iter()
        .zip(&mut self.coverage)
        {
            if let Some(v) = v {
                *count += 1;
                let old = mean.unwrap_or(0.);
                *mean = Some(old + (v - old) / f64::from(*count));
            }
        }
        if let Some(value) = r.bluebox
            && self.peak.is_none_or(|p| value > p.value)
        {
            self.peak = Some(Peak {
                second,
                value,
                system: r.system,
            });
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// Unix second, or the start of the sampled minute.
    pub at: u64,
    pub mean: MetricReading,
    /// Actual distinct observed seconds by series, not the duration covered by interpolation.
    pub coverage: [u8; 2],
    /// Highest observed attributable value and host reading from that very second, if any.
    pub peak: Option<Peak>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub start: u64,
    pub end: u64,
    pub peak: Peak,
}
#[derive(Debug)]
pub struct Series {
    pub start: u64,
    pub end: u64,
    pub step: u64,
    pub points: Vec<Point>,
}
impl Series {
    /// Exact bucket only. A pointer over an unsampled second or minute must not snap to old data.
    pub fn at(&self, second: u64) -> Option<&Point> {
        let bucket = second - second % self.step;
        self.points
            .binary_search_by_key(&bucket, |p| p.at)
            .ok()
            .map(|i| &self.points[i])
    }
    pub fn average(&self) -> MetricReading {
        let mut means = [0.; 2];
        let mut weights = [0u64; 2];
        for p in &self.points {
            for (i, v) in [p.mean.bluebox, p.mean.system].into_iter().enumerate() {
                if let Some(v) = v {
                    let n = u64::from(p.coverage[i]);
                    weights[i] += n;
                    means[i] += (v - means[i]) * (n as f64 / weights[i] as f64);
                }
            }
        }
        MetricReading {
            bluebox: (weights[0] > 0).then_some(means[0]),
            system: (weights[1] > 0).then_some(means[1]),
        }
    }
    /// Adjacent threshold-exceeding buckets form one event. Unknown or absent buckets split it.
    pub fn events(&self, threshold: f64) -> Vec<Event> {
        let mut out: Vec<Event> = Vec::new();
        for p in &self.points {
            let Some(peak) = p.peak.filter(|x| x.value >= threshold) else {
                continue;
            };
            if let Some(last) = out.last_mut()
                && last.end.checked_add(self.step) == Some(p.at)
            {
                last.end = p.at;
                if peak.value > last.peak.value {
                    last.peak = peak;
                }
            } else {
                out.push(Event {
                    start: p.at,
                    end: p.at,
                    peak,
                });
            }
        }
        out
    }
    /// Only on the week view: preserve all events in navigation, mark the highest per two-hour bin.
    pub fn week_markers(&self, events: &[Event]) -> Vec<Peak> {
        let mut bins: Vec<(u64, Peak)> = Vec::new();
        for e in events {
            let bin = e.peak.second.saturating_sub(self.start) / 7200;
            if let Some((prev, p)) = bins.last_mut()
                && *prev == bin
            {
                if e.peak.value > p.value {
                    *p = e.peak;
                }
            } else {
                bins.push((bin, e.peak));
            }
        }
        bins.into_iter().map(|(_, peak)| peak).collect()
    }
}
#[derive(Debug, Default)]
pub struct History {
    recent: VecDeque<(u64, [MetricReading; 4])>,
    minutes: VecDeque<(u64, [Summary; 4])>,
    clock_epoch: u64,
}
impl History {
    pub fn latest_second(&self) -> Option<u64> {
        self.recent.back().map(|r| r.0)
    }
    /// A backward clock step by the ordered collector starts a new timeline.
    pub fn clock_epoch(&self) -> u64 {
        self.clock_epoch
    }

    /// At most one measurement per second. Reject duplicates, invalid and out-of-order clocks
    /// on inputs that do not establish a trusted observation order.
    pub fn record(&mut self, o: Observation) -> bool {
        let Ok(age) = o.captured_at.duration_since(UNIX_EPOCH) else {
            return false;
        };
        self.record_second(age.as_secs(), o.readings)
    }

    /// For the serial live collector only, once the caller has discarded replies from obsolete
    /// sampling generations. Delivery order then determines freshness. If wall time went back,
    /// retain no data from the previous epoch: overlapping seconds or minutes cannot be merged
    /// honestly, and waiting for the clock to catch up would present old values as current.
    pub fn record_live(&mut self, o: Observation) -> bool {
        let Ok(age) = o.captured_at.duration_since(UNIX_EPOCH) else {
            return false;
        };
        let t = age.as_secs();
        if self.latest_second().is_some_and(|last| t < last) {
            self.recent.clear();
            self.minutes.clear();
            self.clock_epoch = self.clock_epoch.saturating_add(1);
        }
        self.record_second(t, o.readings)
    }

    fn record_second(&mut self, t: u64, readings: [MetricReading; 4]) -> bool {
        if self.latest_second().is_some_and(|old| t <= old) {
            return false;
        }
        // No loops over an idle/sleep interval; only prune existing records.
        let m = t / 60;
        while self.recent.front().is_some_and(|(s, _)| t - *s >= RECENT) {
            self.recent.pop_front();
        }
        while self.minutes.front().is_some_and(|(s, _)| m - *s >= WEEK) {
            self.minutes.pop_front();
        }
        let readings = std::array::from_fn(|i| readings[i].clean(Metric::ALL[i]));
        self.recent.push_back((t, readings));
        if self.minutes.back().is_none_or(|(k, _)| *k != m) {
            self.minutes.push_back((m, [Summary::default(); 4]));
        }
        if let Some((_, summaries)) = self.minutes.back_mut() {
            for (summary, r) in summaries.iter_mut().zip(readings) {
                summary.add(t, r);
            }
        }
        true
    }
    /// Frame the graph at the last measurement, not at an invented "now". For long windows,
    /// the newest in-progress minute is shown and its observed coverage is explicit.
    pub fn query(&self, metric: Metric, range: Range) -> Series {
        let step = range.step();
        let t = self.latest_second().unwrap_or(0);
        let end = t - t % step;
        let start = end.saturating_sub(range.seconds() - step);
        let i = metric.index();
        let points = if step == 1 {
            self.recent
                .iter()
                .filter(|(t, _)| *t >= start)
                .map(|&(at, ref all)| {
                    let mean = all[i];
                    Point {
                        at,
                        mean,
                        coverage: [
                            u8::from(mean.bluebox.is_some()),
                            u8::from(mean.system.is_some()),
                        ],
                        peak: mean.bluebox.map(|value| Peak {
                            second: at,
                            value,
                            system: mean.system,
                        }),
                    }
                })
                .collect()
        } else {
            self.minutes
                .iter()
                .filter(|(t, _)| *t >= start / 60)
                .map(|&(m, ref all)| {
                    let b = all[i];
                    Point {
                        at: m * 60,
                        mean: b.mean,
                        coverage: b.coverage,
                        peak: b.peak,
                    }
                })
                .collect()
        };
        Series {
            start,
            end,
            step,
            points,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn obs(second: u64, app: Option<f64>, sys: Option<f64>) -> Observation {
        Observation {
            captured_at: UNIX_EPOCH + std::time::Duration::from_secs(second),
            readings: [MetricReading {
                bluebox: app,
                system: sys,
            }; 4],
        }
    }

    #[test]
    fn gaps_other_series_and_zero_are_not_interchangeable() {
        let mut h = History::default();
        for (sec, a, b) in [
            (119, Some(0.0), None),
            (120, None, Some(20.0)),
            (122, Some(8.0), Some(30.0)),
        ] {
            assert!(h.record(obs(sec, a, b)));
        }
        let s = h.query(Metric::Cpu, Range::Minute);
        assert_eq!(s.at(119).unwrap().mean.bluebox, Some(0.0));
        assert!(s.at(120).unwrap().mean.bluebox.is_none());
        assert!(s.at(121).is_none());
        assert_eq!(
            s.average(),
            MetricReading {
                bluebox: Some(4.0),
                system: Some(25.0)
            }
        );
    }

    #[test]
    fn refuses_duplicate_invalid_and_backwards_timestamps() {
        let mut h = History::default();
        assert!(h.record(obs(71, Some(f64::NAN), Some(-1.))));
        assert!(!h.record(obs(71, Some(3.), Some(2.))));
        assert!(!h.record(obs(23, None, None)));
        assert!(!h.record(Observation {
            captured_at: UNIX_EPOCH - std::time::Duration::from_secs(1),
            readings: [MetricReading::default(); 4]
        }));
        assert_eq!(h.query(Metric::Cpu, Range::Hour).points[0].coverage, [0, 0]);
    }

    #[test]
    fn minute_means_have_independent_coverage_and_preserve_the_actual_pair_at_peak() {
        let mut h = History::default();
        for (second, app, system) in [
            (120, Some(3.), Some(99.)),
            (122, Some(9.), None),
            (129, None, Some(6.)),
            (182, Some(2.), Some(12.)),
        ] {
            h.record(obs(second, app, system));
        }
        let s = h.query(Metric::Cpu, Range::Hour);
        let p = s.at(132).unwrap();
        assert_eq!(
            p.mean,
            MetricReading {
                bluebox: Some(6.),
                system: Some(52.5)
            }
        );
        assert_eq!(p.coverage, [2, 2]);
        assert_eq!(
            p.peak,
            Some(Peak {
                second: 122,
                value: 9.,
                system: None
            })
        );
        assert_eq!(
            s.average(),
            MetricReading {
                bluebox: Some(14. / 3.),
                system: Some(39.)
            }
        );
    }

    #[test]
    fn spike_runs_break_on_gaps_and_unknown_and_preserve_all_peaks() {
        let mut h = History::default();
        for (s, a, b) in [
            (70, Some(36.), Some(77.)),
            (71, Some(41.), Some(72.)),
            (73, Some(37.), None),
            (74, None, Some(55.)),
            (75, Some(38.), Some(60.)),
        ] {
            h.record(obs(s, a, b));
        }
        let events = h.query(Metric::Cpu, Range::Minute).events(36.);
        assert_eq!(events.len(), 3);
        assert_eq!(
            (
                events[0].start,
                events[0].end,
                events[0].peak.second,
                events[0].peak.system
            ),
            (70, 71, 71, Some(72.))
        );
        assert_eq!(events[1].peak.system, None);
        assert_eq!(events[2].start, 75);
        let coarse = h.query(Metric::Cpu, Range::Hour).events(36.);
        assert_eq!(coarse.len(), 1);
        assert_eq!(coarse[0].peak.value, 41.);
    }

    #[test]
    fn raw_and_minute_windows_age_out_even_after_a_long_pause() {
        let mut h = History::default();
        for sec in 0..901 {
            h.record(obs(sec, Some(1.), Some(2.)));
        }
        assert_eq!(h.recent.len(), 900);
        assert!(h.query(Metric::Cpu, Range::FifteenMinutes).at(0).is_none());
        let base = 1_000_000;
        for n in 0..10_082 {
            h.record(obs(base + n * 60, Some(2.), None));
        }
        let w = h.query(Metric::Cpu, Range::Week);
        assert_eq!(h.minutes.len(), 10_080);
        assert_eq!(w.points.len(), 10_080);
        assert_eq!(h.query(Metric::Cpu, Range::Hour).points.len(), 60);
        assert_eq!(h.query(Metric::Cpu, Range::ThreeHours).points.len(), 180);
        assert_eq!(h.query(Metric::Cpu, Range::Day).points.len(), 1440);
        h.record(obs(4_000_000, None, Some(0.)));
        assert_eq!((h.recent.len(), h.minutes.len()), (1, 1));
    }
    #[test]
    fn weeks_limit_marker_density_without_dropping_navigable_events() {
        let mut history = History::default();
        // Four bursts per two-hour window. Means never substitute another instant's host for
        // the winning peak, even when that host value is unavailable.
        for minute in 0..10_080_u64 {
            let app = if minute % 30 == 0 {
                40. + (minute % 120) as f64 / 2.
            } else {
                0.
            };
            history.record(obs(
                2_400_000 + minute * 60,
                Some(app),
                (minute % 120 != 90).then_some(99.),
            ));
        }
        let s = history.query(Metric::Cpu, Range::Week);
        let events = s.events(36.);
        let markers = s.week_markers(&events);
        assert_eq!(events.len(), 336);
        assert_eq!(markers.len(), 84);
        assert!(markers.iter().all(|p| p.value == 85. && p.system.is_none()));
    }

    #[test]
    fn full_buckets_keep_sixty_unique_samples_not_zero_filled_means() {
        let mut h = History::default();
        for i in 0..60 {
            h.record(obs(120 + i, Some(i as f64), (i % 2 == 0).then_some(0.)));
        }
        let s = h.query(Metric::Cpu, Range::Day);
        assert_eq!(s.points[0].coverage, [60, 30]);
        assert_eq!(
            s.points[0].mean,
            MetricReading {
                bluebox: Some(29.5),
                system: Some(0.)
            }
        );
        assert_eq!(
            s.points[0].peak,
            Some(Peak {
                second: 179,
                value: 59.,
                system: None
            })
        );
    }
    #[test]
    fn fresh_live_samples_recover_after_a_clock_step_without_replaying_old_history() {
        let mut h = History::default();
        assert!(h.record(obs(9_872, Some(91.), Some(93.))));
        assert!(h.record(obs(12_000, Some(96.), Some(97.))));
        // Untrusted and offline insertion must still reject out-of-order input.
        assert!(!h.record(obs(500, Some(1.), Some(2.))));
        assert_eq!(h.latest_second(), Some(12_000));
        assert_eq!(h.clock_epoch(), 0);
        // The one-in-flight live collector has already fenced stale responses; an older wall
        // time here is a new observation, not a delayed delivery.
        assert!(h.record_live(obs(500, Some(11.), Some(19.))));
        assert_eq!(h.latest_second(), Some(500));
        assert_eq!(h.clock_epoch(), 1);
        assert!(!h.record_live(obs(500, Some(86.), Some(88.))));
        assert!(h.record_live(obs(502, Some(13.), None)));
        let recent = h.query(Metric::Cpu, Range::Minute);
        assert_eq!(recent.points.len(), 2);
        assert_eq!(recent.at(500).unwrap().mean.bluebox, Some(11.));
        assert!(recent.at(501).is_none());
        let week = h.query(Metric::Cpu, Range::Week);
        assert_eq!(week.points.len(), 1);
        assert_eq!(week.points[0].mean.bluebox, Some(12.));
        assert_eq!(week.points[0].coverage, [2, 1]);
        assert_eq!(week.points[0].peak.unwrap().system, None);
    }
}
