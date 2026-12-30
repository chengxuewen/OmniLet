use omnilet_displaylist::Rect;
use omnilet_hmi_host::input::InputRouter;
use omnilet_hmi_render::layout::HitRegion;

fn hits(first_id: u32) -> Vec<HitRegion> {
    let mut out = vec![HitRegion {
        id: first_id,
        rect: Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        },
    }];
    for offset in 1..70u32 {
        out.push(HitRegion {
            id: first_id + offset,
            rect: Rect {
                x: 100.0 + offset as f32,
                y: 100.0,
                width: 5.0,
                height: 5.0,
            },
        });
    }
    out
}

#[test]
fn router_uses_lazy_rebuilt_index_after_replace_hits() {
    let first = hits(1);
    let mut router = InputRouter::new(first.clone());
    assert_eq!(router.down(5.0, 5.0), Some(1));
    assert_eq!(router.pressed(), Some(1));
    assert_eq!(router.up(5.0, 5.0), Some(1));
    assert_eq!(router.pressed(), None);

    let second = hits(1000);
    router.replace_hits(second.clone());
    assert_eq!(router.down(5.0, 5.0), Some(1000));
    assert_eq!(router.up(5.0, 5.0), Some(1000));

    assert_eq!(router.down(101.0, 100.5), Some(1001));
    assert_eq!(router.up(101.0, 100.5), Some(1001));

    let cloned = router.clone();
    assert!(format!("{cloned:?}").contains("InputRouter"));
    router.cancel();
    assert_eq!(router.pressed(), None);
}
