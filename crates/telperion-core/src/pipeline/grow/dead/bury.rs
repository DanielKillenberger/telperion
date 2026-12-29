//! How a limb that the year gave up becomes dead wood.
use super::{DeadPiece, Turned, JOINT_M, UNCUT};
use crate::pipeline::grow::arena::{Arena, Segment, FLAG_SEVERED};
use crate::pipeline::grow::rings::{radius, tip_radius};
use crate::pipeline::grow::rng::{add, norm, scale, sub};
use std::collections::BTreeMap;

/// Where along its parent segment `i` was seated, in the grower's own wood:
/// `None` at the parent's end.
fn seat(segs: &[Segment], i: usize) -> Option<f64> {
    let p = &segs[segs[i].parent as usize];
    let length = norm(sub(p.tip_v3(), p.base_v3()));
    let at = norm(sub(segs[i].base_v3(), p.base_v3()));
    (length - at > JOINT_M).then(|| (at / length).max(0.01))
}

/// Whether a segment is drawn no further than its last bud: its own died, no
/// cut ended it, and it was not born in `year`.
pub(super) fn ends_early(s: &Segment, year: u32) -> bool {
    !s.terminal_alive() && s.flags & FLAG_SEVERED == 0 && u32::from(s.birth_year) != year
}

fn is_cane(arena: &Arena, i: usize) -> bool {
    arena.seg_reiter(i) > 0.0 && arena.seg_reiter(arena.segs[i].parent as usize) == 0.0
}

/// The end of a living limb past its last living bud, where a dead one hangs:
/// that end of it is dead as well, and goes on bearing the other.
struct End {
    /// The piece of `Burial::out` it is.
    piece: u32,
    /// The shares of the living segment it runs between.
    from: f64,
    to: f64,
}

/// The year's dead wood on its way into the list.
pub(super) struct Burial<'a> {
    arena: &'a Arena,
    year: u32,
    /// By segment, the share of its length that was drawn, and whether it bore
    /// a limb.
    end: Vec<f64>,
    bore: Vec<bool>,
    /// The living segment a dying one hangs on.
    bearer: Vec<u32>,
    /// By old piece, the segment at the foot of its limb.
    root: Vec<u32>,
    ends: BTreeMap<u32, End>,
    out: Vec<DeadPiece>,
    /// Where each dying segment and each old piece lies in `out`.
    laid: Vec<u32>,
    moved: Vec<u32>,
    /// What cut ended a dying segment, of `Arena::saws`.
    saws: BTreeMap<u32, u32>,
    /// `Arena::dead_rings`.
    rings: Vec<u8>,
}

impl<'a> Burial<'a> {
    /// `ended` says which of the dying were drawn only to their last bud.
    pub fn of(
        arena: &'a Arena,
        ended: &[bool],
        year: u32,
        saws: BTreeMap<u32, u32>,
        rings: Vec<u8>,
    ) -> Self {
        let segs = &arena.segs;
        let mut bearer = vec![u32::MAX; segs.len()];
        // Of a dying limb every bud counts, of a living one the living.
        let mut last = vec![0.0f64; segs.len()];
        for (i, s) in segs
            .iter()
            .enumerate()
            .filter(|(_, s)| s.parent != u32::MAX)
        {
            let p = s.parent as usize;
            if !s.alive() {
                bearer[i] = if segs[p].alive() { s.parent } else { bearer[p] };
            }
            if (s.alive() || !segs[p].alive()) && !is_cane(arena, i) {
                last[p] = last[p].max(seat(segs, i).unwrap_or(1.0));
            }
        }
        let bore = last.iter().map(|&last| last > 0.0).collect();
        let mut root = Vec::with_capacity(arena.dead.len());
        for p in &arena.dead {
            let at = if p.on_dead { root[p.on as usize] } else { p.on };
            root.push(at);
            let on = &mut last[at as usize];
            if !p.on_dead && !segs[at as usize].alive() {
                *on = on.max(p.at.into());
            }
        }
        let early = |i: usize| match segs[i].alive() {
            true => ends_early(&segs[i], year),
            false => ended.get(i) == Some(&true),
        };
        let end = |(i, &last): (usize, &f64)| if last > 0.0 && early(i) { last } else { 1.0 };
        Self {
            end: last.iter().enumerate().map(end).collect(),
            bore,
            arena,
            year,
            bearer,
            root,
            ends: BTreeMap::new(),
            out: Vec::with_capacity(arena.dead.len()),
            laid: vec![u32::MAX; segs.len()],
            moved: vec![u32::MAX; arena.dead.len()],
            saws,
            rings,
        }
    }

