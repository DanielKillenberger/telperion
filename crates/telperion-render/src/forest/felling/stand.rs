//! Felling in a forest: which trees are cut, their falls stepped, each hinge
//! written into the descriptor every pass reads, and the moving envelopes
//! pressed on the trees they pass (`forest-physical-felling`). No mesh is
//! rebuilt: a fall changes one descriptor lane and the tree's bounds.
use std::collections::BTreeMap;

use telperion_core::{math::Vec3, surface::Bounds};

use super::{
    aim,
    pick::{ray_tree, TreePick},
    Fall, FellShape, FellSphere, FellState, GroundHeight, DEFAULT_CUT_HEIGHT_M, PUSH_PER_SPEED,
};
use crate::{
    device::{RenderError, Result},
    forest::{
        renderer::{union_bounds, ForestRenderer},
        tree::ForestTree,
    },
    wind::Contact,
};

/// Where to cut a tree and which way to fell it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FellCut {
    /// Height of the cut above the root collar, in metres; a short tree is
    /// cut a quarter of the way up instead.
    pub height_m: f64,
    /// Horizontal world direction `(x, z)` to fall in. Zero falls downhill,
    /// and on level ground away from the eye.
    pub aim: [f64; 2],
}

impl Default for FellCut {
    fn default() -> Self {
        Self {
            height_m: DEFAULT_CUT_HEIGHT_M,
            aim: [0.0; 2],
        }
    }
}

/// How many trees are in each felled state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FellingSummary {
    pub falling: usize,
    pub resting: usize,
    pub stumps: usize,
}

/// One felled tree as a HUD or an overlay reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreeFell {
    pub index: usize,
    pub state: FellState,
    /// How far it has turned from upright, the angle it lies at on its
    /// slope, and how fast it is turning.
    pub tilt_rad: f64,
    pub rest_tilt_rad: f64,
    pub speed_rad_s: f64,
    pub cut_height_m: f64,
    pub aim: [f64; 2],
}

/// Every felled tree of a forest and what the falls press on.
#[derive(Default)]
pub(crate) struct Fellings {
    falls: BTreeMap<usize, Fall>,
    /// The caller's own contacts (`set_contacts`), apart from the falls'.
    pressed: Vec<Contact>,
    spheres: Vec<FellSphere>,
    ground: Option<GroundHeight>,
}

impl Fellings {
    fn height(&self, x: f64, z: f64) -> f64 {
        self.ground.as_ref().map_or(0.0, |ground| ground(x, z))
    }

    /// Whether tree `id` has been cut, whatever became of it since.
    pub(crate) fn cut(&self, id: usize) -> bool {
        self.falls.contains_key(&id)
    }

    /// What presses on tree `id`: nothing once it is cut, since no limb of
    /// a falling tree or a stump answers its own envelope.
    pub(crate) fn pressing<'a>(&self, id: usize, contacts: &'a [Contact]) -> &'a [Contact] {
        if self.cut(id) {
            &[]
        } else {
            contacts
        }
    }

    /// Whether a fall bears on the tree standing at `at` under a crown
    /// `radius` wide: one still falling can reach it, or one that has come
    /// down left its limbs `moving`.
    fn bears_on(&self, at: Vec3, radius: f64, moving: impl Fn() -> bool) -> bool {
        self.falls.values().any(|fall| {
            let base = fall.shape().base;
            (at.x - base.x).hypot(at.z - base.z) <= fall.reach() + radius
                && (fall.state() == FellState::Falling || moving())
        })
    }
}

/// The envelope spheres as contacts, each pushing as hard as it moves.
pub(super) fn pushes(spheres: &[FellSphere]) -> impl Iterator<Item = Contact> + '_ {
    let push = |s: &FellSphere| s.velocity.map(|v| v * PUSH_PER_SPEED as f32);
    spheres
        .iter()
        .filter_map(move |s| Contact::new(s.centre, s.radius, push(s)).ok())
}

/// The widest a box reaches from the trunk's axis.
fn radius_about_axis(b: Bounds) -> f64 {
    b.min
        .x
        .abs()
        .max(b.max.x.abs())
        .max(b.min.z.abs())
        .max(b.max.z.abs())
}

fn crown_radius(tree: &ForestTree) -> f64 {
    radius_about_axis(tree.crown.unwrap_or(tree.local_bounds))
}

fn shape_of(tree: &ForestTree) -> FellShape {
    let height = tree.local_bounds.max.y.max(0.5);
    FellShape {
        base: tree.placement.position,
        height,
        crown_base: tree
            .crown
            .map_or(0.5 * height, |c| c.min.y.clamp(0.0, height)),
        crown_radius: crown_radius(tree),
    }
}

