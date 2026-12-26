//! Session counts and clocks: an invalid GPU session reports no GPU percentile.
//!
//! Split out of the protocol beside it so neither file outgrows the project's
//! line rule. Every name here is the one the browser module and the headless
//! example already call; the split moved code, not contracts.
use super::{judge, percentile, Verdict, CONDITIONING, MEASURED, WARMUP};

/// Who did the measuring, in the adapter's own words for itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hardware {
    pub adapter: String,
    pub driver: String,
    pub backend: &'static str,
}

impl From<&wgpu::AdapterInfo> for Hardware {
    fn from(info: &wgpu::AdapterInfo) -> Self {
        Self {
            adapter: info.name.clone(),
            driver: format!("{} {}", info.driver, info.driver_info)
                .trim()
                .to_owned(),
            backend: info.backend.to_str(),
        }
    }
}

/// How many leaves one level drew, over the measured frames. The bucket of
/// leaves no level drew has no tolerance of its own, so its deviation is
/// absent rather than zero: nothing was approximated, the leaf was not shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelCount {
    pub deviation_m: Option<f64>,
    pub instances_p50: u32,
}

/// One measured session, in the terms a reader of the evidence needs. Every
/// GPU percentile exists only on a valid verdict, so nothing in an invalid
/// record can be mistaken for a number that passed. The wall clock is the one
/// clock that is not the GPU's, and it is judged on its own series. Multisample
/// and caster counts describe the draw and survive every timing verdict.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub hardware: Hardware,
    pub conditioning: usize,
    pub warmup: usize,
    pub measured: usize,
    /// Samples actually kept, which is `measured` unless the session stopped.
    pub samples: usize,
    /// Samples a pixel the frames were drawn at: the multisample count, or one
    /// where the device would not multisample. Two records are comparable only
    /// at the same count, so every record carries it, valid or not.
    multisample: u32,
    /// Wood triangles and foliage instances submitted to the sun.
    casters: [u32; 2],
    /// The camera's and the sun's wood: the error scale its budget let it
    /// be drawn at, and its overrun bits, so a coarsened or cut view is never
    /// silent (fn-208).
    wood: [Option<(f64, u32)>; 2],
    verdict: Verdict,
    p50_ms: Option<f64>,
    p95_ms: Option<f64>,
    /// The selection compute pass, median and tail.
    selection: Option<[f64; 2]>,
    /// The sun's depth pass, median and tail. A frame that reused the map
    /// drawn before it costs nothing and counts as zero here (fn-246).
    shadow: Option<[f64; 2]>,
    /// How many measured frames reused the sun's map rather than drawing it.
    shadow_cached: usize,
    /// The wood's surfacing compute pass, median and tail (fn-208).
    surfacing: Option<[f64; 2]>,
    /// The three passes the tree costs together, per frame and then ranked:
    /// the pair of numbers the frame budget is spent on.
    total: Option<[f64; 2]>,
    levels: Vec<LevelCount>,
    /// Frame to frame on the host: median, tail, worst.
    wall: Option<[f64; 3]>,
    /// How many frame-to-frame waits those three are taken over. A wall
    /// window is a length of time, so the frames it came to are the display's
    /// answer rather than a constant, and the record says which.
    wall_frames: usize,
}

impl Report {
    /// The report of a session that ran, judged by its own samples. The
    /// samples are the vegetation pass; everything else is added onto it.
    pub fn measured(hardware: Hardware, samples: &[f64]) -> Self {
        let verdict = judge(samples);
        let percentiles = verdict.is_valid().then(|| ranked(samples, [0.5, 0.95]));
        Self {
            samples: samples.len(),
            p50_ms: percentiles.map(|pair| pair[0]),
            p95_ms: percentiles.map(|pair| pair[1]),
            verdict,
            ..Self::blank(hardware)
        }
    }

    /// The report of a session that could not run at all.
    pub fn unavailable(hardware: Hardware, reason: impl Into<String>) -> Self {
        Self {
            verdict: Verdict::Unavailable(reason.into()),
            ..Self::blank(hardware)
        }
    }

