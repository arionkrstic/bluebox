//! Native Info pane. Only renders measurements already accepted by the history store. In
//! particular, neither opening a chart nor switching its range creates historical data.
use crate::State;
use bluebox::history::{Event, Metric, MetricReading, Peak, Range, Series};
use rune::{
    Color, Cx, El, LineCap, ScrollSpec, Shape, TextStyle, Tx, canvas_with, col, el, oklch, row,
    text, tok,
};
use std::{cell::RefCell, rc::Rc};

#[derive(Default, Debug)]
pub(crate) struct InfoState {
    pub(crate) paused: bool,
    expanded: Option<Metric>,
    short: Range,
    long: Option<Range>,
    // Timestamp instead of array index: new observations never silently retarget the cursor.
    inspect: Option<(Metric, u64)>,
    // Pointer inspection is only a preview; it must never become a persistent selection.
    hover: Option<(Metric, u64)>,
    spike: Option<u64>,
    cached: RefCell<Option<Rc<WindowData>>>,
}

/// Derived only while expanded. Pointer motion reuses the revision's weekly data rather than
/// rescanning ten thousand minute buckets. A new measurement/range replaces it; collapse frees it.
#[derive(Debug)]
struct WindowData {
    key: (Metric, Range, u64, Option<u64>),
    series: Rc<Series>,
    average: MetricReading,
    peak: Option<Peak>,
    events: Vec<Event>,
    ink: ChartMarks,
}
#[derive(Clone, Debug)]
struct ChartMarks {
    peaks: Rc<[Peak]>,
    threshold: Option<f64>,
    top: f64,
}
impl ChartMarks {
    fn new(s: &Series, markers: Vec<Peak>, threshold: Option<f64>) -> Self {
        let top = s
            .points
            .iter()
            .flat_map(|p| [p.mean.bluebox, p.mean.system])
            .flatten()
            .chain(markers.iter().map(|p| p.value))
            .chain(threshold)
            .fold(1.0, f64::max);
        Self {
            peaks: markers.into(),
            threshold,
            top,
        }
    }
}
impl InfoState {
    fn window(&self, history: &bluebox::history::History, metric: Metric) -> Rc<WindowData> {
        let range = self.range();
        let key = (
            metric,
            range,
            history.clock_epoch(),
            history.latest_second(),
        );
        if let Some(data) = self.cached.borrow().as_ref().filter(|w| w.key == key) {
            return data.clone();
        }
        let series = Rc::new(history.query(metric, range));
        let threshold = metric.threshold();
        let events = threshold.map_or_else(Vec::new, |v| series.events(v));
        let markers = if range == Range::Week {
            series.week_markers(&events)
        } else {
            events.iter().map(|e| e.peak).collect()
        };
        let ink = ChartMarks::new(&series, markers, threshold);
        let average = series.average();
        let peak = series
            .points
            .iter()
            .filter_map(|p| p.peak)
            .reduce(|a, b| if b.value > a.value { b } else { a });
        let data = Rc::new(WindowData {
            key,
            series,
            average,
            peak,
            events,
            ink,
        });
        *self.cached.borrow_mut() = Some(data.clone());
        data
    }
    pub(crate) fn clear_hover(&mut self) {
        self.hover = None;
    }
    pub(crate) fn clear_history_cursor(&mut self) {
        self.cached.get_mut().take();
        self.inspect = None;
        self.spike = None;
        self.clear_hover();
    }
    pub(crate) fn collapse(&mut self) -> bool {
        self.clear_history_cursor();
        self.long = None;
        self.expanded.take().is_some()
    }
    pub(crate) fn collapse_and_restore(&mut self, tx: &mut Tx) -> bool {
        let Some(metric) = self.expanded else {
            return false;
        };
        self.collapse();
        tx.focus_when_shown(format!("info-{}", id(metric)), true);
        true
    }
    fn open(&mut self, m: Metric) {
        self.clear_history_cursor();
        self.expanded = Some(m);
        self.long = None;
    }
    fn range(&self) -> Range {
        self.long.unwrap_or(self.short)
    }
    fn change_range(&mut self, r: Option<Range>, expanded: bool) {
        if expanded {
            self.long = r
        } else if let Some(r) = r {
            self.short = r;
        }
        self.clear_history_cursor();
    }
    fn set_cursor(&mut self, m: Metric, t: u64) {
        self.clear_hover();
        if self.inspect == Some((m, t)) && self.spike.is_none() {
            return;
        }
        self.inspect = Some((m, t));
        self.spike = None;
    }
    fn inspect_at(&self, m: Metric) -> Option<u64> {
        self.inspect
            .filter(|(metric, _)| *metric == m)
            .map(|(_, t)| t)
    }
    fn hover_at(&self, m: Metric) -> Option<u64> {
        self.hover
            .filter(|(metric, _)| *metric == m)
            .map(|(_, t)| t)
    }
    fn set_hover(&mut self, m: Metric, t: u64) {
        if self.hover != Some((m, t)) {
            self.hover = Some((m, t));
        }
    }
}

