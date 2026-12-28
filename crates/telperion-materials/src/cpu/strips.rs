//! Bark of long fibres on the CPU, matching `bark_strips.wgsl`.

use super::bark::{band, laid, site, site01, unlaid};
use super::{mix, smoothstep};

const SHEETS: [[f32; 4]; 4] = [
    [21.0, 3.4, -0.13, 0.86],
    [31.0, 6.1, -0.02, 0.62],
    [25.0, 4.7, 0.10, 0.46],
    [43.0, 10.3, 0.21, 0.32],
];

/// The map at one point: every field is as many cells around as it says, and
/// as many along the wood as `stretch` asks.
struct Grain {
    pixel: [f32; 2],
    stretch: f32,
}

impl Grain {
    fn along(&self, cells: [f32; 2]) -> [f32; 2] {
        [
            cells[0],
            (cells[1] * self.stretch).round_ties_even().max(1.0),
        ]
    }

    fn band(&self, at: [f32; 2], cells: [f32; 2]) -> f32 {
        let [cx, cy] = self.along(cells);
        band(at[0], at[1], cx, cy, self.pixel[0], self.pixel[1])
    }
}

/// `bark_strips.wgsl::torn_strips`: height, the fibres' own contrast, the
/// strip's tone and single hairs.
pub(super) fn torn_strips(uv: [f32; 2], pixel: [f32; 2], fibre: f32, stretch: f32) -> [f32; 4] {
    let grain = Grain { pixel, stretch };
    let lean = 0.014 * grain.band(uv, [4.0, 1.6]) + 0.005 * grain.band(uv, [13.0, 6.0]);
    let q = [uv[0] + lean, uv[1]];
    let strand = grain.band(q, [151.0, 7.0]);
    let hair = grain.band(q, [397.0, 19.0]);
    let nick = 0.6 * grain.band(q, [61.0, 37.0]) + 0.4 * grain.band(q, [139.0, 113.0]);
    let bend = grain.band(q, [29.0, 11.0]);
    let ragged = 0.55 * strand + 0.34 * hair + 0.40 * nick;

    let strain = grain.band(q, [9.0, 1.7]) + 0.24 * grain.band(q, [17.0, 5.0]) + 0.05 * ragged;
    let gape = 0.26 * smoothstep(-0.45, 0.65, grain.band(uv, [5.0, 2.3]));
    let cleft =
        smoothstep(0.0, 0.05, gape) * (1.0 - smoothstep(0.25 * gape, gape + 0.02, strain.abs()));

    let mut height = -0.25 + 0.02 * strand;
    let mut tone = 0.0;
    let mut gap = 0.0f32;
    for (k, sheet) in SHEETS.iter().enumerate() {
        let k = k as f32;
        let cells = grain.along([sheet[0], sheet[1]]);
        let own = |id: [f32; 2], x: f32, y: f32| {
            site(id[0] + 7.0 * k + x, id[1] + 7.0 * k + y, cells[0], cells[1])
        };
        let own01 = |id: [f32; 2], x: f32, y: f32| {
            site01(id[0] + 7.0 * k + x, id[1] + 7.0 * k + y, cells[0], cells[1])
        };
        let p = laid(q[0], q[1], cells[0], cells[1]);
        let p = [p[0] + 0.37 * k, p[1] + 0.61 * k];
        let under = height;
        for n in 0..9 {
            let id = [
                p[0].floor() + (n % 3) as f32 - 1.0,
                p[1].floor() + (n / 3) as f32 - 1.0,
            ];
            let centre = [
                id[0] + 0.5 + 0.5 * own(id, 3.0, 11.0),
                id[1] + 0.5 + 0.5 * own(id, 17.0, 5.0),
            ];
            let patch = unlaid(centre[0], centre[1], cells[0], cells[1]);
            let patch = [patch[0] + 0.21 * k, patch[1] + 0.47 * k];
            let worn = grain.band(patch, [4.0, 2.2]);
            let held = fibre * (sheet[3] + 0.55 * worn) - own01(id, 29.0, 2.0);
            if held <= 0.0 {
                continue;
            }
            let size = own01(id, 41.0, 23.0);
            let wide = mix(0.20, 0.82, size * size) * smoothstep(0.0, 0.12, held);
            let long = mix(0.36, 0.98, own01(id, 13.0, 37.0)) * mix(0.35, 1.0, fibre);
            let d = [p[0] - centre[0], p[1] - centre[1]];
            let run = d[1].abs() / long;
            let blunt = mix(0.35, 0.86, own01(id, 5.0, 43.0));
            let half_width = wide
                * (1.0 - smoothstep(blunt, 1.0, run + 0.34 * ragged + 0.18 * bend))
                * (1.0 + 0.24 * nick + 0.12 * strand + 0.30 * bend);
            let depth = (half_width - d[0].abs()) / cells[0];
            let inside = smoothstep(0.0, 1.4 * pixel[0], depth);
            if inside <= 0.0 {
                if half_width >= 0.02 {
                    gap = gap.max(smoothstep(-0.006, 0.0, depth));
                }
                continue;
            }
            let side = own(id, 19.0, 31.0);
            let s = (d[0] / half_width.max(1e-4) * sign(side)).clamp(-1.0, 1.0);
            let end = if d[1] * own(id, 2.0, 53.0) >= 0.0 {
                run
            } else {
                0.0
            };
            let lift =
                0.09 * side.abs() * smoothstep(-0.2, 1.0, s) + 0.07 * smoothstep(0.45, 1.0, end);
            let top = sheet[2] + 0.035 * own(id, 47.0, 7.0) + lift;
            let here = mix(under, top, inside);
            if here > height {
                height = here;
                tone = own(id, 59.0, 13.0);
                gap *= 1.0 - inside;
            }
        }
    }
    let back = 0.13 * (smoothstep(0.0, 0.55, strain.abs()) - 0.6);
    height = mix(height + back, -0.46, 0.9 * cleft) + 0.007 * strand + 0.006 * hair;
    [
        height - 0.05 * gap,
        0.35 * strand + 0.55 * hair + 0.18 * nick - 0.75 * gap,
        tone,
        0.45 * strand + 0.60 * hair,
    ]
}

/// WGSL's `sign`: none at zero.
fn sign(x: f32) -> f32 {
    if x == 0.0 {
        0.0
    } else {
        x.signum()
    }
}
