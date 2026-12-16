use super::*;
use telperion_core::surface::CambialSite;

#[test]
fn hero_reuses_curve_across_site_changes() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let (mut mesh, _) = tree("ordinary");
    let hero = hero_pose(
        mesh.bounds,
        f64::from(SIZE.0) / f64::from(SIZE.1),
        GROUND_REACH,
    );
    let run = mesh
        .curve
        .runs
        .iter()
        .find(|r| r.trunk && r.count > 3)
        .unwrap();
    let p = mesh.curve.points[(run.first + 2) as usize];
    let scar = CambialSite {
        first: run.first,
        direction: [p.normal.x as f32, p.normal.y as f32, p.normal.z as f32],
        along: p.along as f32,
        span: 0.5,
        amplitude: 0.04,
        sharpness: 8.,
        fold: 0.04,
    };
    let mut draw = |sites: &[CambialSite]| {
        mesh.curve.sites = sites.to_vec();
        renderer.submit(&mesh).unwrap();
        render(&mut renderer, &hero, SIZE.0, SIZE.1).unwrap();
        let report = renderer.curve_report().unwrap();
        assert_eq!(report.overrun, 0);
        compare(&renderer, &mesh.curve, &hero, SIZE, report.scale);
        renderer.curve_mesh().unwrap().0
    };
    let plain = draw(&[]);
    let raised = draw(&[scar]);
    assert!(plain != raised);
    assert!(draw(&[]) == plain);
    assert!(draw(&[scar]) == raised);
}