fn id(m: Metric) -> &'static str {
    ["cpu", "memory", "disk", "network"][m.index()]
}
fn quantity(m: Metric, v: Option<f64>) -> String {
    let Some(v) = v else {
        return "Unavailable".into();
    };
    match m {
        Metric::Cpu => format!("{v:.1}%"),
        Metric::Memory if v >= 1024_f64.powi(3) => format!("{:.2} GiB", v / 1024_f64.powi(3)),
        Metric::Memory if v >= 1024_f64.powi(2) => format!("{:.1} MiB", v / 1024_f64.powi(2)),
        Metric::Memory => format!("{v:.0} B"),
        Metric::Disk | Metric::Network if v >= 1_000_000. => format!("{:.2} MB/s", v / 1_000_000.),
        Metric::Disk | Metric::Network if v >= 1000. => format!("{:.1} kB/s", v / 1000.),
        _ => format!("{v:.0} B/s"),
    }
}
/// Format the OS time zone at the observed instant (including its DST offset), not today's offset.
fn stamp(second: u64, full: bool) -> String {
    let Some(ms) = i64::try_from(second).ok().and_then(|x| x.checked_mul(1000)) else {
        return format!("Unix {second}");
    };
    let t = rune::time::LocalTime::at(ms);
    if !full {
        return format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second);
    }
    let offset = t.offset.unsigned_abs();
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC{}{:02}:{:02}",
        t.year,
        t.month,
        t.day,
        t.hour,
        t.minute,
        t.second,
        if t.offset < 0 { '-' } else { '+' },
        offset / 3600,
        offset / 60 % 60
    )
}
fn host_scope(m: Metric) -> &'static str {
    match m {
        Metric::Cpu | Metric::Memory => "Host",
        Metric::Disk => "Eligible storage",
        Metric::Network => "Eligible interfaces",
    }
}
fn two(m: Metric, v: MetricReading) -> String {
    format!(
        "Bluebox {}  ·  {} {}",
        quantity(m, v.bluebox),
        host_scope(m),
        quantity(m, v.system)
    )
}
fn label(s: impl Into<String>, sz: f32, bold: bool, c: Color) -> El {
    text(s.into())
        .font(TextStyle::new(sz, if bold { 640. } else { 480. }))
        .color(c)
        .wrap()
}
fn act(
    key: impl Into<String>,
    name: impl Into<String>,
    selected: bool,
    enabled: bool,
    t: &tok::Theme,
    accent: Color,
    f: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let name = name.into();
    let item = el()
        .key(key.into())
        .role("button")
        .label(name.clone())
        .disabled(!enabled)
        .focusable(enabled)
        .focus_ring(2., 1., accent)
        .radius(5.)
        .h(27.)
        .px(6.)
        .center()
        .fill(if selected { t.hover } else { t.card })
        .border(1., if selected { accent } else { t.card_border })
        .child(label(
            name,
            12.,
            selected,
            if enabled { t.text } else { t.text_secondary },
        ));
    if enabled {
        item.hover_fill(t.hover).press_fill(t.press).on_press(f)
    } else {
        item
    }
}

fn cursor_second(start: u64, end: u64, step: u64, x: f32, width: f32) -> Option<u64> {
    if width <= 0. || !width.is_finite() || !x.is_finite() {
        return None;
    }
    let r = f64::from((x / width).clamp(0., 1.));
    Some(start + ((end.saturating_sub(start) / step) as f64 * r).round() as u64 * step)
}

