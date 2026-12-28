use omnilet_gallery::backend::build_probe_table;
use omnilet_gallery::cli::{CliOptions, parse_args, usage};
use omnilet_gallery::smoke::backend_lines;

#[test]
fn cli_parses_supported_flags_and_rejects_bad_combinations() {
    let options = parse_args([
        "--web-dir",
        "build/gallery/web",
        "--hmi-dir",
        "build/gallery/hmi",
        "--backend",
        "vulkan",
        "--no-build",
    ])
    .expect("valid cli");
    assert_eq!(
        options,
        CliOptions {
            web_dir: Some("build/gallery/web".into()),
            hmi_dir: Some("build/gallery/hmi".into()),
            backend: Some("vulkan".into()),
            no_build: true,
            ..Default::default()
        }
    );
    assert!(parse_args(["--help"]).expect("help").help);
    assert!(parse_args(["--list-backends"]).expect("list").list_backends);
    assert!(parse_args(["--check"]).expect("check").check);
    assert!(parse_args(["--smoke"]).expect("smoke").smoke);
    assert!(parse_args(["--build-only"]).expect("build").build_only);
    assert!(parse_args(["--bogus"]).is_err());
    assert!(parse_args(["--backend"]).is_err());
    assert!(parse_args(["--build-only", "--check"]).is_err());
    assert!(parse_args(["--check", "--smoke"]).is_err());
    let help = usage();
    for flag in [
        "--web-dir",
        "--hmi-dir",
        "--backend",
        "--check",
        "--smoke",
        "--list-backends",
        "--help",
    ] {
        assert!(help.contains(flag), "usage missing {flag}");
    }
}

#[test]
fn backend_list_lines_include_enabled_and_disabled_reasons() {
    let entries = build_probe_table(Ok("vk-device".into()), Err("no gl".into()));
    let lines = backend_lines(&entries);
    assert_eq!(lines.len(), 6);
    assert_eq!(
        lines[0],
        "BACKEND id=vulkan kind=native label=Vulkan status=enabled reason=vk-device"
    );
    assert_eq!(
        lines[1],
        "BACKEND id=gl kind=native label=OpenGL/GLES status=disabled reason=no gl"
    );
    assert!(lines[2].contains("id=metal") && lines[2].contains("status=disabled"));
    assert!(lines[3].contains("id=dx12") && lines[3].contains("status=disabled"));
    assert!(lines[4].contains("id=webgl") && lines[4].contains("kind=web"));
    assert!(lines[5].contains("id=webgpu") && lines[5].contains("status=disabled"));
    assert!(lines.iter().all(|line| line.starts_with("BACKEND ")));
}
