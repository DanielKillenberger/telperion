use super::{lamina::Lamina, levels, outline, range, LeafShare, Level};
use crate::catalogue::{bounded, input, tuned, Blend, Bounds, Dial, Site};
use crate::{math::Vec3, Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoliageUnit {
    Leaf,
    Needle,
}

/// Geometry of one biological unit, excluding its petiole or woody peg.
#[derive(Debug, Clone, PartialEq)]
pub struct AnatomyGeometry {
    pub unit: FoliageUnit,
    /// Envelope, axial lobes and fine margin controls for the coverage field.
    pub outline: [f32; 12],
    pub vertices: std::ops::Range<usize>,
    /// Offsets into Element::indices, not triangle numbers.
    pub indices: std::ops::Range<usize>,
    /// Vertex ranges at successive transverse sections, base to tip.
    pub sections: Vec<std::ops::Range<usize>>,
    /// How much leaf the mesh stands for.
    pub share: LeafShare,
    /// How many blades one placement bears: 1, and by degree the small ones a
    /// leaflet divides into.
    pub blades: f32,
}

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct ElementParams in "/element" {
        /// Metres of petiole or woody peg below the blade, excluded from unit
        /// dimensions. Every element carries one.
        pub connector_length: f64 = "connectorLength" "m" Bounds::closed(1e-6, 1e3) => [Plan] {
            wire: 1,
            applies: "`card`",
            note: "At most `length` and at least 1e-6, refused by name (`foliage connector \
                length`) in `build_element`; a card carries none.",
            dial: tuned("connector_length", "the metres of stalk below the blade",
                [1e-06, 0.0325], [0.005, 0.01], "capped").span([1e-06, 0.0325])
                .cap("ceiling capped: the generator validates only a floor here (1e-6; its \
                    ceiling is the leaf's own length, another row), so there is no validated \
                    ceiling to widen to; the ceiling stays at the preset span until the \
                    generator authors one"),
        },
        /// Blade/needle longitudinal extent, excluding connector, in metres.
        pub length: f64 = "length" "m" Bounds::closed(1e-4, 1e3) => [Plan] {
            wire: 62,
            check: input(Site::Leaf, 0, "leaf length"),
            dial: bounded("leaf_length", "the blade's length in metres, excluding its stalk",
                [0.025, 0.05]).span([0.0001, 0.171]),
        },
        /// The greatest width of the blade's outline in metres, across the
        /// midrib. A coarse mesh is drawn a little wider, so that it covers what
        /// the outline does. Raising it makes every leaf broader.
        pub width: f64 = "width" "m" Bounds::closed(1e-4, 1e3) => [Plan] {
            wire: 63,
            check: input(Site::Leaf, 1, "leaf width"),
            dial: bounded("leaf_width", "the blade's greatest width in metres",
                [0.015, 0.03]).span([0.0001, 0.11175]),
        },
        /// Where the blade is widest, as a share of the way from its base to
        /// its tip. Raising it carries the widest point toward the tip.
        pub widest_at: f64 = "widestAt" "share of the blade" Bounds::closed(0.05, 0.95) => [Plan, Draw] {
            wire: 64,
            check: input(Site::Leaf, 2, "leaf widest point"),
            applies: "`card`",
            dial: bounded("leaf_widest_at", "where the blade is widest, from its base at nought \
                to its tip at one", [0.15, 0.3]),
        },
        /// How fast the blade fills out above its stalk. Raising it draws the
        /// base in, so the leaf reads wedge-shaped rather than rounded.
        pub base_fullness: f64 = "baseFullness" "-" Bounds::closed(0.2, 8.0) => [Plan, Draw] {
            wire: 65,
            check: input(Site::Leaf, 3, "leaf base fullness"),
            applies: "`card`",
            dial: bounded("leaf_base_fullness", "how fast the blade fills out above its stalk; \
                higher reads wedge-shaped", [0.15, 0.3]).span([0.2, 1.175]),
        },
        /// How fast the blade narrows toward its point. Raising it draws the
        /// tip out into a sharper point.
        pub tip_sharpness: f64 = "tipSharpness" "-" Bounds::closed(0.02, 8.0) => [Plan, Draw] {
            wire: 66,
            check: input(Site::Leaf, 4, "leaf tip sharpness"),
            applies: "`card`",
            dial: bounded("leaf_tip_sharpness", "how fast the blade narrows to its point",
                [1.0, 2.0]),
        },
        /// How far the blade's margins lift out of its own plane, as a share
        /// of the half-width there. Raising it dishes the leaf more deeply
        /// along the midrib.
        pub cup: f64 = "cup" "share of the half-width" Bounds::closed(-2.0, 2.0) => [Plan] {
            wire: 67,
            check: input(Site::Leaf, 5, "leaf cup"),
            applies: "`card`",
            dial: bounded("leaf_cup", "how far the blade's margins lift out of its own plane",
                [0.5, 1.0]),
        },
        /// Outer margin curvature. Negative rolls under, positive turns inward above.
        pub margin_roll: f64 = "marginRoll" "share" Bounds::closed(-1.0, 1.0) => [Plan] {
            wire: 431,
            check: input(Site::Leaf, 13, "leaf margin roll"),
            applies: "`card` or shaft",
            dial: bounded("leaf_margin_roll", "how tightly the outer blade rolls below or above the midrib", [0.15, 0.3]),
        },
        /// How far the blade bends along its length, as a share of its length
        /// at the tip. Raising it curls the tip further out of the plane its
        /// base stands in.
        pub curl: f64 = "curl" "share of the length" Bounds::closed(-2.0, 2.0) => [Plan] {
            wire: 68,
            check: input(Site::Leaf, 6, "leaf curl"),
            applies: "`card`",
            dial: bounded("leaf_curl", "how far the blade bends along its length", [0.5, 1.0]),
        },
        /// Lobes along each margin; 0 is an entire margin. The most is
        /// what the mask still draws: 16 texels a lobe.
        pub lobe_count: u32 = "lobeCount" "lobes" Bounds::closed(0.0, 64.0) => [Plan, Draw] {
            wire: 71,
            check: input(Site::LeafCounts, 0, "leaf lobe count"),
            applies: "`lobeDepth` zero",
            note: "Refused above zero on a card.",
            blend: Blend::Down,
            dial: bounded("leaf_lobe_count", "lobes along each margin; zero is an entire margin",
                [1.0, 2.0]),
        },
        /// How far each sinus cuts toward the midrib, 0 to 1, and how deep the
        /// gaps between the main veins are where `palmate` spreads them. At
        /// zero the blade is whole, whatever the lobe count says; at one the
        /// main veins stand as separate rays.
        pub lobe_depth: f64 = "lobeDepth" "share" Bounds::closed(0.0, 1.0) => [Plan, Draw] {
            wire: 72,
            check: input(Site::Leaf, 7, "leaf lobe depth"),
            applies: "`lobeCount` and `palmate` zero",
            dial: bounded("leaf_lobe_depth", "how far each sinus cuts toward the midrib, and how \
                deep the gaps between the main veins of a palmate leaf are; at zero the blade is \
                whole, at one a palmate leaf is separate rays", [0.15, 0.3]),
        },
        /// How blunt the lobes end, the rays of a palmate leaf and the lobes
        /// along a midrib alike: 0 pointed, as a red oak's, 1 round, as a white
        /// oak's or a fig's.
        pub lobe_bluntness: f64 = "lobeBluntness" "share" Bounds::closed(0.0, 1.0) => [Plan, Draw] {
            wire: 525,
            check: input(Site::Leaf, 15, "leaf lobe bluntness"),
            applies: "`lobeCount` or `lobeDepth` zero, and `palmate` zero",
            dial: bounded("leaf_lobe_bluntness", "how blunt lobes and rays end, pointed at zero \
                and round at one", [0.15, 0.3]),
        },
        /// How much of the blade's length lies behind the end of its stalk, in
        /// two lobes with a notch between them, as a lime's or a redbud's: its
        /// margin went on growing back past the stalk. At zero the blade
        /// begins where the stalk ends.
        pub cordation: f64 = "cordation" "share" Bounds::closed(0.0, 0.3) => [Plan, Draw] {
            wire: 526,
            check: input(Site::Leaf, 16, "leaf cordation"),
            applies: "`card` or needle",
            dial: bounded("leaf_cordation", "how far the blade grows back past the end of its stalk, \
                in two lobes with a notch between them; zero is no notch", [0.03, 0.06]),
        },
        /// How much of the blade's length its tip runs out in a narrow point,
        /// as a sacred fig's or a lime's: the tip went on growing after the
        /// blade beside it had stopped. It has no teeth. At zero the blade
        /// closes as `tipSharpness` says.
        pub acumination: f64 = "acumination" "share" Bounds::closed(0.0, 0.35) => [Plan, Draw] {
            wire: 535,
            check: input(Site::Leaf, 17, "leaf acumination"),
            applies: "`card`, needle or `palmate` one",
            dial: bounded("leaf_acumination", "how much of the blade's length its tip runs out in a \
                narrow point; zero is no such point", [0.04, 0.08]),
        },
        /// How far the blade is laid out about main veins that leave the stalk
        /// together, instead of along one midrib. `mainVeins` counts them and
        /// `lobeDepth` cuts between them.
        pub palmate: f64 = "palmate" "share" Bounds::closed(0.0, 1.0) => [Plan, Draw] {
            wire: 385,
            check: input(Site::Leaf, 9, "leaf palmate"),
            applies: "`card` or needle",
            dial: bounded("leaf_palmate", "from a blade along one midrib to one about main veins that leave the stalk together", [0.1, 0.25]),
        },
        /// The main veins that leave the stalk together, the middle one with
        /// them. Between two odd counts the last pair is part grown. They
        /// stand closer the more there are.
        pub main_veins: f64 = "mainVeins" "veins" Bounds::closed(1.0, 11.0) => [Plan, Draw] {
            wire: 524,
            check: input(Site::Leaf, 14, "leaf main veins"),
            applies: "`palmate` zero",
            dial: bounded("leaf_main_veins", "main veins that leave the stalk of a palmate leaf together", [1.0, 2.0]),
        },
        /// Tooth depth as a fraction of the local margin allowance.
        pub serration_depth: f64 = "serrationDepth" "share" Bounds::closed(0.0, 1.0) => [Plan, Draw] {
            wire: 386,
            check: input(Site::Leaf, 10, "leaf serration depth"),
            applies: "`card`, needle or zero `serrationCount`",
            dial: bounded("leaf_serration_depth", "tooth depth as a fraction of the local margin allowance", [0.1, 0.25]),
        },
        /// Teeth along one margin, dormant at zero.
        pub serration_count: f64 = "serrationCount" "teeth" Bounds::closed(0.0, 96.0) => [Plan, Draw] {
            wire: 387,
            check: input(Site::Leaf, 11, "leaf serration count"),
            applies: "`card`, needle or zero `serrationDepth`",
            dial: bounded("leaf_serration_count", "teeth along one margin, dormant at zero", [4.0, 12.0]),
        },
        /// Flat blade at 0, four-sided shaft at 1, or its open lower half on a
        /// blade of two columns.
        pub section_roundness: f64 = "sectionRoundness" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Draw] {
            wire: 73,
            check: input(Site::Leaf, 8, "leaf section roundness"),
            note: "Refused above zero on a card; 0.5 or more marks the unit a needle; the \
                renderer shades by it.",
            dial: bounded("leaf_section_roundness", "the blade's section, flat at nought and a \
                needle at one", [0.15, 0.3]),
        },
        /// Morphs a free blade or needle into a broad-based, keeled,
        /// forward-appressed imbricate conifer scale or awl (0 dormant, 0.5
        /// keeled awl, 1 tightly appressed overlapping scale with zero bare
        /// petiole gap). A shoot whose leaves close on it forks, fully from
        /// 0.25, where they are short enough to clothe a branch of it and its side
        /// buds open (`sideBudBreak`).
        pub scale_appress: f64 = "scaleAppress" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Draw] {
            wire: 391,
            check: input(Site::Leaf, 12, "leaf scale appression"),
            applies: "`card`",
            dial: bounded("leaf_scale_appress", "morphs a free blade or needle into a \
                broad-based, keeled, forward-appressed conifer scale or awl, \
                whose shoot forks", [0.15, 0.3]),
        },
        /// Sections along the blade. More sections smooth the carrier's
        /// curvature and increase the number of triangles per leaf.
        pub axial_segments: u32 = "axialSegments" "sections" Bounds::closed(2.0, 64.0) => [Plan] {
            wire: 69,
            check: input(Site::LeafCounts, 1, "leaf segments"),
            applies: "`card`",
            note: "The leaf's mask cuts the lobes. The mesh follows them too, a tenth deep at most, \
                with more than twice `lobeCount` sections. They fade as `sectionRoundness` rises \
                to a half.",
            blend: Blend::Up,
            dial: bounded("leaf_axial_segments", "sections the blade is built from along its \
                length", [8.0, 16.0]).span([2.0, 58.0]),
        },
        /// How many columns the blade is built from across its width. Raising
        /// it draws the section and the margins more smoothly, at more
        /// triangles per leaf. On a round needle two columns draw an open
        /// half shaft, its two sides and the keel below them; four or more
        /// close it all the way round.
        pub cross_segments: u32 = "crossSegments" "columns" Bounds::closed(2.0, 64.0) => [Plan] {
            wire: 70,
            check: input(Site::LeafCounts, 2, "leaf segments"),
            applies: "`card`",
            note: "Rounded up to an even count. Rolled margins subdivide these intervals equally to reach at least 16 columns.",
            blend: Blend::Count,
            dial: bounded("leaf_cross_segments", "columns the blade is built from across its \
                width", [1.0, 2.0]).span([2.0, 5.0]),
        },
        /// A flat two-triangle card in place of the modelled blade: no outline,
        /// no cup or curl, no sections and no connector.
        pub card: bool = "card" "switch" Bounds::closed(0.0, 1.0) => [Plan] {
            wire: 74,
            note: "Lobes and roundness are refused on a card. A walk from a card to a leaf is a \
                leaf.",
            blend: Blend::Coupled,
            dial: Dial::Excluded("Boolean, not a numeric scalar."),
        },
    }
}
impl ElementParams {
    pub(crate) fn active_appression(&self) -> f64 {
        if self.card {
            0.
        } else {
            self.scale_appress
        }
    }