struct Ink {
    owned: Color,
    host: Color,
    grid: Color,
    marker: Color,
}
struct Bounds {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    top: f64,
}
impl Bounds {
    fn x(&self, s: &Series, when: u64) -> f32 {
        self.x
            + self.w
                * ((when.saturating_sub(s.start)) as f64
                    / s.end.saturating_sub(s.start).max(1) as f64)
                    .clamp(0., 1.) as f32
    }
    fn y(&self, value: f64) -> f32 {
        self.y + self.h * (1. - (value / self.top.max(f64::MIN_POSITIVE)).clamp(0., 1.) as f32)
    }
}
/// Keep first/last and extrema in their original order for a contiguous subpixel column.
/// Missing samples always start new runs; reduction can never join the sides of a gap.
fn reduce_run(run: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    let mut start = 0;
    while start < run.len() {
        let x = run[start][0].floor();
        let mut end = start + 1;
        let (mut low, mut high) = (start, start);
        while end < run.len() && run[end][0].floor() == x {
            if run[end][1] < run[low][1] {
                low = end
            }
            if run[end][1] > run[high][1] {
                high = end
            }
            end += 1;
        }
        let mut indexes = [start, low, high, end - 1];
        indexes.sort_unstable();
        for (i, k) in indexes.into_iter().enumerate() {
            if i == 0 || k != indexes[i - 1] {
                out.push(run[k]);
            }
        }
        start = end;
    }
    out
}
fn flush_run(ink: Shape, path: &mut Vec<[f32; 2]>, color: Color, weight: f32) -> Shape {
    let next = match path.as_slice() {
        [] => ink,
        [[x, y]] => ink.rect(
            [
                x - weight * 0.6,
                y - weight * 0.6,
                weight * 1.2,
                weight * 1.2,
            ],
            color,
        ),
        v => ink.stroke(reduce_run(v), weight, color),
    };
    path.clear();
    next
}
fn draw_trace(mut ink: Shape, s: &Series, b: &Bounds, host: bool, color: Color) -> Shape {
    let mut path = Vec::new();
    let mut prev = None;
    let weight = if host { 1.5 } else { 2.1 };
    let idx = usize::from(host);
    // Partial minute means are points, not continuous lines. Keep both extrema per pixel without
    // joining separate observations. Detailed values and navigation still use all buckets.
    let mut sparse = vec![None::<(f32, f32)>; b.w.ceil().clamp(1., 4096.) as usize + 1];
    for p in &s.points {
        let v = if host { p.mean.system } else { p.mean.bluebox };
        let full = u64::from(p.coverage[idx]) == s.step;
        if v.is_none() || !full || prev.and_then(|t: u64| t.checked_add(s.step)) != Some(p.at) {
            ink = flush_run(ink, &mut path, color, weight);
        }
        if let Some(v) = v {
            let x = b.x(s, p.at);
            let y = b.y(v);
            if full {
                path.push([x, y]);
            } else {
                let i = (((x - b.x) / b.w) * (sparse.len() - 1) as f32).round() as usize;
                let slot = &mut sparse[i];
                *slot = Some(slot.map_or((y, y), |(a, z)| (a.min(y), z.max(y))));
            }
        }
        prev = full.then_some(p.at);
    }
    ink = flush_run(ink, &mut path, color, weight);
    let denom = (sparse.len() - 1) as f32;
    for (idx, pt) in sparse.into_iter().enumerate() {
        if let Some((a, z)) = pt {
            let x = b.x + b.w * idx as f32 / denom;
            ink = ink.rect(
                [
                    x - weight * 0.6,
                    a - weight * 0.6,
                    weight * 1.2,
                    weight * 1.2,
                ],
                color,
            );
            if (a - z).abs() > 1. {
                ink = ink.rect(
                    [
                        x - weight * 0.6,
                        z - weight * 0.6,
                        weight * 1.2,
                        weight * 1.2,
                    ],
                    color,
                );
            }
        }
    }
    ink
}
fn chart(
    m: Metric,
    s: Rc<Series>,
    cursor: Option<u64>,
    marks: ChartMarks,
    large: bool,
    t: &tok::Theme,
    accent: Color,
) -> El {
    let (start, end, step) = (s.start, s.end, s.step);
    let ink = Ink {
        owned: accent,
        host: t.text_secondary,
        grid: t.separator,
        marker: t.text,
    };
    let has_observations = !s.points.is_empty();
    let ChartMarks {
        peaks: markers,
        threshold,
        top,
    } = marks;
    let scale_label = format!("Scale: 0 to {}", quantity(m, Some(top)));
    let chart=canvas_with(move |[w,h],_|{
        let mut shape=Shape::new();
        if w<=5. || h<=5.{return shape}
        let b=Bounds{x:2.,y:2.,w:w-4.,h:h-4.,top};
        for fraction in [0.,0.5,1.]{let y=b.y+fraction*b.h;shape=shape.segment([b.x,y],[b.x+b.w,y],0.7,LineCap::Butt,ink.grid);}
        if let Some(cut)=threshold{let y=b.y(cut);let mut x=b.x;
            while x<b.x+b.w{shape=shape.segment([x,y],[(x+3.).min(b.x+b.w),y],0.8,LineCap::Butt,ink.host);x+=7.;}}
        shape=draw_trace(shape,&s,&b,true,ink.host);shape=draw_trace(shape,&s,&b,false,ink.owned);
        for peak in markers.iter(){
            let when=peak.second-peak.second%step;let x=b.x(&s,when);let y=b.y(peak.value);
            if let Some(v)=s.at(when).and_then(|p|p.mean.bluebox){shape=shape.segment([x,b.y(v)],[x,y],0.8,LineCap::Butt,ink.owned);}
            shape=shape.rect([x-1.8,y-1.8,3.6,3.6],ink.marker);
        }
        if let Some(when)=cursor.filter(|v|*v>=start && *v<=end){let x=b.x(&s,when);shape=shape.segment([x,b.y],[x,b.y+b.h],1.,LineCap::Butt,ink.marker);}
        shape
    }).key(format!("info-plot-{}",id(m))).w_full().h(if large{135.}else{49.})
        .role("img").label(format!("{} chart: blue Bluebox process trace, muted {} trace. Missing observations are gaps. Inspect the numerical values below.", m.name(), host_scope(m)))
        .on_pointer_move_local(move |s:&mut State,p,_|{
            if has_observations && let Some(at)=cursor_second(start,end,step,p.x-2.,p.w-4.) {s.info.set_hover(m,at);}
        })
        .hover_tracks_bounds()
        .on_hover_change(move |s:&mut State,inside,_|{
            if !inside && s.info.hover_at(m).is_some() {
                s.info.clear_hover();
            }
        });
    if large {
        col()
            .w_full()
            .child(label(scale_label, 11., false, t.text_secondary))
            .child(chart)
    } else {
        chart.on_press(move |s: &mut State, tx: &mut Tx| {
            s.info.open(m);
            tx.focus_when_shown("info-back", true);
        })
    }
}
fn axis(s: &Series, t: &tok::Theme) -> El {
    let show = |t: u64| {
        if s.step == 1 {
            stamp(t, false)
        } else {
            let wall =
                rune::time::LocalTime::at(i64::try_from(t).unwrap_or(0).saturating_mul(1000));
            format!(
                "{:02}-{:02} {:02}:{:02}",
                wall.month, wall.day, wall.hour, wall.minute
            )
        }
    };
    row()
        .w_full()
        .justify_between()
        .child(label(
            if s.points.is_empty() {
                String::new()
            } else {
                show(s.start)
            },
            10.,
            false,
            t.text_secondary,
        ))
        .child(label(
            if s.points.is_empty() {
                "No observations".into()
            } else {
                show(s.end)
            },
            10.,
            false,
            t.text_secondary,
        ))
}
fn card(s: &State, m: Metric, t: &tok::Theme, accent: Color) -> El {
    let series = Rc::new(s.history.query(m, s.info.short));
    let at = s
        .info
        .hover_at(m)
        .filter(|t| *t >= series.start && *t <= series.end);
    let selected = at.or_else(|| series.points.last().map(|p| p.at));
    let shown = selected.and_then(|t| series.at(t));
    let reading = shown.map_or_else(|| two(m, MetricReading::default()), |p| two(m, p.mean));
    let note = match (at, shown) {
        (Some(when), None) => format!("{}  ·  Not sampled", stamp(when, false)),
        (Some(when), Some(_)) => format!("{} local", stamp(when, false)),
        (None, _) => format!("Window mean: {}", two(m, series.average())),
    };
    col()
        .key(format!("info-{}", id(m)))
        .role("button")
        .label(format!("Expand {} history", m.name()))
        .focusable(true)
        .focus_ring(2., 1., accent)
        .hover_fill(t.hover)
        .fill(t.card)
        .border(1., t.card_border)
        .radius(8.)
        .px(11.)
        .py(7.)
        .min_w(0.)
        .gap(2.)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.info.open(m);
            tx.focus_when_shown("info-back", true);
        })
        .child(
            row()
                .w_full()
                .justify_between()
                .child(label(m.name(), 15., true, t.text))
                .child(label("Expand", 11., false, accent)),
        )
        .child(label(reading, 13., true, t.text).key(format!("info-{}-reading", id(m))))
        .child(chart(
            m,
            series.clone(),
            at,
            ChartMarks::new(&series, vec![], None),
            false,
            t,
            accent,
        ))
        .child(axis(&series, t))
        .child(label(note, 11., false, t.text_secondary))
}

