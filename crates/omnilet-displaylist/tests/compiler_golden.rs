use omnilet_displaylist::{DisplayList, NodeRole, Op, decode};

const CARD_GOLDEN: &[u8] =
    include_bytes!("../../../compiler/tests/golden-output/hmi-static-card-dev/pages/index/index.hmi.bin");
const NESTED_GOLDEN: &[u8] =
    include_bytes!("../../../compiler/tests/golden-output/semantic-nested-dev/pages/index/index.hmi.bin");

fn assert_golden(
    bytes: &[u8],
    expected_roles: &[NodeRole],
    expected_texts: &[&str],
) -> DisplayList {
    assert_eq!(&bytes[..4], b"OMDL");
    assert_eq!(
        u16::from_le_bytes([bytes[4], bytes[5]]),
        3,
        "HMI golden must be DisplayList v3"
    );
    let list = decode(bytes).expect("compiler golden decodes as DisplayList v3");
    assert_eq!(list.width, 375);
    assert_eq!(list.height, 667);

    let mut depth = 0usize;
    let mut ids = Vec::new();
    let mut roles = Vec::new();
    let mut texts = Vec::new();
    for op in &list.ops {
        match op {
            Op::PushNode { id, role } => {
                assert_ne!(*id, 0);
                ids.push(*id);
                roles.push(*role);
                depth += 1;
            }
            Op::PopNode => {
                assert!(depth > 0, "golden pop node at depth zero");
                depth -= 1;
            }
            Op::DrawTextV3 { text, .. } => texts.push(text.as_str()),
            _ => {}
        }
    }
    assert_eq!(depth, 0, "golden node scopes must be balanced");
    assert_eq!(ids.len(), expected_roles.len());
    let expected_ids: Vec<u32> = (1..=ids.len() as u32).collect();
    assert_eq!(ids, expected_ids, "pre-order node ids must be 1..=n");
    assert_eq!(roles, expected_roles);
    assert_eq!(texts, expected_texts);
    list
}

#[test]
fn compiler_hmi_static_card_golden_decodes_cross_language() {
    let list = assert_golden(
        CARD_GOLDEN,
        &[
            NodeRole::Box,
            NodeRole::Box,
            NodeRole::Text,
            NodeRole::Text,
            NodeRole::Box,
            NodeRole::Box,
            NodeRole::Box,
            NodeRole::Button,
            NodeRole::Text,
        ],
        &["Static Card", "+1"],
    );
    assert_eq!(list.ops.iter().filter(|op| matches!(op, Op::DrawTextV3 { .. })).count(), 2);
}

#[test]
fn compiler_hmi_nested_golden_decodes_cross_language() {
    let list = assert_golden(
        NESTED_GOLDEN,
        &[
            NodeRole::Box,
            NodeRole::Box,
            NodeRole::Box,
            NodeRole::Box,
            NodeRole::Text,
            NodeRole::Text,
            NodeRole::Box,
            NodeRole::Text,
            NodeRole::Text,
            NodeRole::Button,
            NodeRole::Text,
            NodeRole::Box,
            NodeRole::Text,
            NodeRole::Text,
        ],
        &["L", "R", "OK", "F"],
    );
    assert_eq!(list.ops.iter().filter(|op| matches!(op, Op::PushNode { .. })).count(), 14);
}