    /// Small area alone can also mean a newly emerging broad blade.
    /// Only round, appressed or linear blades tile along a needle spray.
    pub(crate) fn uses_frond(&self, ratio: f64) -> bool {
        if ratio <= 7.5 {
            return false;
        }
        // The broad needles of a monkey puzzle, a Norfolk Island pine and a kauri
        // are 0.15 round; a lesser trace leaves a small blade a blade.
        if self.section_roundness >= 0.1 || self.active_appression() >= 0.1 {
            return true;
        }
        // A rolled margin is widest at its vertical tangent, or at the
        // edge if the outer half has not turned through a quarter circle.
        let roll = outline::roll(self).abs();
        let width = if self.card || roll == 0. {
            self.width
        } else {
            let u = (0.5 + 0.25 / roll).min(1.);
            2. * outline::section(self, 0.5 * self.width, u).0
        };
        self.length >= 4. * width
    }
}

impl Default for ElementParams {
    fn default() -> Self {
        Self {
            connector_length: 0.01,
            length: 0.12,
            width: 0.06,
            widest_at: 0.42,
            base_fullness: 0.85,
            tip_sharpness: 1.6,
            cup: 0.18,
            margin_roll: 0.,
            curl: 0.12,
            lobe_count: 0,
            lobe_depth: 0.,
            lobe_bluntness: 0.,
            cordation: 0.,
            acumination: 0.,
            palmate: 0.,
            main_veins: 7.,
            serration_depth: 0.,
            serration_count: 0.,
            section_roundness: 0.,
            scale_appress: 0.,
            axial_segments: 5,
            cross_segments: 2,
            card: false,
        }
    }
}
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Element {
    /// Section trait retained for shading; no vertex or level changes with it.
    pub section_roundness: f64,
    /// Metres, attachment at origin, axis +Y, blade face +Z. One unit per instance.
    pub positions: Vec<Vec3>,
    /// Blade triangles face +Z, a needle's of two columns too; a closed
    /// section and the connector face outward.
    pub indices: Vec<u32>,
    /// Two floats per position: the fraction along the blade, base to tip, and
    /// the signed fraction across it, left margin to right. Empty on an element built by
    /// hand.
    pub coords: Vec<f32>,
    pub anatomy: Option<AnatomyGeometry>,
    /// Every level's triangles in one buffer, coarsest first; both are empty
    /// for an element built by hand.
    pub level_indices: Vec<u32>,
    /// Simplifications sharing `positions`, coarsest first. A floret can
    /// have a coarse point in place of its fine shoulder fan. Deviations
    /// strictly decrease to zero at the finest, which is `indices` byte for byte.
    pub levels: Vec<Level>,
    /// Metres a flower's stalks reach from an instance's origin (fn-253,
    /// fn-297): laid from the instance by the draw, not stored in
    /// `positions`, so bounds add it about each origin. Zero on a leaf.
    pub stalk: f64,
    /// The hinge of every corner of a cone's scales: the scale's foot, and the
    /// axis it turns about there to close, as long as the angle in radians.
    /// `positions` have it open. Nought on every other corner of the element,
    /// and empty where it has no scale.
    pub hinges: Vec<[[f32; 3]; 2]>,
}