    /// The report of a session whose quiet window did not hold (cut short or
    /// disturbed by outside GPU work): carries no percentiles and says why.
    pub fn contended(hardware: Hardware, reason: impl Into<String>) -> Self {
        Self {
            verdict: Verdict::Contended(reason.into()),
            ..Self::blank(hardware)
        }
    }

    /// States how many samples a pixel the frames were drawn at. Not a
    /// measurement and so not judged: it is what the measurement was taken
    /// under, and an unavailable session states it too.
    pub fn with_multisample(mut self, multisample: u32) -> Self {
        self.multisample = multisample;
        self
    }

    /// Adds what the other passes of a frame cost - the selection pass, the
    /// sun's depth pass and the wood's surfacing - and what all four came to
    /// together. Each pass
    /// stands on its own account: a pair no pass wrote reads as a zero rather
    /// than a duration and is refused, and a refused pass takes only itself and
    /// the total with it. The frame's own verdict judges the frame.
    ///
    /// `cached` says, frame by frame, whether the sun's map was reused rather
    /// than drawn (fn-246). Such a frame's shadow costs exactly nothing,
    /// whatever its pair read, and is counted apart; it is a measurement of
    /// zero, never an unwritten pair, and only a drawn map's pair is judged.
    pub fn with_passes(
        mut self,
        vegetation: &[f64],
        selection: &[f64],
        shadow: &[f64],
        surfacing: &[f64],
        cached: &[bool],
    ) -> Self {
        if !self.verdict.is_valid() {
            return self;
        }
        let measured = |samples: &[f64]| {
            (durations(samples) && samples.len() == vegetation.len())
                .then(|| ranked(samples, [0.5, 0.95]))
        };
        self.selection = measured(selection);
        self.surfacing = measured(surfacing);
        let drawn: Vec<f64> = shadow
            .iter()
            .zip(cached)
            .filter(|(_, reused)| !**reused)
            .map(|(sample, _)| *sample)
            .collect();
        let shadow: Vec<f64> = shadow
            .iter()
            .zip(cached)
            .map(|(sample, reused)| if *reused { 0.0 } else { *sample })
            .collect();
        let accounted = shadow.len() == vegetation.len() && cached.len() == shadow.len();
        self.shadow_cached = cached.iter().filter(|reused| **reused).count();
        self.shadow = (accounted && (drawn.is_empty() || durations(&drawn)))
            .then(|| ranked(&shadow, [0.5, 0.95]));
        if self.selection.is_none() || self.shadow.is_none() || self.surfacing.is_none() {
            return self;
        }
        let total: Vec<f64> = (0..vegetation.len())
            .map(|frame| vegetation[frame] + selection[frame] + shadow[frame] + surfacing[frame])
            .collect();
        self.total = Some(ranked(&total, [0.5, 0.95]));
        self
    }

    /// The scale and overrun the camera's and the sun's wood were drawn at.
    pub fn with_wood(mut self, camera: Option<(f64, u32)>, sun: Option<(f64, u32)>) -> Self {
        self.wood = [camera, sun];
        self
    }

    /// Geometry submitted to the sun, even when no clock was available.
    pub fn with_casters(mut self, triangles: u32, instances: u32) -> Self {
        self.casters = [triangles, instances];
        self
    }

    /// Adds what each level drew, as the median over the measured frames. One
    /// entry per level, coarsest first, and last the bucket of leaves no level
    /// drew. A frame whose readback disagrees with the ladder adds nothing:
    /// a partial count is not a count.
    pub fn with_levels(mut self, deviations: &[f64], frames: &[Vec<u32>]) -> Self {
        let wanted = deviations.len() + 1;
        if !self.verdict.is_valid()
            || frames.is_empty()
            || frames.iter().any(|frame| frame.len() != wanted)
        {
            return self;
        }
        self.levels = (0..wanted)
            .map(|level| {
                let counts: Vec<f64> = frames.iter().map(|f| f64::from(f[level])).collect();
                LevelCount {
                    deviation_m: deviations.get(level).copied(),
                    instances_p50: ranked(&counts, [0.5])[0].round() as u32,
                }
            })
            .collect();
        self
    }

