use omnilet_displaylist::decode;
use omnilet_hmi_render::renderer::rasterize;

const CARD_GOLDEN: &[u8] = include_bytes!(
    "../../../compiler/tests/golden-output/hmi-static-card-dev/pages/index/index.hmi.bin"
);

#[cfg(target_os = "macos")]
const CARD_PNG: &[u8] = include_bytes!("golden/d4-compiler-card-macos.png");
#[cfg(not(target_os = "macos"))]
const CARD_PNG: &[u8] = include_bytes!("golden/d4-compiler-card.png");

#[test]
fn compiler_card_v3_renders_to_golden_png() {
    let list = decode(CARD_GOLDEN).expect("decode compiler v3 golden");
    let frame = rasterize(&list).expect("rasterize compiler v3 golden");
    assert_eq!(frame.width, 375);
    assert_eq!(frame.height, 667);
    assert_eq!(frame.png, rasterize(&list).expect("repeat render").png);
    assert_eq!(frame.png.as_slice(), CARD_PNG);
}