/// Where a blade standing on `base` meets its stalk: `basal` of the way along
/// its midrib as it is drawn, straight between the two sections about there.
/// `blade` is its vertices with their coordinates.
pub fn stalk_end(
    base: Vec3,
    blade: impl IntoIterator<Item = (Vec3, [f32; 2])>,
    basal: f32,
) -> Vec3 {
    let (mut below, mut above) = ((0., base), (f32::INFINITY, base));
    let midrib = blade.into_iter().filter(|(_, on)| on[1] == 0.);
    for (p, [s, _]) in midrib.filter(|_| basal > 0.) {
        if s <= basal && s > below.0 {
            below = (s, p);
        } else if s > basal && s < above.0 {
            above = (s, p);
        }
    }
    let ((s, p), (t, q)) = (below, above);
    p + (q - p) * f64::from((basal - s) / (t - s))
}

impl Element {
    /// Where corner `i` stands with its scale `open`, one being wide.
    pub fn posed(&self, i: usize, open: f64) -> Vec3 {
        let at = self.positions[i];
        let Some(&[foot, turn]) = self.hinges.get(i) else {
            return at;
        };
        let [foot, turn] = [foot, turn].map(|[x, y, z]| Vec3::new(x.into(), y.into(), z.into()));
        match turn.length() {
            angle if angle > 0. => foot + (at - foot).rotate(turn / angle, angle * (1. - open)),
            _ => at,
        }
    }

