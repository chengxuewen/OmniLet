use omnilet_cef::osr::{bgra_to_rgba, physical_osr_size, validate_device_scale};
use omnilet_cef::{BootOptions, CefBackend};

#[test]
fn osr_device_scale_defaults_to_one() {
    assert_eq!(BootOptions::default().device_scale_factor, 1.0);
    assert_eq!(validate_device_scale(1.0), Ok(1.0));
    assert_eq!(physical_osr_size(1024, 712, 1.0), Ok((1024, 712)));
}

#[test]
fn osr_frame_physical_dimensions_scale_two() {
    assert_eq!(physical_osr_size(1024, 712, 2.0), Ok((2048, 1424)));
    assert_eq!(physical_osr_size(1024, 712, 1.5), Ok((1536, 1068)));
    let scaled_bytes = vec![0x80u8; 2048 * 1424 * 4];
    let rgba = bgra_to_rgba(2048, 1424, &scaled_bytes).expect("physical OSR frame accepted");
    assert_eq!(rgba.len(), 2048 * 1424 * 4);
    assert!(bgra_to_rgba(1024, 712, &scaled_bytes).is_none());
}

#[test]
fn osr_invalid_scale_rejected() {
    for scale in [0.0_f32, -1.0, f32::NAN, f32::INFINITY] {
        assert!(validate_device_scale(scale).is_err(), "{scale}");
        assert!(physical_osr_size(1024, 712, scale).is_err(), "{scale}");
    }
    let error = CefBackend::boot_with(BootOptions {
        device_scale_factor: 0.0,
        ..Default::default()
    })
    .expect_err("invalid scale must fail boot");
    assert!(
        error.to_string().contains("invalid device scale factor"),
        "{error}"
    );
}