/// A point of the standing tree above a cut at `cut`, turned `tilt` radians
/// about the horizontal unit `axis` through the pivot, as `forest_fell.wgsl`
/// turns it.
pub(super) fn hinged(p: Vec3, cut: f64, axis: [f64; 2], tilt: f64) -> Vec3 {
    let pivot = Vec3::new(0.0, cut, 0.0);
    let axis = Vec3::new(axis[0], 0.0, axis[1]);
    let v = p - pivot;
    let (sin, cos) = tilt.sin_cos();
    pivot + v * cos + axis.cross(v) * sin + axis * (axis.dot(v) * (1.0 - cos))
}

/// The box a felled tree fills in its own frame: its stump, its log where
/// it lies or turns, and while it falls the air it is still leaving.
fn felled_bounds(local: Bounds, cut: f64, axis: [f64; 2], fall: &Fall) -> Bounds {
    let stump = Bounds {
        min: local.min,
        max: Vec3::new(local.max.x, cut.min(local.max.y), local.max.z),
    };
    if fall.state() == FellState::StumpOnly {
        return stump;
    }
    let (a, b) = (Vec3::new(local.min.x, cut, local.min.z), local.max);
    let mut out = match fall.state() {
        FellState::Falling => local,
        _ => stump,
    };
    for corner in 0..8 {
        let pick =
            |bit: usize, low: f64, high: f64| if corner >> bit & 1 == 0 { low } else { high };
        let p = hinged(
            Vec3::new(pick(0, a.x, b.x), pick(1, a.y, b.y), pick(2, a.z, b.z)),
            cut,
            axis,
            fall.tilt(),
        );
        out = union_bounds(out, Bounds { min: p, max: p });
    }
    out
}

impl ForestRenderer {
    /// The ground the trees stand on, for a fall to aim down and land on.
    /// `None` is the scene's flat ground at height zero.
    pub fn set_ground_height(&mut self, ground: Option<GroundHeight>) {
        self.felling.ground = ground;
    }

    /// Height of the ground in metres at `(x, z)` (`set_ground_height`).
    pub fn terrain_height_at(&self, x: f64, z: f64) -> f64 {
        self.felling.height(x, z)
    }

    /// The standing tree the ray from `origin` along `direction` meets
    /// first, against each tree's bole and crown.
    pub fn pick_tree(&self, origin: Vec3, direction: Vec3) -> Option<TreePick> {
        let length = direction.length();
        if !origin.is_finite() || !length.is_finite() || length <= 1e-12 {
            return None;
        }
        let direction = direction * (1.0 / length);
        self.trees
            .iter()
            .enumerate()
            .filter(|(index, _)| !self.felling.cut(*index))
            .filter_map(|(index, tree)| {
                let distance = ray_tree(
                    tree.placement.local_point(origin),
                    tree.placement.local_direction(direction),
                    tree.local_bounds,
                    tree.crown,
                )?;
                Some(TreePick {
                    index,
                    distance,
                    point: origin + direction * distance,
                })
            })
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }

    /// Where tree `tree` is in its felling; a tree never cut is standing.
    pub fn fell_state(&self, tree: usize) -> FellState {
        self.felling
            .falls
            .get(&tree)
            .map_or(FellState::Standing, Fall::state)
    }

    /// Cuts standing tree `tree` and starts its fall. `eye` is where the
    /// viewer stands, for a tree on level ground with no aim given. `false`
    /// for a tree already cut.
    pub fn fell_tree(&mut self, tree: usize, cut: FellCut, eye: Vec3) -> Result<bool> {
        let Some(standing) = self.trees.get(tree) else {
            return Err(RenderError::InvalidInput(format!(
                "tree {tree} is not placed; the forest holds {}",
                self.trees.len()
            )));
        };
        if !(cut.height_m.is_finite() && cut.height_m > 0.0) {
            return Err(RenderError::InvalidInput(format!(
                "a cut must be above the root collar, got {} m",
                cut.height_m
            )));
        }
        if self.felling.cut(tree) {
            return Ok(false);
        }
        let shape = shape_of(standing);
        let ground = |x: f64, z: f64| self.felling.height(x, z);
        let fall = Fall::begin(
            shape,
            cut.height_m,
            aim(shape.base, cut.aim, eye, &ground),
            &ground,
        );
        self.felling.falls.insert(tree, fall);
        self.pose_fell(tree);
        self.fell_changed();
        Ok(true)
    }

    /// Advances every falling tree by `dt_seconds`, writes their hinges and
    /// presses their moving envelopes on the forest beside the caller's own
    /// contacts. The limbs they reach bend as the wind clock advances
    /// (`set_wind_time`) and spring back once the tree lies.
    pub fn step_felling(&mut self, dt_seconds: f64) -> FellingSummary {
        let moved: Vec<usize> = self
            .felling
            .falls
            .iter_mut()
            .filter_map(|(&tree, fall)| fall.step(dt_seconds).then_some(tree))
            .collect();
        for &tree in &moved {
            self.pose_fell(tree);
        }
        if !moved.is_empty() {
            self.fell_changed();
        }
        self.press_falls();
        self.felling_summary()
    }