    /// Corner `i` open and, where that is elsewhere, half and quite closed.
    pub(crate) fn poses(&self, i: usize) -> impl Iterator<Item = Vec3> + '_ {
        let hinged = self.hinges.get(i).is_some_and(|h| h[1] != [0.; 3]);
        let poses: &[f64] = if hinged { &[1., 0.5, 0.] } else { &[1.] };
        poses.iter().map(move |open| self.posed(i, *open))
    }

    /// Where this one blade, still without its stalk or with it, meets that,
    /// with `basal` of its length behind there.
    pub(super) fn stalk_end(&self, basal: f32) -> Vec3 {
        let blade = self.positions.iter().zip(self.coords.as_chunks::<2>().0);
        stalk_end(self.positions[0], blade.map(|(&p, &on)| (p, on)), basal)
    }

    /// How much of each blade's length lies behind the end of its stalk.
    pub fn basal(&self) -> f32 {
        let cut = self.anatomy.as_ref().map(|a| a.outline);
        cut.map_or(0., |[.., basal, _]| basal)
    }

    /// The surface its finest triangles draw, in square metres.
    pub(crate) fn surface(&self) -> f64 {
        self.surface_of(&self.indices)
    }

    /// The surface `triangles` draw, in square metres.
    pub(super) fn surface_of(&self, triangles: &[u32]) -> f64 {
        let each = triangles.as_chunks::<3>().0.iter();
        let each = each.map(|t| {
            let [a, b, c] = t.map(|i| self.positions[i as usize]);
            0.5 * (b - a).cross(c - a).length()
        });
        each.sum()
    }

    /// One side of the leaves it draws, in square metres. A card, or an
    /// element built by hand, is as much leaf as it draws.
    pub(crate) fn leaf_area(&self) -> f64 {
        let share = self.anatomy.as_ref().map(|a| a.share);
        self.surface() * share.map_or(1., |s| s.side * s.within)
    }

    /// One side of its blade before and after the margin is cut, and its
    /// stalk's outline, in square metres. None for a card.
    pub(super) fn parts(&self) -> Option<[f64; 3]> {
        let a = self.anatomy.as_ref()?;
        let peg = &self.positions[a.vertices.end..];
        let stalk = 2. * peg[0].x * peg[9].y;
        let all = self.surface() * a.share.side;
        Some([all - stalk, all * a.share.within - stalk, stalk])
    }

    /// The corners the finest level draws, by which a leaf is placed: a
    /// simpler one's own say only how it looks from afar.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub(crate) fn finest(&self) -> &[Vec3] {
        let last = self.indices.iter().max().map(|&i| i as usize + 1);
        let last = last.unwrap_or(self.positions.len());
        &self.positions[..last.min(self.positions.len())]
    }

    /// How far up its axis the element reaches, in metres: to the highest tip
    /// of its leaves, which stand where they do however wide the mesh is.
    pub(crate) fn reach(&self) -> f64 {
        let corners = self.finest();
        let on = self.coords.as_chunks::<2>().0;
        let tips = corners.iter().zip(on).filter(|(_, at)| at[0] == 1.);
        let highest = |y: f64, p: &Vec3| y.max(p.y);
        match tips.map(|(p, _)| p).fold(0., highest) {
            0. => corners.iter().fold(0., highest),
            tip => tip,
        }
    }

    /// The corners some level draws, which say how large the element is.
    pub fn corners(&self) -> Vec<Vec3> {
        let mut used = vec![self.indices.is_empty(); self.positions.len()];
        let levels = self.levels.iter();
        let drawn = levels.filter_map(|l| {
            let span = l.indices.start as usize..l.indices.end as usize;
            self.level_indices.get(span)
        });
        for &i in self.indices.iter().chain(drawn.flatten()) {
            used[i as usize] = true;
        }
        let used = used.iter().enumerate().filter(|(_, used)| **used);
        used.flat_map(|(i, _)| self.poses(i)).collect()
    }

    pub fn validate(&self) -> Result<()> {
        if self
            .positions
            .iter()
            .any(|p| !p.is_finite() || [p.x, p.y, p.z].iter().any(|v| !(*v as f32).is_finite()))
            || !self.indices.len().is_multiple_of(3)
            || self
                .indices
                .iter()
                .any(|i| *i as usize >= self.positions.len())
            || (!self.coords.is_empty() && self.coords.len() != 2 * self.positions.len())
            || (!self.hinges.is_empty() && self.hinges.len() != self.positions.len())
        {
            return Err(Error::InvalidInput("leaf element"));
        }
        if let Some(a) = &self.anatomy {
            if a.vertices.is_empty()
                || a.vertices.end > self.positions.len()
                || a.indices.is_empty()
                || a.indices.end > self.indices.len()
                || !a.indices.start.is_multiple_of(3)
                || !a.indices.end.is_multiple_of(3)
                || a.sections.len() < 2
                || a.sections
                    .iter()
                    .any(|r| r.is_empty() || r.start < a.vertices.start || r.end > a.vertices.end)
                || a.sections.windows(2).any(|w| w[0].end > w[1].start)
                || self.indices[a.indices.clone()]
                    .iter()
                    .any(|i| !a.vertices.contains(&(*i as usize)))
                || self.indices.as_chunks::<3>().0.iter().any(|t| {
                    let [p, q, r] = [t[0], t[1], t[2]].map(|i| self.positions[i as usize]);
                    (q - p).cross(r - p).length_squared() <= 0.
                })
            {
                return Err(Error::InvalidInput("foliage anatomy geometry"));
            }
        }
        if !levels::nested(self) {
            return Err(Error::InvalidInput("foliage element levels"));
        }
        Ok(())
    }
}

