//! A tree on its way through these tests: as the forest draws it, with every
//! leaf and twig, and as it truly looks.
use super::*;

/// One tree of `preset`, and how to stand it somewhere.
pub(super) struct Subject {
    pub(super) gpu: Gpu,
    pub(super) family: Family,
    pub(super) tree: TreeMesh,
    /// Itself with every leaf and twig, once it was asked for.
    full: RefCell<Option<Whole>>,
}

/// A forest without a tree, and one with every leaf and twig of it.
pub(super) struct Whole {
    pub(super) bare: Lent,
    pub(super) tree: Lent,
}

impl Whole {
    /// The view without the tree and with it, under each of `scenes`.
    pub(super) fn views(
        &mut self,
        tall: f64,
        distance: f64,
        screen: ([u32; 2], f64),
        scenes: &[SceneRow],
    ) -> Vec<[Seen; 2]> {
        let bare = lit_by(&mut self.bare, tall, distance, screen, scenes);
        NEARER.set(1e4);
        // Its near wood is packed as it is first drawn.
        OWN_ALONE.set(true);
        let whole = lit_by(&mut self.tree, tall, distance, screen, scenes);
        OWN_ALONE.set(false);
        NEARER.set(1.0);
        let mut near = self.tree.hero_pool.slots_mut();
        let wood = near.next().and_then(|slot| slot.detail_curve);
        assert!(wood.unwrap().twigs == TwigSpan::default(), "gathered twigs");
        let pairs = bare.into_iter().zip(whole);
        pairs.map(|(bare, whole)| [bare, whole]).collect()
    }
}

/// The tree as it truly looks in a square window round the view's middle.
pub(super) struct CloseUp {
    pub(super) side: u32,
    pub(super) shown: Shown,
}

impl CloseUp {
    /// What `seen` hides of the `bare` view, each for that of the true tree.
    pub(super) fn beside(&self, bare: &Seen, seen: &Seen) -> Shown {
        let [bare, seen] = [bare, seen].map(|of| of.middle(self.side));
        Shown::of(&bare, &seen).beside(&self.shown)
    }
}

impl Subject {
    pub(super) fn grown(preset: Preset, age: f64) -> Option<Self> {
        let mut family = preset.parameters();
        family.age = age;
        Self::of(family)
    }

    pub(super) fn of(family: Family) -> Option<Self> {
        let gpu = lent::gpu()?;
        let tree = mesh::drawn(&family).unwrap();
        Some(Self {
            gpu,
            family,
            tree,
            full: RefCell::default(),
        })
    }

    pub(super) fn stood(&self, away: f64, policy: TierPolicy, scene: SceneRow) -> Lent {
        let mut forest = Lent::new(&self.gpu);
        let at = TreePlacement::new(Vec3::new(0.0, 0.0, away), 0.4);
        forest.add_tree(&self.tree, &self.family, at).unwrap();
        forest.set_tier_policy(policy);
        forest.set_scene(scene);
        forest
    }

    /// The view without the tree, and what hides it with every leaf and twig.
    pub(super) fn bounds(&self, scene: SceneRow, distance: f64) -> (Seen, Shown) {
        self.bounds_under(&[scene], distance).remove(0)
    }

    pub(super) fn bounds_under(&self, scenes: &[SceneRow], distance: f64) -> Vec<(Seen, Shown)> {
        let views = self.views(scenes, distance, (self.window(distance), 1.0));
        let bounds = |[bare, whole]: [Seen; 2]| {
            let full = Shown::of(&bare, &whole);
            (bare, full)
        };
        views.into_iter().map(bounds).collect()
    }

    /// The view without the tree and with every leaf and twig of it.
    pub(super) fn views(
        &self,
        scenes: &[SceneRow],
        distance: f64,
        screen: ([u32; 2], f64),
    ) -> Vec<[Seen; 2]> {
        let mut full = self.full.borrow_mut();
        let full = full.get_or_insert_with(|| self.whole(scenes[0]));
        full.views(self.tall(), distance, screen, scenes)
    }

    /// The view without the tree, which stands far behind the eye.
    pub(super) fn bare(&self, scene: SceneRow, distance: f64) -> Seen {
        let mut forest = self.stood(900.0, TierPolicy::default(), scene);
        drawn(&mut forest, self, distance)
    }

    /// The tree as a near one, to be drawn with every leaf and twig.
    pub(super) fn whole(&self, scene: SceneRow) -> Whole {
        let every = TierPolicy {
            hero_px: 0.0,
            ..TierPolicy::default()
        };
        OWN_ALONE.set(true);
        let [bare, tree] = [900.0, 0.0].map(|away| self.stood(away, every, scene));
        OWN_ALONE.set(false);
        Whole { bare, tree }
    }

    /// How much sky it hides from there, on a picture so large that every petal
    /// and twig fills pixels of its own. One from closer by would not do: it
    /// shows another side of the crown, up to 8 % less of a Sargent cherry at
    /// 25 m than at 200 m.
    pub(super) fn truth(&self, scene: SceneRow, distance: f64) -> f64 {
        let larger = (4.0 * distance / DISTANCES[0]).round();
        let side = (1.15 * self.across() * metre(distance) * larger).round() as u32;
        let views = self.views(&[scene], distance, ([side; 2], larger));
        let [bare, whole] = &views[0];
        Shown::of(bare, whole).hides / (larger * larger)
    }

    /// A window round its middle as seen from there, drawn so much larger that
    /// a twig is no wider than it is, and brought down to its size again.
    pub(super) fn close_up(&self, scene: SceneRow, distance: f64) -> CloseUp {
        let metre = metre(distance);
        let side = 2 * (0.5 * metre * (1.2 * self.across()).min(TRUE[0])).round() as u32;
        let larger = (TRUE[1] / metre).ceil() as u32;
        let screen = ([side * larger; 2], f64::from(larger));
        let views = self.views(&[scene], distance, screen).remove(0);
        let [bare, whole] = views.map(|seen| seen.smaller(larger as usize, side as usize));
        CloseUp {
            side,
            shown: Shown::of(&bare, &whole),
        }
    }

    pub(super) fn tall(&self) -> f64 {
        self.tree.bounds.max.y
    }

    /// The part of the screen it fills from there and a quarter more, so that
    /// no sky far beside it is drawn: its pixels are those of the whole screen.
    pub(super) fn window(&self, distance: f64) -> [u32; 2] {
        let (min, max) = (self.tree.bounds.min, self.tree.bounds.max);
        let wide = min.x.abs().max(max.x).hypot(min.z.abs().max(max.z));
        // Its near side looks larger.
        let nearest = (distance - wide).max(0.1 * distance);
        let half = 1.25 * wide.max(0.5 * self.tall() - min.y.min(0.0)) * metre(nearest);
        SCREEN.map(|most| most.min(2 * half.ceil() as u32 + 16))
    }

    /// The most it is wide or high.
    pub(super) fn across(&self) -> f64 {
        let size = self.tree.bounds.max - self.tree.bounds.min;
        size.x.hypot(size.z).max(size.y)
    }
}
