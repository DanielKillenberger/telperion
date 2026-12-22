//! Boxes in a tree, for the ray tracer that checks the light.
use telperion_core::math::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Box3 {
    pub low: [f32; 3],
    pub high: [f32; 3],
}

impl Box3 {
    pub const EMPTY: Self = Self {
        low: [f32::INFINITY; 3],
        high: [f32::NEG_INFINITY; 3],
    };

    /// Round a point; a hair is added, since these are float32.
    pub fn ball(at: Vec3, radius: f64) -> Self {
        let (at, r) = ([at.x, at.y, at.z], radius + 1e-5);
        Self {
            low: at.map(|v| (v - r) as f32),
            high: at.map(|v| (v + r) as f32),
        }
    }

    pub fn join(self, o: Self) -> Self {
        Self {
            low: std::array::from_fn(|a| self.low[a].min(o.low[a])),
            high: std::array::from_fn(|a| self.high[a].max(o.high[a])),
        }
    }

    fn middle(&self, axis: usize) -> f32 {
        self.low[axis] + self.high[axis]
    }

    /// Where the ray enters, if it does before `far`.
    fn enter(&self, o: [f32; 3], inverse: [f32; 3], far: f32) -> Option<f32> {
        let (mut near, mut far) = (0.0f32, far);
        for a in 0..3 {
            let t0 = (self.low[a] - o[a]) * inverse[a];
            let t1 = (self.high[a] - o[a]) * inverse[a];
            near = near.max(t0.min(t1));
            far = far.min(t0.max(t1));
        }
        (near <= far).then_some(near)
    }
}

/// `count` of zero is a branch whose children stand at `first`.
#[derive(Clone, Copy, Debug)]
struct Node {
    bounds: Box3,
    first: u32,
    count: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Bvh {
    nodes: Vec<Node>,
    order: Vec<u32>,
}

const LEAF: usize = 4;

impl Bvh {
    pub fn of(boxes: &[Box3]) -> Self {
        let mut out = Self {
            nodes: Vec::with_capacity(boxes.len() / 2 + 1),
            order: (0..boxes.len() as u32).collect(),
        };
        if boxes.is_empty() {
            return out;
        }
        let leaf = |first: usize, count: usize| Node {
            bounds: Box3::EMPTY,
            first: first as u32,
            count: count as u32,
        };
        out.nodes.push(leaf(0, boxes.len()));
        let mut open = vec![0usize];
        while let Some(i) = open.pop() {
            let (first, count) = (out.nodes[i].first as usize, out.nodes[i].count as usize);
            let items = &mut out.order[first..first + count];
            let bounds = (items.iter()).fold(Box3::EMPTY, |b, &k| b.join(boxes[k as usize]));
            out.nodes[i].bounds = bounds;
            if count <= LEAF {
                continue;
            }
            let long = |a: &usize| bounds.high[*a] - bounds.low[*a];
            let axis = (0..3)
                .max_by(|a, b| long(a).total_cmp(&long(b)))
                .expect("three axes");
            let half = count / 2;
            items.select_nth_unstable_by(half, |&a, &b| {
                let middle = |k: u32| boxes[k as usize].middle(axis);
                middle(a).total_cmp(&middle(b))
            });
            let child = out.nodes.len();
            out.nodes.push(leaf(first, half));
            out.nodes.push(leaf(first + half, count - half));
            out.nodes[i].first = child as u32;
            out.nodes[i].count = 0;
            open.extend([child, child + 1]);
        }
        out
    }

    pub fn bounds(&self) -> Box3 {
        self.nodes.first().map_or(Box3::EMPTY, |n| n.bounds)
    }

    /// Offers every item whose box the ray meets before `far`; `visit` gives
    /// back how far still matters, and a negative distance ends the walk.
    pub fn walk(&self, o: Vec3, d: Vec3, far: f64, mut visit: impl FnMut(usize) -> f64) {
        let o = [o.x, o.y, o.z].map(|v| v as f32);
        let inverse = [d.x, d.y, d.z].map(|v| (1.0 / v) as f32);
        let mut far = far as f32;
        let mut open = [0u32; 64];
        let mut left = usize::from(!self.nodes.is_empty());
        while left > 0 {
            left -= 1;
            let node = &self.nodes[open[left] as usize];
            if node.bounds.enter(o, inverse, far).is_none() {
                continue;
            }
            if node.count > 0 {
                let items = node.first as usize..(node.first + node.count) as usize;
                for &item in &self.order[items] {
                    far = visit(item as usize) as f32;
                    if far < 0.0 {
                        return;
                    }
                }
                continue;
            }
            let [a, b] = [node.first, node.first + 1];
            let at = |k: u32| self.nodes[k as usize].bounds.enter(o, inverse, far);
            let later = at(a).unwrap_or(f32::INFINITY) > at(b).unwrap_or(f32::INFINITY);
            let (near, away) = if later { (b, a) } else { (a, b) };
            open[left] = away;
            open[left + 1] = near;
            left += 2;
        }
    }
}