/// One outline routine for every element. The blade, the lobed blade and the
/// needle are rows of the same traits: the margin comes from the outline
/// profile and its lobes, the transverse section from the roundness, and the
/// axial ladder from the sections either way.
pub fn build_element(p: ElementParams) -> Result<Element> {
    crate::catalogue::check(ElementParams::CHECKS, &p, Site::Leaf)?;
    range(
        p.connector_length,
        1e-6,
        p.length,
        "foliage connector length",
    )?;
    crate::catalogue::check(ElementParams::CHECKS, &p, Site::LeafCounts)?;
    if p.card {
        if p.lobe_count > 0 || p.section_roundness > 0. {
            return Err(Error::InvalidInput(
                "leaf card carries no lobes and no section roundness",
            ));
        }
        return card(p);
    }
    let lamina = Lamina::new(p);
    let (columns, y_base) = (lamina.columns, lamina.base);
    let rows = p.axial_segments - 1;
    let mut e = Element {
        section_roundness: p.section_roundness,
        positions: Vec::with_capacity((2 + rows * (columns + 1)) as usize),
        coords: Vec::with_capacity((2 * (2 + rows * (columns + 1))) as usize),
        indices: Vec::with_capacity((6 * columns * rows) as usize),
        ..Element::default()
    };
    let s = p.scale_appress;
    e.positions.push(Vec3::new(0., y_base, 0.));
    e.coords.extend([0., 0.]);
    let mut sections = Vec::with_capacity(p.axial_segments as usize + 1);
    sections.push(0..1);
    for row in 1..=rows {
        let start = e.positions.len();
        let t = lamina.station(row);
        for (at, side) in lamina.row(t) {
            e.positions.push(at);
            // Keep the side in blade space. A rotated spray's local x
            // can have the same sign on both sides of the midrib.
            e.coords.extend([t as f32, side as f32]);
        }
        sections.push(start..e.positions.len());
    }
    let tip = e.positions.len() as u32;
    let tip_z = if s == 0.0 {
        p.curl * p.length
    } else {
        p.curl * (1.0 - 0.85 * s) * p.length - 0.036 * s * p.length
    };
    e.positions.push(Vec3::new(0., y_base + p.length, tip_z));
    e.coords.extend([1., 0.]);
    sections.push(tip as usize..tip as usize + 1);
    let first = |r, c| 1 + r * (columns + 1) + c;
    for c in 0..columns {
        e.indices.extend([0, first(0, c + 1), first(0, c)]);
    }
    for r in 0..rows - 1 {
        for c in 0..columns {
            let (a, b) = (first(r, c), first(r, c + 1));
            let (cc, d) = (first(r + 1, c + 1), first(r + 1, c));
            e.indices.extend([a, b, cc, a, cc, d]);
        }
    }
    for c in 0..columns {
        e.indices
            .extend([first(rows - 1, c), first(rows - 1, c + 1), tip]);
    }
    e.anatomy = Some(AnatomyGeometry {
        // The unit a section this round reads as. It names the geometry for a
        // measurement, and nothing in the build branches on it.
        unit: if p.section_roundness >= 0.5 {
            FoliageUnit::Needle
        } else {
            FoliageUnit::Leaf
        },
        outline: outline::cut(&p),
        vertices: 0..e.positions.len(),
        indices: 0..e.indices.len(),
        sections,
        // Known once the whole leaf is laid.
        share: LeafShare {
            side: 1.,
            within: 1.,
        },
        blades: 1.,
    });
    // A flat blade hangs on a petiole and a shaft sits on a woody peg: one
    // radius, read from the same roundness the section is built from. As
    // `scale_appress` rises, the connector shortens and tucks inside the broad
    // clasping scale base so zero bare petiole gap remains exposed.
    let conn_len = if s == 0.0 {
        p.connector_length
    } else {
        p.connector_length * (1.0 - 0.55 * s)
    };
    let conn_rad = if s == 0.0 {
        p.width * (0.018 + p.section_roundness * (0.175 - 0.018))
    } else {
        p.width * (0.018 + p.section_roundness * (0.175 - 0.018)) * (1.0 - 0.45 * s)
    };
    let rise = e.stalk_end(outline::basal(&p) as f32).z;
    connector(&mut e, conn_len, conn_rad, rise);
    // Match the authored float32 element before culling or computing bounds.
    for v in &mut e.positions {
        *v = Vec3::new(v.x as f32 as f64, v.y as f32 as f64, v.z as f32 as f64);
    }
    let share = lamina.share(e.surface(), (conn_len, conn_rad));
    e.anatomy.as_mut().expect("anatomy just recorded").share = share;
    let (buffer, list) = {
        let a = e.anatomy.as_ref().expect("anatomy just recorded");
        levels::build(&e.positions, &e.indices, &a.sections, &lamina.lean())
    };
    (e.level_indices, e.levels) = (buffer, list);
    e.validate()?;
    Ok(e)
}

