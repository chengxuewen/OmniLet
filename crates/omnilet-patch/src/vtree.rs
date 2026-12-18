//! Virtual-tree diff for L2 workers and `setData` producers (D15-1, Task 4.4).
//!
//! Produces the same key-path [`Patch`] contract as hand-built patches: recursive
//! object diffs, whole-array replacement (deterministic, no index shifting bugs),
//! RFC 6901 escaped pointers.

use crate::{Op, Patch};
use serde_json::Value;
use std::collections::BTreeSet;

/// Compute the minimal object-tree patch taking `previous` to `next`.
pub fn diff_vtree(previous: &Value, next: &Value) -> Patch {
    let mut ops = Vec::new();
    diff_value(previous, next, "", &mut ops);
    Patch::new(ops)
}

fn diff_value(previous: &Value, next: &Value, path: &str, ops: &mut Vec<Op>) {
    if previous == next {
        return;
    }
    match (previous, next) {
        (Value::Object(prev), Value::Object(next_obj)) => {
            let mut keys: BTreeSet<&String> = BTreeSet::new();
            keys.extend(prev.keys());
            keys.extend(next_obj.keys());
            for key in keys {
                let child = join_path(path, key);
                match (prev.get(key), next_obj.get(key)) {
                    (Some(_), None) => ops.push(Op::Delete { path: child }),
                    (None, Some(value)) => {
                        ops.push(Op::Set { path: child, value: value.clone() })
                    }
                    (Some(left), Some(right)) => diff_value(left, right, &child, ops),
                    (None, None) => {}
                }
            }
        }
        _ => ops.push(Op::Set { path: path.to_string(), value: next.clone() }),
    }
}

fn join_path(base: &str, key: &str) -> String {
    let escaped = key.replace('~', "~0").replace('/', "~1");
    if base.is_empty() {
        format!("/{escaped}")
    } else {
        format!("{base}/{escaped}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apply_patch;
    use serde_json::json;

    #[test]
    fn object_diff_roundtrips_through_apply() {
        let prev = json!({
            "user": {"name": "old", "age": 2},
            "list": [1, 2, 3],
            "remove": true,
            "a/b": 1
        });
        let next = json!({
            "user": {"name": "new", "age": 2},
            "list": [1, 2],
            "added": {"x": 9},
            "a/b": 2
        });
        let patch = diff_vtree(&prev, &next);
        assert!(!patch.ops.is_empty());
        assert_eq!(apply_patch(&prev, &patch).unwrap(), next);
    }

    #[test]
    fn identical_trees_produce_empty_patch() {
        let doc = json!({"a": [1, {"b": true}]});
        let patch = diff_vtree(&doc, &doc);
        assert!(patch.ops.is_empty());
        assert_eq!(apply_patch(&doc, &patch).unwrap(), doc);
    }

    #[test]
    fn escaped_keys_roundtrip() {
        let prev = json!({"a/b~c": 1});
        let next = json!({"a/b~c": 2});
        let patch = diff_vtree(&prev, &next);
        assert_eq!(
            patch.ops,
            vec![Op::Set { path: "/a~1b~0c".into(), value: json!(2) }]
        );
        assert_eq!(apply_patch(&prev, &patch).unwrap(), next);
    }

    #[test]
    fn apply_rejects_bad_paths_and_missing_parents() {
        let doc = json!({"a": {"b": 1}, "list": [1]});
        let bad = Patch::new(vec![Op::Set { path: "a".into(), value: json!(1) }]);
        assert!(apply_patch(&doc, &bad).is_err());
        let missing_parent = Patch::new(vec![Op::Set {
            path: "/missing/x".into(),
            value: json!(1),
        }]);
        assert!(apply_patch(&doc, &missing_parent).is_err());
        let bad_escape = Patch::new(vec![Op::Delete { path: "/a~2b".into() }]);
        assert!(apply_patch(&doc, &bad_escape).is_err());
        let bad_index = Patch::new(vec![Op::Set {
            path: "/list/4".into(),
            value: json!(1),
        }]);
        assert!(apply_patch(&doc, &bad_index).is_err());
        let root_delete = Patch::new(vec![Op::Delete { path: String::new() }]);
        assert!(apply_patch(&doc, &root_delete).is_err());
    }
}