    /// Adds the frame-to-frame wall clock of an orbit session: how long the
    /// host waited between one measured frame and the next, and over how many
    /// frames.
    ///
    /// This is the host's own clock and not the GPU's, so it stands on its own
    /// account rather than on the verdict beside it: a session that could not
    /// be timed at all still kept a cadence, and on a page that cadence is the
    /// frame rate a viewer saw. A series that is not durations is still
    /// refused, here as everywhere.
    pub fn with_wall(mut self, samples: &[f64]) -> Self {
        if !durations(samples) {
            return self;
        }
        let [median, tail] = ranked(samples, [0.5, 0.95]);
        let worst = samples.iter().copied().fold(f64::MIN, f64::max);
        self.wall = Some([median, tail, worst]);
        self.wall_frames = samples.len();
        self
    }

    fn blank(hardware: Hardware) -> Self {
        Self {
            hardware,
            conditioning: CONDITIONING,
            warmup: WARMUP,
            measured: MEASURED,
            samples: 0,
            multisample: 1,
            casters: [0; 2],
            wood: [None; 2],
            verdict: Verdict::Valid,
            p50_ms: None,
            p95_ms: None,
            selection: None,
            shadow: None,
            shadow_cached: 0,
            surfacing: None,
            total: None,
            levels: Vec::new(),
            wall: None,
            wall_frames: 0,
        }
    }

    pub fn verdict(&self) -> &Verdict {
        &self.verdict
    }

    /// How many samples a pixel the measured frames carried.
    pub fn multisample(&self) -> u32 {
        self.multisample
    }

    /// The median measured vegetation pass, milliseconds, on a valid session
    /// only.
    pub fn p50_ms(&self) -> Option<f64> {
        self.p50_ms
    }

    /// The p95 measured vegetation pass, milliseconds, on a valid session only.
    pub fn p95_ms(&self) -> Option<f64> {
        self.p95_ms
    }

    /// The median surfacing pass, milliseconds.
    pub fn surfacing_p50_ms(&self) -> Option<f64> {
        self.surfacing.map(|pair| pair[0])
    }

    /// The median selection pass, milliseconds.
    pub fn selection_p50_ms(&self) -> Option<f64> {
        self.selection.map(|pair| pair[0])
    }

    /// The median shadow pass, milliseconds. The number the sun's own budget is
    /// read against its baseline.
    pub fn shadow_p50_ms(&self) -> Option<f64> {
        self.shadow.map(|pair| pair[0])
    }

    /// How many measured frames reused the sun's map, each counted as zero
    /// in the shadow pass's numbers.
    pub fn shadow_cached(&self) -> usize {
        self.shadow_cached
    }

    /// The p95 shadow pass, milliseconds.
    pub fn shadow_p95_ms(&self) -> Option<f64> {
        self.shadow.map(|pair| pair[1])
    }

    /// The median of the three passes together, which is what the hero budget
    /// is judged on.
    pub fn total_p50_ms(&self) -> Option<f64> {
        self.total.map(|pair| pair[0])
    }

    /// The median frame-to-frame wall time of an orbit session.
    pub fn wall_p50_ms(&self) -> Option<f64> {
        self.wall.map(|three| three[0])
    }

    /// The worst frame-to-frame wall time of an orbit session.
    pub fn wall_max_ms(&self) -> Option<f64> {
        self.wall.map(|three| three[2])
    }

    /// What each level drew, median over the measured frames, the unseen
    /// bucket last. Empty unless the session both ran and read the counters.
    pub fn levels(&self) -> &[LevelCount] {
        &self.levels
    }

