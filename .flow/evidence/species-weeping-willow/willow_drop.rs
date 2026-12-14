// Run as a telperion-core example. Distances in metres.
use telperion_core::{pipeline, presets::Preset, tree::NodeKind};
fn main() {
    for seed in [1, 7, 42] {
        let mut f = Preset::WeepingWillow.parameters();
        f.skeleton.seed = seed;
        for reach in [f.traits.form.twig_reach_m, 5.0] {
            f.traits.form.twig_reach_m = reach;
            let tree = pipeline::build(&f, pipeline::Request::default())
                .unwrap()
                .skeleton
                .tree;
            let mut drops = vec![];
            let mut low = 0;
            let mut steep = 0;
            let mut height = 0.0_f64;
            let mut min_x = 0.0_f64;
            let mut max_x = 0.0_f64;
            for (i, n) in tree.nodes.iter().enumerate() {
                height = height.max(n.position.y);
                min_x = min_x.min(n.position.x);
                max_x = max_x.max(n.position.x);
                if n.kind != NodeKind::Twig
                    || tree.nodes.get(i + 1).is_some_and(|m| m.branch == n.branch)
                {
                    continue;
                }
                let base = &tree.nodes[n.branch as usize];
                if tree.nodes[base.parent.unwrap() as usize].kind == NodeKind::Twig {
                    continue;
                }
                drops.push(base.position.y - n.position.y);
                low += usize::from(n.position.y <= 0.221);
                let last = n.position - tree.nodes[n.parent.unwrap() as usize].position;
                steep += usize::from(last.normalized().y < -0.95);
            }
            drops.sort_by(f64::total_cmp);
            let n = drops.len();
            println!(
                "{seed} reach {reach} H {height:.2} X {:.2} n {n} median {:.2} p90 {:.2} \
                 max {:.2} steep {steep} near_floor {low}",
                max_x - min_x,
                drops[n / 2],
                drops[n * 9 / 10],
                drops[n - 1]
            );
        }
    }
}
