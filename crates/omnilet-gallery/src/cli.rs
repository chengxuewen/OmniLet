//! CLI argument parsing for the gallery binary.

use std::path::PathBuf;

use crate::GalleryError;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliOptions {
    pub web_dir: Option<PathBuf>,
    pub hmi_dir: Option<PathBuf>,
    pub backend: Option<String>,
    pub web_engine: Option<String>,
    pub web_probe: Option<String>,
    pub dump_layout: Option<(String, PathBuf)>,
    pub build_only: bool,
    pub no_build: bool,
    pub list_backends: bool,
    pub check: bool,
    pub smoke: bool,
    pub help: bool,
}

pub fn usage() -> &'static str {
    "usage: omnilet-gallery --web-dir <dir> --hmi-dir <dir> [--backend <id>] [--web-engine <wkwebview|cef>] [--web-probe <wkwebview|cef>] [--dump-layout <id> <path>] [--check] [--smoke] [--list-backends] [--help]"
}

pub fn parse_args<I, S>(args: I) -> Result<CliOptions, GalleryError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut options = CliOptions::default();
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        let arg = arg.as_ref();
        match arg {
            "--help" | "-h" => options.help = true,
            "--build-only" => options.build_only = true,
            "--no-build" => options.no_build = true,
            "--list-backends" => options.list_backends = true,
            "--check" => options.check = true,
            "--smoke" => options.smoke = true,
            "--web-dir" | "--hmi-dir" | "--backend" | "--web-engine" | "--web-probe" => {
                let value = iter
                    .next()
                    .ok_or_else(|| GalleryError::Cli(format!("missing value for {arg}")))?;
                let value = value.as_ref().to_string();
                match arg {
                    "--web-dir" => options.web_dir = Some(PathBuf::from(value)),
                    "--hmi-dir" => options.hmi_dir = Some(PathBuf::from(value)),
                    "--backend" => options.backend = Some(value),
                    "--web-engine" | "--web-probe" => {
                        if value != "wkwebview" && value != "cef" {
                            let label = if arg == "--web-engine" {
                                "web engine"
                            } else {
                                "web probe"
                            };
                            return Err(GalleryError::Cli(format!("invalid {label}: {value}")));
                        }
                        if arg == "--web-engine" {
                            options.web_engine = Some(value);
                        } else {
                            options.web_probe = Some(value);
                        }
                    }
                    _ => unreachable!(),
                }
            }
            "--dump-layout" => {
                let engine = iter
                    .next()
                    .ok_or_else(|| GalleryError::Cli("missing value for --dump-layout".into()))?;
                let path = iter
                    .next()
                    .ok_or_else(|| GalleryError::Cli("missing value for --dump-layout".into()))?;
                options.dump_layout = Some((engine.as_ref().to_string(), PathBuf::from(path.as_ref())));
            }
            other => return Err(GalleryError::Cli(format!("unknown argument '{other}'"))),
        }
    }
    if options.build_only && (options.check || options.smoke) {
        return Err(GalleryError::Cli(
            "--build-only cannot combine with --check/--smoke".into(),
        ));
    }
    if options.check && options.smoke {
        return Err(GalleryError::Cli(
            "--check and --smoke are mutually exclusive".into(),
        ));
    }
    Ok(options)
}
