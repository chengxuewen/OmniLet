use std::hint::black_box;
use std::time::Instant;

use omnilet_channel::{
    BinaryChannel, DownFrame, SharedRingBuffer, StructuredChannel,
};
use omnilet_patch::{Op, Patch};
use serde_json::{Value, json};

fn fixtures() -> Vec<(&'static str, DownFrame)> {
    let array_items: Vec<Value> = (0..100)
        .map(|i| json!({"id": i, "name": format!("item-{i}"), "active": i % 2 == 0}))
        .collect();
    let object = json!({
        "title": "config",
        "flags": {"a": true, "b": false},
        "limits": [1, 2, 3],
        "nested": {"deep": {"value": "x"}},
    });
    vec![
        (
            "single_set",
            DownFrame {
                seq: 1,
                patch: Patch::new(vec![Op::Set {
                    path: "/counter".into(),
                    value: json!(1),
                }]),
            },
        ),
        (
            "multi_op_mixed",
            DownFrame {
                seq: 42,
                patch: Patch::new(vec![
                    Op::Set {
                        path: "/label".into(),
                        value: json!("hello"),
                    },
                    Op::Set {
                        path: "/flag".into(),
                        value: json!(true),
                    },
                    Op::Set {
                        path: "/none".into(),
                        value: Value::Null,
                    },
                    Op::Set {
                        path: "/ratio".into(),
                        value: json!(1.5),
                    },
                    Op::Set {
                        path: "/items".into(),
                        value: json!([1, "two", {"three": 3}]),
                    },
                    Op::Delete {
                        path: "/obsolete".into(),
                    },
                ]),
            },
        ),
        (
            "unicode_text",
            DownFrame {
                seq: 7,
                patch: Patch::new(vec![Op::Set {
                    path: "/title".into(),
                    value: json!("万应画廊 ASCII 12345"),
                }]),
            },
        ),
        (
            "large_array",
            DownFrame {
                seq: 9,
                patch: Patch::new(vec![Op::Set {
                    path: "/items".into(),
                    value: Value::Array(array_items),
                }]),
            },
        ),
        (
            "large_object",
            DownFrame {
                seq: 12,
                patch: Patch::new(vec![Op::Set {
                    path: "/config".into(),
                    value: object,
                }]),
            },
        ),
        (
            "empty_patch",
            DownFrame {
                seq: 3,
                patch: Patch::new(vec![]),
            },
        ),
    ]
}

fn average_ns<F, R>(iterations: usize, warmup: usize, mut run: F) -> Result<f64, String>
where
    F: FnMut() -> Result<R, String>,
{
    for _ in 0..warmup {
        black_box(run()?);
    }
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(run()?);
    }
    let elapsed = start.elapsed().as_nanos();
    Ok(elapsed as f64 / iterations.max(1) as f64)
}

fn main() {
    let mut iterations = 10_000usize;
    let mut warmup = 1_000usize;
    let mut out: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--iterations" => {
                iterations = args
                    .next()
                    .and_then(|value| value.parse().ok())
                    .filter(|value| *value > 0)
                    .unwrap_or_else(|| fail("--iterations requires a positive integer"));
            }
            "--warmup" => {
                warmup = args
                    .next()
                    .and_then(|value| value.parse().ok())
                    .unwrap_or_else(|| fail("--warmup requires an integer"));
            }
            "--out" => {
                out = Some(
                    args.next()
                        .unwrap_or_else(|| fail("--out requires a path")),
                );
            }
            other => fail(&format!("unknown argument {other}")),
        }
    }
    let result = run(iterations, warmup).unwrap_or_else(|error| fail(&error));
    let text = serde_json::to_string_pretty(&result).expect("serialize benchmark JSON");
    if let Some(path) = out {
        std::fs::write(&path, format!("{text}\n")).unwrap_or_else(|error| {
            fail(&format!("write {path}: {error}"))
        });
    } else {
        println!("{text}");
    }
}

fn run(iterations: usize, warmup: usize) -> Result<Value, String> {
    let mut rows = Vec::new();
    for (name, frame) in fixtures() {
        let json_wire = StructuredChannel::encode_down(&frame).map_err(|e| e.to_string())?;
        let binary_wire = BinaryChannel::encode_down(&frame).map_err(|e| e.to_string())?;
        if binary_wire.len() >= json_wire.len() {
            return Err(format!(
                "{name}: binary={} is not smaller than json={}",
                binary_wire.len(),
                json_wire.len()
            ));
        }
        let json_encode_ns = average_ns(iterations, warmup, || {
            StructuredChannel::encode_down(&frame).map_err(|e| e.to_string())
        })?;
        let json_decode_ns = average_ns(iterations, warmup, || {
            StructuredChannel::decode_down(&json_wire).map_err(|e| e.to_string())
        })?;
        let binary_encode_ns = average_ns(iterations, warmup, || {
            BinaryChannel::encode_down(&frame).map_err(|e| e.to_string())
        })?;
        let binary_decode_ns = average_ns(iterations, warmup, || {
            BinaryChannel::decode_down(&binary_wire).map_err(|e| e.to_string())
        })?;
        let mut ring = SharedRingBuffer::new(64 * 1024).map_err(|e| e.to_string())?;
        let ring_push_pop_ns = average_ns(iterations, warmup, || {
            ring.push_frame(&frame).map_err(|e| e.to_string())?;
            ring.pop_frame()
                .map_err(|e| e.to_string())?
                .ok_or_else(|| "ring unexpectedly empty".to_string())
        })?;
        rows.push(json!({
            "name": name,
            "jsonBytes": json_wire.len(),
            "binaryBytes": binary_wire.len(),
            "jsonEncodeNs": json_encode_ns,
            "jsonDecodeNs": json_decode_ns,
            "binaryEncodeNs": binary_encode_ns,
            "binaryDecodeNs": binary_decode_ns,
            "ringPushPopNs": ring_push_pop_ns,
        }));
    }
    Ok(json!({
        "schemaVersion": 1,
        "iterations": iterations,
        "warmup": warmup,
        "fixtures": rows,
    }))
}

fn fail(message: &str) -> ! {
    eprintln!("envelope_bench: {message}");
    std::process::exit(2);
}
