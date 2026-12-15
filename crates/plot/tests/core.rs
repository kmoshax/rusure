use plot::{path, planner, servo, Machine, Pt};

#[test]
fn ik_and_fk_agree() {
    let m = Machine::default();
    let (l, r) = m.ik(Pt::new(0.0, 60.0)).unwrap();
    assert!((l - (180.0 - r)).abs() < 1e-3, "symmetric at x = 0: {l} {r}");
    for p in [Pt::new(0.0, 60.0), Pt::new(30.0, 80.0), Pt::new(-40.0, 30.0), Pt::new(44.0, 98.0)] {
        let (l, r) = m.ik(p).unwrap();
        let q = m.fk(l, r);
        assert!(p.dist(q) < 1e-3, "fk(ik({p:?})) = {q:?}");
    }
}

#[test]
fn whole_page_is_reachable() {
    assert!(Machine::default().page_reachable(1.0));
}

#[test]
fn two_opt_never_worse_than_greedy() {
    let mut rng = servo::Rng::new(7);
    let strokes: Vec<Vec<Pt>> = (0..200)
        .map(|_| {
            let a = Pt::new(rng.range(0.0, 74.0), rng.range(0.0, 90.0));
            vec![a, a + Pt::new(rng.range(-3.0, 3.0), rng.range(-3.0, 3.0))]
        })
        .collect();
    let g = path::order_greedy(strokes, Pt::default());
    let tg = path::stats(&g, Pt::default()).travel_mm;
    let o = path::two_opt(g, Pt::default(), 50);
    let to = path::stats(&o, Pt::default()).travel_mm;
    println!("greedy {tg:.0} mm, 2-opt {to:.0} mm");
    assert!(to <= tg);
}

#[test]
fn planner_reaches_every_point_and_is_faster() {
    let m = Machine::default();
    let square = vec![vec![Pt::new(10.0, 10.0), Pt::new(60.0, 10.0), Pt::new(60.0, 80.0), Pt::new(10.0, 80.0), Pt::new(10.0, 10.0)]];
    let fast = planner::plan(&m, &square, &planner::Limits::default());
    let slow = planner::plan(&m, &square, &planner::Limits::naive());
    let corner = m.page_to_robot(Pt::new(60.0, 80.0));
    assert!(fast.iter().any(|s| s.p.dist(corner) < 1e-3), "corner visited exactly");
    assert!(planner::duration(&fast) < planner::duration(&slow));
    assert_eq!(fast.last().unwrap().p, m.park);
}

#[test]
fn backlash_compensation_reduces_error() {
    let m = Machine::default();
    // zig-zag: every stroke reverses direction
    let s: Vec<Vec<Pt>> = (0..8).map(|i| {
        let y = 10.0 + i as f32 * 9.0;
        if i % 2 == 0 { vec![Pt::new(10.0, y), Pt::new(64.0, y)] } else { vec![Pt::new(64.0, y), Pt::new(10.0, y)] }
    }).collect();
    let sp = planner::plan(&m, &s, &planner::Limits::default());
    let raw = servo::simulate(&m, &sp, servo::ServoSpec::SG90, false, 1);
    let comp = servo::simulate(&m, &sp, servo::ServoSpec::SG90, true, 1);
    let (e0, _) = servo::error_mm(&s, &raw);
    let (e1, _) = servo::error_mm(&s, &comp);
    println!("mean error: raw {e0:.3} mm, compensated {e1:.3} mm");
    assert!(e1 < e0);
}