    /// The dead wood and its rings.
    pub fn buried(mut self) -> (Vec<DeadPiece>, Vec<u8>) {
        let (segs, old) = (&self.arena.segs, &self.arena.dead);
        let far = self.past_the_last_bud();
        for (&seg, &to) in &far {
            self.end_living(seg, to);
        }
        let ends = self.out.len();
        for (k, piece) in old.iter().enumerate() {
            if segs[self.root[k] as usize].alive() {
                self.stand_on(k, *piece);
            }
        }
        for (&seg, &to) in &far {
            self.stretch(seg, to);
        }
        let new = self.out.len();
        for i in (0..segs.len()).filter(|&i| !segs[i].alive()) {
            self.laid[i] = self.out.len() as u32;
            let piece = self.piece(i);
            self.out.push(piece);
        }
        let new = new..self.out.len();
        for (k, piece) in old.iter().enumerate() {
            if !segs[self.root[k] as usize].alive() {
                self.follow(k, *piece);
            }
        }
        self.hang_on_ends();
        self.widen(|k| k < ends || new.contains(&k));
        (self.out, self.rings)
    }

    /// Writes down the rings of segment `i`: their range, and its heartwood's
    /// radius.
    fn rings(&mut self, i: usize) -> ([u32; 2], f32) {
        let from = self.rings.len() as u32;
        self.rings.extend(self.arena.rings.kept(i));
        let s = &self.arena.segs[i];
        let heartwood = s.section - s.sapwood - self.arena.seg_storage(i);
        let to = self.rings.len() as u32;
        ([from, to], radius(heartwood.max(0.0)) as f32)
    }

    /// The living limbs on which dead wood stands past the end they are drawn
    /// to, and how far out.
    fn past_the_last_bud(&self) -> BTreeMap<u32, f64> {
        let segs = &self.arena.segs;
        let dying = segs.iter().enumerate().filter(|(_, s)| !s.alive());
        let dying = dying
            .filter(|&(i, s)| s.parent == self.bearer[i] && !is_cane(self.arena, i))
            .map(|(i, s)| (s.parent, seat(segs, i).unwrap_or(1.0)));
        let old = self.arena.dead.iter();
        let old = old.filter(|p| !p.on_dead && p.off == [0.0; 3]);
        let old = old
            .filter(|p| segs[p.on as usize].alive())
            .map(|p| (p.on, f64::from(p.at)));
        let mut far = BTreeMap::new();
        for (on, at) in dying.chain(old) {
            let i = on as usize;
            if (at - self.end[i]) * segs[i].length > JOINT_M {
                let most = far.entry(on).or_insert(at);
                *most = at.max(*most);
            }
        }
        far
    }

    /// Makes the dead end of living segment `seg` as far as `to`, where it has
    /// none yet.
    fn end_living(&mut self, seg: u32, to: f64) {
        let s = &self.arena.segs[seg as usize];
        let from = self.end[seg as usize];
        let known = |p: &DeadPiece| {
            p.onward && !p.on_dead && p.on == seg && (f64::from(p.at) - from) * s.length <= JOINT_M
        };
        if self.arena.dead.iter().any(known) {
            return;
        }
        let turned = Turned::segment(s);
        let own = radius(s.section);
        let r = own.max(0.0015) as f32;
        let piece = self.out.len() as u32;
        self.ends.insert(seg, End { piece, from, to });
        let (rings, heartwood) = self.rings(seg as usize);
        self.out.push(DeadPiece {
            on: seg,
            on_dead: false,
            onward: true,
            key: s.key ^ 0x454E_4400,
            year: self.year,
            at: from as f32,
            off: [0.0; 3],
            way: turned.within(scale(sub(s.tip_v3(), s.base_v3()), to - from)),
            side: turned.within(s.side_v3()),
            radius: r,
            tip: r,
            wide: [own as f32, 0.0],
            born: s.birth_year.into(),
            rings,
            heartwood,
            saw: UNCUT,
        });
    }

    /// An old piece whose living limb still lives.
    fn stand_on(&mut self, k: usize, mut p: DeadPiece) {
        let piece = self.out.len() as u32;
        if p.on_dead {
            p.on = self.moved[p.on as usize];
        } else if p.onward && !self.ends.contains_key(&p.on) {
            let from = f64::from(p.at);
            let s = &self.arena.segs[p.on as usize];
            let to = from + p.length() / norm(sub(s.tip_v3(), s.base_v3()));
            self.ends.insert(p.on, End { piece, from, to });
        }
        self.moved[k] = piece;
        self.out.push(p);
    }