    /// The record as it is committed to the evidence. Absent percentiles are
    /// absent keys, never zeroes. The fields fn-22's records carry keep their
    /// names, their order and their formatting; everything this spec adds
    /// follows them.
    pub fn to_json(&self) -> String {
        let mut fields = vec![
            format!("\"adapter\": {}", quote(&self.hardware.adapter)),
            format!("\"driver\": {}", quote(&self.hardware.driver)),
            format!("\"backend\": {}", quote(self.hardware.backend)),
            format!("\"conditioning\": {}", self.conditioning),
            format!("\"warmup\": {}", self.warmup),
            format!("\"measured\": {}", self.measured),
            format!("\"samples\": {}", self.samples),
            format!("\"verdict\": {}", quote(self.verdict.name())),
        ];
        if let Some(reason) = self.verdict.reason() {
            fields.push(format!("\"reason\": {}", quote(reason)));
        }
        if let (Some(median), Some(tail)) = (self.p50_ms, self.p95_ms) {
            fields.push(format!("\"p50_ms\": {median:.4}"));
            fields.push(format!("\"p95_ms\": {tail:.4}"));
        }
        if let Some([median, tail]) = self.selection {
            fields.push(format!("\"selection_p50_ms\": {median:.4}"));
            fields.push(format!("\"selection_p95_ms\": {tail:.4}"));
        }
        if let Some([median, tail]) = self.shadow {
            fields.push(format!("\"shadow_p50_ms\": {median:.4}"));
            fields.push(format!("\"shadow_p95_ms\": {tail:.4}"));
            fields.push(format!("\"shadow_cached\": {}", self.shadow_cached));
        }
        if let Some([median, tail]) = self.surfacing {
            fields.push(format!("\"surfacing_p50_ms\": {median:.4}"));
            fields.push(format!("\"surfacing_p95_ms\": {tail:.4}"));
        }
        if let Some([median, tail]) = self.total {
            fields.push(format!("\"total_p50_ms\": {median:.4}"));
            fields.push(format!("\"total_p95_ms\": {tail:.4}"));
        }
        if !self.levels.is_empty() {
            fields.push(format!("\"levels\": [\n    {}\n  ]", self.levels_json()));
        }
        // What the frames were drawn at, last: it qualifies every number above
        // it, and the fields fn-22's records carry keep their own order.
        fields.push(format!("\"multisample\": {}", self.multisample));
        if let Some([median, tail, worst]) = self.wall {
            fields.push(format!("\"wall_frames\": {}", self.wall_frames));
            fields.push(format!("\"wall_p50_ms\": {median:.4}"));
            fields.push(format!("\"wall_p95_ms\": {tail:.4}"));
            fields.push(format!("\"wall_max_ms\": {worst:.4}"));
        }
        fields.push(format!("\"caster_triangles\": {}", self.casters[0]));
        fields.push(format!("\"caster_instances\": {}", self.casters[1]));
        for (name, wood) in ["wood", "sun_wood"].into_iter().zip(self.wood) {
            if let Some((scale, overrun)) = wood {
                fields.push(format!("\"{name}_scale\": {scale}"));
                fields.push(format!("\"{name}_overrun\": {overrun}"));
            }
        }
        format!("{{\n  {}\n}}\n", fields.join(",\n  "))
    }

    fn levels_json(&self) -> String {
        self.levels
            .iter()
            .map(|level| {
                let deviation = level
                    .deviation_m
                    .map_or("null".to_owned(), |metres| format!("{metres:.6}"));
                format!(
                    "{{ \"deviation_m\": {deviation}, \"instances_p50\": {} }}",
                    level.instances_p50
                )
            })
            .collect::<Vec<_>>()
            .join(",\n    ")
    }
}

/// The named percentiles of a series, each by nearest rank.
fn ranked<const N: usize>(samples: &[f64], fractions: [f64; N]) -> [f64; N] {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    fractions.map(|fraction| percentile(&sorted, fraction))
}

/// Whether every sample in a series is a length of time. A pass that never ran
/// resolves to a pair of zeroes and arrives here as one.
fn durations(samples: &[f64]) -> bool {
    !samples.is_empty() && samples.iter().all(|s| s.is_finite() && *s > 0.0)
}

/// A JSON string literal. Adapter and driver names are the platform's words,
/// so they are escaped rather than trusted.
fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if control < ' ' => out.push_str(&format!("\\u{:04x}", control as u32)),
            ordinary => out.push(ordinary),
        }
    }
    out.push('"');
    out
}