fn nearby(series: &Series, at: Option<u64>, forward: bool) -> Option<u64> {
    let points = &series.points;
    if points.is_empty() {
        return None;
    }
    let current = at.unwrap_or(series.end);
    if forward {
        let index = points.partition_point(|p| p.at <= current);
        Some(points[index % points.len()].at)
    } else {
        let index = points.partition_point(|p| p.at < current);
        Some(
            points[if index == 0 {
                points.len() - 1
            } else {
                index - 1
            }]
            .at,
        )
    }
}
fn cycle_event(events: &[Event], chosen: Option<u64>, forward: bool) -> Option<Event> {
    let n = events.len();
    if n == 0 {
        return None;
    }
    let j = chosen.and_then(|t| events.binary_search_by_key(&t, |e| e.peak.second).ok());
    let index = if forward {
        j.map_or(0, |i| (i + 1) % n)
    } else {
        j.map_or(n - 1, |i| (i + n - 1) % n)
    };
    Some(events[index])
}
fn choose_spike(info: &mut InfoState, m: Metric, step: u64, e: Event) {
    info.clear_hover();
    info.inspect = Some((m, e.peak.second - e.peak.second % step));
    info.spike = Some(e.peak.second);
}
fn details(s: &State, m: Metric, t: &tok::Theme, accent: Color) -> El {
    let range = s.info.range();
    let data = s.info.window(&s.history, m);
    let series = &data.series;
    let step = series.step;
    let events = &data.events;
    let chosen_idx = s
        .info
        .spike
        .and_then(|when| events.binary_search_by_key(&when, |e| e.peak.second).ok());
    let chosen = chosen_idx.map(|i| events[i]);
    let in_window = |x: &u64| *x >= series.start && *x <= series.end;
    let pinned = s.info.inspect_at(m).filter(in_window);
    let hover = s.info.hover_at(m).filter(in_window);
    let cursor = hover.or(pinned);
    let latest = series.points.last().map(|p| p.at);
    let point = cursor.or(latest);
    // Hover only previews; keyboard navigation continues from the selected sample (or latest).
    let navigation_at = pinned.or(latest);
    let reading = if let Some(e) = chosen.filter(|_| hover.is_none()) {
        format!(
            "Peak at {}  ·  {}",
            stamp(e.peak.second, true),
            two(
                m,
                MetricReading {
                    bluebox: Some(e.peak.value),
                    system: e.peak.system
                }
            )
        )
    } else if let Some(when) = point {
        match series.at(when) {
            None => format!(
                "{}  ·  Not sampled. Both readings unavailable.",
                stamp(when, true)
            ),
            Some(p) if step == 60 => format!(
                "{} minute mean  ·  {}  ·  Seconds measured: Bluebox {}/60, Host {}/60",
                stamp(p.at, true),
                two(m, p.mean),
                p.coverage[0],
                p.coverage[1]
            ),
            Some(p) => format!("{}  ·  {}", stamp(when, true), two(m, p.mean)),
        }
    } else {
        "No observations in this window.".into()
    };
    let last = series.points.last().map(|p| p.mean).unwrap_or_default();
    let peak = data.peak;
    let current = if step == 1 {
        "Latest observation"
    } else {
        "Latest minute mean"
    };
    let mut body = col().w_full().gap(7.);
    body = body
        .child(label(
            format!("{current}: {}", two(m, last)),
            14.,
            true,
            t.text,
        ))
        .child(label(
            format!("Observed window mean: {}", two(m, data.average)),
            12.,
            false,
            t.text_secondary,
        ));
    if let Some(p) = peak {
        body = body.child(label(
            format!(
                "Highest measured Bluebox {}  ·  Host at that instant {}  ·  {}",
                quantity(m, Some(p.value)),
                quantity(m, p.system),
                stamp(p.second, true)
            ),
            12.,
            false,
            t.text_secondary,
        ));
    }
    body = body
        .child(chart(
            m,
            series.clone(),
            cursor,
            data.ink.clone(),
            true,
            t,
            accent,
        ))
        .child(axis(&series, t));
    let prev = nearby(series, navigation_at, false);
    let next = nearby(series, navigation_at, true);
    let samples = row()
        .gap(6.)
        .child(act(
            "info-prev-sample",
            "Previous sample",
            false,
            prev.is_some(),
            t,
            accent,
            move |s, _| {
                if let Some(x) = prev {
                    s.info.set_cursor(m, x)
                }
            },
        ))
        .child(act(
            "info-next-sample",
            "Next sample",
            false,
            next.is_some(),
            t,
            accent,
            move |s, _| {
                if let Some(x) = next {
                    s.info.set_cursor(m, x)
                }
            },
        ));
    body = body
        .child(label("Inspect observation", 13., true, t.text))
        .child(label(reading, 13., false, t.text).key("info-inspector"))
        .child(samples);
    let count = events.len();
    let mut rule = match m.threshold() {
        None => "Spike count unavailable: no effective guest memory budget.".into(),
        Some(threshold) if data.peak.is_none() => format!(
            "Spike count unavailable: no attributable observations (threshold {}).",
            quantity(m, Some(threshold))
        ),
        Some(threshold) => format!(
            "{count} observed spike{}  ·  Bluebox ≥ {}. Adjacent {} grouped.",
            if count == 1 { "" } else { "s" },
            quantity(m, Some(threshold)),
            if step == 1 { "seconds" } else { "minutes" }
        ),
    };
    if range == Range::Week && count > 0 {
        rule.push_str(" One marker per two hours; navigation includes all events.");
    }
    body = body.child(label(rule, 13., true, t.text).key("info-spikes"));
    if count > 0 {
        let key = chosen.map(|e| e.peak.second);
        let prev = cycle_event(&events, key, false);
        let next = cycle_event(&events, key, true);
        let mut nav = row()
            .gap(6.)
            .child(act(
                "info-prev-spike",
                "Previous spike",
                false,
                true,
                t,
                accent,
                move |s, _| {
                    if let Some(e) = prev {
                        choose_spike(&mut s.info, m, step, e)
                    }
                },
            ))
            .child(act(
                "info-next-spike",
                "Next spike",
                false,
                true,
                t,
                accent,
                move |s, _| {
                    if let Some(e) = next {
                        choose_spike(&mut s.info, m, step, e)
                    }
                },
            ));
        if let Some(at) = chosen_idx {
            nav = nav.child(label(
                format!("{} / {}", at + 1, count),
                12.,
                false,
                t.text_secondary,
            ));
        }
        body = body.child(nav);
    }
    body
}
fn short_ranges(s: &State, t: &tok::Theme, accent: Color) -> El {
    let mut strip =
        row()
            .gap(5.)
            .items_center()
            .child(label("Window", 12., false, t.text_secondary));
    if s.info.expanded.is_some() {
        let r = s.info.long;
        strip = strip.child(act(
            "info-range-live",
            format!("Recent {}", s.info.short.label()),
            r.is_none(),
            true,
            t,
            accent,
            |s, _| s.info.change_range(None, true),
        ));
        for item in Range::LONG {
            strip = strip.child(act(
                format!("info-range-{}", item.label()),
                item.label(),
                r == Some(item),
                true,
                t,
                accent,
                move |s, _| s.info.change_range(Some(item), true),
            ));
        }
    } else {
        for item in Range::SHORT {
            strip = strip.child(act(
                format!("info-range-{}", item.label()),
                item.label(),
                s.info.short == item,
                true,
                t,
                accent,
                move |s, _| s.info.change_range(Some(item), false),
            ));
        }
    }
    strip
}
pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = s.dark(cx.system_dark());
    let t = tok::theme(dark);
    let accent = oklch(if dark { 0.79 } else { 0.48 }, 0.14, 256.);
    let wide = cx.window_size().0 >= 680.;
    let title = s
        .info
        .expanded
        .map(|m| format!("{} history", m.name()))
        .unwrap_or_else(|| "Resources".into());
    let mut heading = row().w_full().gap(6.).items_center();
    if s.info.expanded.is_some() {
        heading = heading.child(act(
            "info-back",
            "Back",
            false,
            true,
            &t,
            accent,
            |s, tx| {
                s.info.collapse_and_restore(tx);
            },
        ));
    }
    let sampling_available = s.sampler_note.is_none();
    heading = heading
        .child(label(title, 19., true, t.text).key("info-title").grow(1.))
        .child(act(
            "info-refresh",
            if s.refresh_queued {
                "Queued"
            } else {
                "Refresh"
            },
            false,
            sampling_available && !s.info.paused,
            &t,
            accent,
            |s, tx| s.refresh_resources(tx),
        ))
        .child(act(
            "info-pause",
            if s.info.paused { "Resume" } else { "Pause" },
            s.info.paused,
            sampling_available,
            &t,
            accent,
            |s, _| s.toggle_sampling(),
        ));
    let mut content = col()
        .w_full()
        .px(12.)
        .py(9.)
        .gap(7.)
        .child(heading.key("info-heading"))
        .child(short_ranges(s, &t, accent).key("info-ranges"));
    content=content.child(row().key("info-legend").gap(12.)
        .child(label("● Bluebox process",12.,true,accent)).child(label("● Host scope by metric",12.,false,t.text_secondary)))
        .child(label("No Bluebox-managed VM is attached. The host storage and network traces cover eligible driver-backed devices and interfaces only. Bluebox network usage is unavailable.",11.,false,t.text_secondary).key("info-scopes"));
    if let Some(note) = s.sampler_note {
        content = content.child(label(note, 12., true, t.text).key("info-sampler-note"));
    }
    if s.history.clock_epoch() > 0 {
        content = content.child(
            label(
                "The clock moved backward. Earlier observations were dropped.",
                12.,
                false,
                t.text_secondary,
            )
            .key("info-clock-note"),
        );
    }
    if let Some(when) = s.history.latest_second() {
        content = content.child(
            label(
                format!(
                    "{} · last observation {}. Gaps are not estimated.",
                    if s.info.paused {
                        "Paused"
                    } else {
                        "Session only"
                    },
                    stamp(when, true)
                ),
                11.,
                false,
                t.text_secondary,
            )
            .key("info-held-at"),
        );
    } else {
        content = content.child(
            label(
                "No observation yet. No past activity is generated.",
                12.,
                false,
                t.text_secondary,
            )
            .key("info-held-at"),
        );
    }
    if let Some(m) = s.info.expanded {
        content = content.child(details(s, m, &t, accent).key("info-detail-pane"));
    } else {
        let mut overview = col().key("info-overview").w_full().gap(7.);
        if wide {
            for pair in Metric::ALL.chunks_exact(2) {
                overview = overview.child(
                    row()
                        .key(format!("info-row-{}", id(pair[0])))
                        .w_full()
                        .gap(8.)
                        .child(card(s, pair[0], &t, accent).flex_basis(0.).grow(1.))
                        .child(card(s, pair[1], &t, accent).flex_basis(0.).grow(1.)),
                );
            }
        } else {
            for m in Metric::ALL {
                overview = overview.child(card(s, m, &t, accent).w_full());
            }
        }
        overview = overview
            .child(el().w_full().h(1.).fill(t.separator))
            .child(label("Machine & connections", 15., true, t.text))
            .child(
                label(
                    format!(
                        "Host · {} / {}",
                        std::env::consts::OS,
                        std::env::consts::ARCH
                    ),
                    12.,
                    false,
                    t.text_secondary,
                )
                .key("machine-host"),
            )
            .child(
                label(
                    format!(
                        "KVM access at launch: {} (access only, not VM readiness)",
                        s.desktop.kvm()
                    ),
                    12.,
                    false,
                    t.text_secondary,
                )
                .key("machine-kvm"),
            )
            .child(
                label(
                    format!("Runtime: {} · Viewer detached", s.desktop.service_status()),
                    12.,
                    false,
                    t.text_secondary,
                )
                .key("machine-runtime"),
            )
            .child(
                label(
                    format!(
                        "iMessage: {} · delivery unverified",
                        s.desktop.messaging_status()
                    ),
                    12.,
                    false,
                    t.text_secondary,
                )
                .key("machine-messaging"),
            )
            .child(
                label("FaceTime: unavailable", 12., false, t.text_secondary).key("machine-calls"),
            )
            .child(label(
                "No guest identity, uptime or active port has been observed.",
                12.,
                false,
                t.text_secondary,
            ))
            .child(row().child(act(
                "info-settings",
                "Open Settings",
                false,
                true,
                &t,
                accent,
                |s, _| s.select_tab(bluebox::desktop::Tab::Settings),
            )));
        content = content.child(overview);
    }
    col()
        .key("info-scroll")
        .role("region")
        .label("Resources")
        .w_full()
        .grow(1.)
        .flex_basis(0.)
        .min_h(0.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(content)
}
#[cfg(test)]
mod tests {
    use super::*;
    use bluebox::history::{History, Observation};
    fn ledger() -> History {
        let mut h = History::default();
        for t in [900u64, 901, 913] {
            h.record(Observation {
                captured_at: std::time::UNIX_EPOCH + std::time::Duration::from_secs(t),
                readings: [MetricReading {
                    bluebox: Some(48.),
                    system: None,
                }; 4],
            });
        }
        h
    }
    #[test]
    fn chart_cursor_never_substitutes_for_an_unobserved_second() {
        let s = ledger().query(Metric::Cpu, Range::Minute);
        let t = cursor_second(900, 920, 1, 20., 100.).unwrap();
        assert_eq!(t, 904);
        assert!(s.at(t).is_none());
        assert_eq!(cursor_second(900, 920, 1, 2., 0.), None);
    }
    #[test]
    fn keyboard_browsing_and_event_navigation_report_exact_time_and_scope() {
        let s = ledger().query(Metric::Cpu, Range::Minute);
        assert_eq!(nearby(&s, None, false), Some(901));
        assert_eq!(nearby(&s, Some(904), true), Some(913));
        assert_eq!(nearby(&s, Some(913), true), Some(900));
        let ev = s.events(36.);
        let mut info = InfoState::default();
        choose_spike(
            &mut info,
            Metric::Cpu,
            1,
            cycle_event(&ev, None, false).unwrap(),
        );
        assert_eq!(
            (info.spike, info.inspect),
            (Some(913), Some((Metric::Cpu, 913)))
        );
        assert_eq!(cycle_event(&ev, info.spike, true), Some(ev[0]));
        assert_eq!(quantity(Metric::Network, None), "Unavailable");
        assert_eq!(quantity(Metric::Network, Some(0.)), "0 B/s");
    }
    #[test]
    fn expansion_ranges_and_back_are_local_and_preserve_short_window_and_pause() {
        let mut info = InfoState {
            paused: true,
            ..Default::default()
        };
        info.change_range(Some(Range::FiveMinutes), false);
        info.open(Metric::Disk);
        info.change_range(Some(Range::Week), true);
        assert_eq!(info.range(), Range::Week);
        info.set_cursor(Metric::Disk, 1234);
        assert!(info.collapse());
        assert!(!info.collapse());
        assert_eq!(info.range(), Range::FiveMinutes);
        assert!(info.paused && info.inspect.is_none() && info.spike.is_none());
    }
    #[test]
    fn subpixel_render_keeps_ordered_extrema_without_altering_source() {
        let v = [
            [0., 9.],
            [0.1, 7.],
            [0.2, 1.],
            [0.3, 5.],
            [0.4, 14.],
            [0.5, 8.],
            [1., 11.],
        ];
        assert_eq!(reduce_run(&v), vec![v[0], v[2], v[4], v[5], v[6]]);
    }
    #[test]
    fn cursor_does_not_rebuild_history_and_leaving_the_pane_releases_it() {
        let mut history = ledger();
        let mut info = InfoState::default();
        info.open(Metric::Cpu);
        info.change_range(Some(Range::Week), true);
        let first = info.window(&history, Metric::Cpu);
        info.set_cursor(Metric::Cpu, 900);
        assert!(Rc::ptr_eq(&first, &info.window(&history, Metric::Cpu)));
        info.change_range(Some(Range::Hour), true);
        let second = info.window(&history, Metric::Cpu);
        assert!(!Rc::ptr_eq(&first, &second));
        history.record(Observation {
            captured_at: std::time::UNIX_EPOCH + std::time::Duration::from_secs(919),
            readings: [MetricReading::default(); 4],
        });
        assert!(!Rc::ptr_eq(&second, &info.window(&history, Metric::Cpu)));
        info.collapse();
        assert!(info.cached.borrow().is_none());
    }
    fn inert_info_window() -> rune::Runtime<State> {
        let mut runtime = rune::Runtime::new(
            State {
                history: ledger(),
                ..State::default()
            },
            crate::view,
            crate::shell::SIZE,
            rune::Env {
                system_dark: false,
                scale: 1.,
            },
        );
        runtime.set_system_reduced_motion(true);
        runtime.window_focus(true);
        runtime.frame(0.);
        runtime
    }