    /// Lengthens the dead end `seg` has as far as `to`, if it is shorter.
    fn stretch(&mut self, seg: u32, to: f64) {
        let Some(end) = self.ends.get_mut(&seg).filter(|end| end.to < to) else {
            return;
        };
        let by = ((to - end.from) / (end.to - end.from).max(1e-6)) as f32;
        end.to = to;
        let piece = end.piece as usize;
        self.out[piece].way = self.out[piece].way.map(|x| x * by);
        self.out[piece].saw = UNCUT;
        for kid in &mut self.out[piece + 1..] {
            if kid.on_dead && kid.on == piece as u32 {
                kid.at /= by;
            }
        }
    }

    /// Dying segment `i` as a piece.
    fn piece(&mut self, i: usize) -> DeadPiece {
        let (rings, heartwood) = self.rings(i);
        let saw = self.saws.get(&(i as u32)).copied().unwrap_or(UNCUT);
        let segs = &self.arena.segs;
        let (s, p) = (&segs[i], segs[i].parent as usize);
        let turned = Turned::segment(&segs[self.bearer[i] as usize]);
        let on_dead = !segs[p].alive();
        let at = seat(segs, i).unwrap_or(1.0);
        let along = sub(segs[p].tip_v3(), segs[p].base_v3());
        let foot = add(segs[p].base_v3(), scale(along, at));
        let own = radius(s.section);
        let r = own.max(0.0015);
        let [tip, end] = match (self.bore[i], saw) {
            (true, _) => [r, 0.0],
            // A sawn end is as wide as it was.
            (false, UNCUT) => [tip_radius(r), tip_radius(own)],
            (false, _) => [r, tip_radius(own)],
        };
        DeadPiece {
            on: if on_dead { self.laid[p] } else { s.parent },
            on_dead,
            onward: false,
            key: s.key,
            year: self.year,
            at: if on_dead { at / self.end[p] } else { at }.min(1.0) as f32,
            off: match is_cane(self.arena, i) {
                true => turned.within(sub(s.base_v3(), foot)),
                false => [0.0; 3],
            },
            way: turned.within(scale(sub(s.tip_v3(), s.base_v3()), self.end[i])),
            side: turned.within(s.side_v3()),
            radius: r as f32,
            tip: tip as f32,
            wide: [own as f32, end as f32],
            born: s.birth_year.into(),
            rings,
            heartwood,
            saw,
        }
    }

    /// An old piece whose living limb has died: it hangs on that limb's piece.
    fn follow(&mut self, k: usize, mut p: DeadPiece) {
        let segs = &self.arena.segs;
        let root = self.root[k] as usize;
        let was = Turned::segment(&segs[root]);
        let now = Turned::segment(&segs[self.bearer[root] as usize]);
        for v in [&mut p.off, &mut p.way, &mut p.side] {
            *v = now.within(was.out(*v));
        }
        if p.on_dead {
            p.on = self.moved[p.on as usize];
        } else {
            p.at = (f64::from(p.at) / self.end[root]).min(1.0) as f32;
            (p.on, p.on_dead, p.onward) = (self.laid[root], true, false);
        }
        self.moved[k] = self.out.len() as u32;
        self.out.push(p);
    }

    /// Hangs what stands past a living limb's last bud on its dead end.
    fn hang_on_ends(&mut self) {
        for (k, p) in self.out.iter_mut().enumerate() {
            let end = self.ends.get(&p.on).filter(|end| end.piece < k as u32);
            let Some(end) = end.filter(|_| !p.on_dead && p.off == [0.0; 3]) else {
                continue;
            };
            let past = f64::from(p.at) - end.from;
            if past * self.arena.segs[p.on as usize].length > JOINT_M {
                p.at = (past / (end.to - end.from)).min(1.0) as f32;
                (p.on, p.on_dead, p.onward) = (end.piece, true, false);
            }
        }
    }

    /// Gives each new piece at least the girth of the thickest it bears, so
    /// that it stands as long.
    fn widen(&mut self, new: impl Fn(usize) -> bool) {
        let mut borne = vec![0.0f32; self.out.len()];
        for k in (0..self.out.len()).rev() {
            let p = &mut self.out[k];
            if new(k) {
                p.wide[1] = p.wide[1].max(borne[k]);
                p.wide[0] = p.wide[0].max(p.wide[1]);
            }
            if p.on_dead {
                let on = p.on as usize;
                borne[on] = borne[on].max(p.wide[0]);
            }
        }
    }
}