    /// Clears tree `tree`'s lying log and leaves its rooted stump, as the
    /// years do. `false` unless the tree was resting.
    pub fn set_tree_stump_only(&mut self, tree: usize) -> bool {
        let cleared = self
            .felling
            .falls
            .get_mut(&tree)
            .is_some_and(Fall::clear_log);
        if cleared {
            self.pose_fell(tree);
            self.fell_changed();
        }
        cleared
    }

    /// Clears every lying log, and says how many.
    pub fn clear_fallen_logs(&mut self) -> usize {
        let lying: Vec<usize> = self
            .felling
            .falls
            .iter()
            .filter(|(_, fall)| fall.state() == FellState::Resting)
            .map(|(&tree, _)| tree)
            .collect();
        lying
            .into_iter()
            .filter(|&tree| self.set_tree_stump_only(tree))
            .count()
    }

    /// The falling trees' envelope spheres as of the last step.
    pub fn felling_contacts(&self) -> &[FellSphere] {
        &self.felling.spheres
    }

    /// Every cut tree, in tree order.
    pub fn felling_states(&self) -> Vec<TreeFell> {
        let state = |(&index, fall): (&usize, &Fall)| TreeFell {
            index,
            state: fall.state(),
            tilt_rad: fall.tilt(),
            rest_tilt_rad: fall.rest_tilt(),
            speed_rad_s: fall.speed(),
            cut_height_m: fall.cut_height(),
            aim: fall.aim(),
        };
        self.felling.falls.iter().map(state).collect()
    }

    pub fn felling_summary(&self) -> FellingSummary {
        let count = |state| {
            let in_state = |fall: &&Fall| fall.state() == state;
            self.felling.falls.values().filter(in_state).count()
        };
        FellingSummary {
            falling: count(FellState::Falling),
            resting: count(FellState::Resting),
            stumps: count(FellState::StumpOnly),
        }
    }

    /// Whether a fall bears on tree `tree`, from the cut until the limbs it
    /// struck are still: such a tree is drawn in detail and sways in full
    /// however small it stands on screen, since its limbs show the blow.
    pub(in crate::forest) fn under_fall(&self, tree: usize) -> bool {
        let standing = &self.trees[tree];
        let moving = || {
            let slot = self.hero_pool.get(tree);
            slot.is_some_and(|slot| slot.wind.contact_moved())
        };
        let at = standing.placement.position;
        self.felling.bears_on(at, crown_radius(standing), moving)
    }

    /// Forgets every fall with the forest's trees: nothing of them presses
    /// on what is planted next, and the caller's own contacts stay.
    pub(in crate::forest) fn clear_felling(&mut self) {
        self.felling.falls.clear();
        self.felling.spheres.clear();
        self.merge_contacts();
    }

    /// Keeps the caller's contacts and merges the falls' with them.
    pub(in crate::forest) fn press(&mut self, contacts: &[Contact]) {
        self.felling.pressed.clear();
        self.felling.pressed.extend_from_slice(contacts);
        self.merge_contacts();
    }

    fn press_falls(&mut self) {
        let spheres = self.felling.falls.iter();
        self.felling.spheres = spheres
            .flat_map(|(&tree, fall)| fall.spheres(tree))
            .collect();
        self.merge_contacts();
    }

    fn merge_contacts(&mut self) {
        self.contacts.clear();
        self.contacts.extend_from_slice(&self.felling.pressed);
        self.contacts.extend(pushes(&self.felling.spheres));
    }

    /// Writes tree `tree`'s hinge into its descriptor and its bounds, where
    /// it has been cut. A tree's next year keeps its fall through this.
    pub(in crate::forest) fn pose_fell(&mut self, tree: usize) {
        let Some(fall) = self.felling.falls.get(&tree) else {
            return;
        };
        let standing = &mut self.trees[tree];
        let [x, z] = fall.aim();
        let aim = standing.placement.local_direction(Vec3::new(x, 0.0, z));
        // Turning about `up x aim` carries the trunk toward `aim`.
        let axis = [aim.z, -aim.x];
        let cut = fall.cut_height();
        let tilt = match fall.state() {
            FellState::StumpOnly => -1.0,
            _ => fall.tilt(),
        };
        let local = felled_bounds(standing.local_bounds, cut, axis, fall);
        standing.world_bounds = standing.placement.world_bounds(local);
        self.gpu_table.trees_mut()[tree].fell =
            [axis[0] as f32, axis[1] as f32, tilt as f32, cut as f32];
    }

    /// A fall moved a tree: the forest's box follows it and every pass that
    /// cached where the trees stand draws again.
    fn fell_changed(&mut self) {
        self.bounds = self
            .trees
            .iter()
            .map(|t| t.world_bounds)
            .reduce(union_bounds);
        self.invalidate_growth();
    }
}