    fn shown(runtime: &rune::Runtime<State>, key: &str) -> String {
        runtime
            .elements()
            .into_iter()
            .find(|el| el.key.as_deref() == Some(key))
            .and_then(|el| el.text)
            .unwrap()
    }

    fn hover_cpu(runtime: &mut rune::Runtime<State>) {
        // The chart's center lies in the gap before second 900 (latest 913), not at a reading.
        let (x, y) = runtime.find("info-plot-cpu").unwrap();
        runtime.pointer_move(x, y);
        runtime.frame(0.016);
    }

    #[test]
    fn overview_hover_clears_on_chart_exit_window_exit_and_focus_loss() {
        let mut rt = inert_info_window();
        let key = "info-cpu-reading";
        let latest = shown(&rt, key);
        assert!(latest.contains("Bluebox 48.0%"));
        hover_cpu(&mut rt);
        assert!(shown(&rt, key).contains("Bluebox Unavailable"));
        let (x, y) = rt.find("info-refresh").unwrap();
        rt.pointer_move(x, y);
        rt.frame(0.016);
        assert_eq!(
            shown(&rt, key),
            latest,
            "leaving the chart must restore the live reading"
        );

        hover_cpu(&mut rt);
        assert!(shown(&rt, key).contains("Bluebox Unavailable"));
        rt.pointer_leave();
        rt.frame(0.016);
        assert_eq!(shown(&rt, key), latest, "leaving the window clears hover");

        hover_cpu(&mut rt);
        assert!(shown(&rt, key).contains("Bluebox Unavailable"));
        rt.window_focus(false);
        rt.frame(0.016);
        assert_eq!(
            shown(&rt, key),
            latest,
            "window blur clears hover even without a pointer move"
        );
        // Subsequent samples change the card instead of repainting the previously hovered gap.
        assert!(rt.state.history.record(Observation {
            captured_at: std::time::UNIX_EPOCH + std::time::Duration::from_secs(920),
            readings: [MetricReading {
                bluebox: Some(27.),
                system: Some(55.)
            }; 4],
        }));
        rt.invalidate();
        rt.frame(0.016);
        assert!(shown(&rt, key).contains("Bluebox 27.0%"));
    }