/// Two triangles standing in for the element at distance. A card carries no
/// outline: it is the authored extent and nothing else.
fn card(p: ElementParams) -> Result<Element> {
    let half = (p.width / 2.) as f32 as f64;
    let length = p.length as f32 as f64;
    let mut e = Element {
        positions: vec![
            Vec3::new(-half, 0., 0.),
            Vec3::new(half, 0., 0.),
            Vec3::new(half, length, 0.),
            Vec3::new(-half, length, 0.),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        // A card is the blade squashed to its own extent: its corners are the
        // margin at the base and at the tip.
        coords: vec![0., -1., 0., 1., 1., 1., 1., -1.],
        ..Element::default()
    };
    // Two triangles are already the coarsest a card gets.
    (e.level_indices, e.levels) = levels::build(&e.positions, &e.indices, &[], &[]);
    Ok(e)
}

/// The stalk, its far end `rise` out of the plane, as the blade is there. A
/// leaf that bends down has a rise of minus nought at its base, and adding it
/// to nought is what keeps that sign off the mesh.
fn connector(e: &mut Element, length: f64, radius: f64, rise: f64) {
    let start = e.positions.len() as u32;
    for (y, out) in [(0., 0.), (length, rise)] {
        for (x, z) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
            e.positions.push(Vec3::new(x * radius, y, z * radius + out));
        }
    }
    let base = e.positions.len() as u32;
    e.positions.push(Vec3::ZERO);
    e.positions.push(Vec3::new(0., length, 0. + rise));
    // The peg is below the blade and has no blade coordinate of its own; it
    // takes the base's, so a shader reading them sees no seam at the join.
    e.coords.resize(2 * e.positions.len(), 0.);
    for side in 0..4 {
        let a = start + side;
        let b = start + (side + 1) % 4;
        e.indices.extend([
            a,
            a + 4,
            b + 4,
            a,
            b + 4,
            b,
            base,
            a,
            b,
            base + 1,
            b + 4,
            a + 4,
        ]);
    }
}
