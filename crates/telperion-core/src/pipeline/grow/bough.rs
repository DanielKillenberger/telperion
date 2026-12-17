//! Terminal hesitation on storage-bearing boughs. A segment keeps the
//! same susceptibility after its buds have flushed and the cambium ages.
use super::{arena::Segment, rng::unit_f64, trait_curves::smoothstep, Traits};

impl Traits {
    pub(super) fn bough_arrest(&self, s: &Segment) -> f64 {
        if self.storage_parenchyma == 0.0 || s.order == 0 {
            return 0.0;
        }
        let u = unit_f64(s.key ^ 0x424f_5547);
        let susceptibility = 1.0 - smoothstep(0.03, 0.08, u);
        if susceptibility == 0.0 {
            return 0.0;
        }
        let storage = self.storage_parenchyma / (1.0 + self.storage_parenchyma);
        let crown = self.crown_release_at(s.tip_v3()[2]);
        let abort = smoothstep(0.0, 0.45, self.sympodial_abort);
        let maturity = smoothstep(0.09, 0.25, s.pa) * (1.0 - smoothstep(0.45, 0.75, s.pa));
        storage
            * (crown + (1.0 - crown) * abort)
            * self.branch_activity()
            * maturity
            * susceptibility
    }
}

/// The same subterminal bud response prices the sink and builds the trial.
pub(super) fn release(arrest: f64, expected: f64, length: f64, start: f64) -> (f64, f64, f64) {
    (
        expected * (1.0 + 85.0 * arrest),
        length * (1.0 - 0.4 * arrest),
        advance(start, 0.88, arrest),
    )
}

/// A checked bud can advance in maturity or attach more distally,
/// but it never reverses either response already set by the parent.
pub(super) fn advance(current: f64, target: f64, arrest: f64) -> f64 {
    if current < target {
        current + arrest * (target - current)
    } else {
        current
    }
}