    #[test]
    fn expanded_hover_previews_exact_gap_without_changing_explicit_sample_or_spike() {
        let mut rt = inert_info_window();
        rt.click("info-cpu");
        rt.click("info-prev-spike");
        let chosen = shown(&rt, "info-inspector");
        assert!(chosen.starts_with("Peak at "));
        assert_eq!(rt.state.info.spike, Some(913));
        hover_cpu(&mut rt);
        assert!(shown(&rt, "info-inspector").contains("Not sampled"));
        assert_eq!(rt.state.info.spike, Some(913));
        rt.window_focus(false);
        rt.frame(0.016);
        assert_eq!(shown(&rt, "info-inspector"), chosen);

        rt.window_focus(true);
        rt.click("info-prev-sample");
        let pinned = shown(&rt, "info-inspector");
        assert_eq!(rt.state.info.inspect_at(Metric::Cpu), Some(901));
        assert!(rt.state.info.spike.is_none());
        hover_cpu(&mut rt);
        assert!(shown(&rt, "info-inspector").contains("Not sampled"));
        let (x, y) = rt.find("info-next-sample").unwrap();
        rt.pointer_move(x, y);
        rt.frame(0.016);
        assert_eq!(shown(&rt, "info-inspector"), pinned);
        rt.click("info-next-sample");
        assert_eq!(rt.state.info.inspect_at(Metric::Cpu), Some(913));
    }

    #[test]
    fn clock_epoch_replaces_cache_even_if_wall_timestamp_repeats() {
        let mut history = ledger();
        let mut info = InfoState::default();
        info.open(Metric::Cpu);
        info.change_range(Some(Range::Hour), true);
        let original = info.window(&history, Metric::Cpu);
        for second in [905, 913] {
            assert!(history.record_live(Observation {
                captured_at: std::time::UNIX_EPOCH + std::time::Duration::from_secs(second),
                readings: [MetricReading {
                    bluebox: Some(10.),
                    system: Some(12.)
                }; 4],
            }));
        }
        let corrected = info.window(&history, Metric::Cpu);
        assert!(!Rc::ptr_eq(&original, &corrected));
        assert_eq!(corrected.average.bluebox, Some(10.));
        assert_eq!(info.range(), Range::Hour);
    }
}
