//! Interactive-state scenarios used by the gallery parity regression gate.

use crate::native_view::NativeView;
use crate::GalleryError;
use omnilet_hmi_host::editor::EditKey;
use omnilet_hmi_host::host_input::HostInputEvent;
use omnilet_hmi_render::dynamic::DynamicNode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateAction {
    Tap(&'static str),
    FocusInput(usize),
    Type(&'static str),
    KeyEnter,
    Blur,
}

pub struct StateScenario {
    pub name: &'static str,
    pub actions: &'static [StateAction],
    pub markers: &'static [&'static str],
    pub absent: &'static [&'static str],
}

pub const STATE_SCENARIOS: &[StateScenario] = &[
    StateScenario {
        name: "buttons-increment",
        actions: &[
            StateAction::Tap("selectButtons"),
            StateAction::Tap("incButton"),
        ],
        markers: &["Count: 1", "Echo: increment"],
        absent: &[],
    },
    StateScenario {
        name: "buttons-echo",
        actions: &[
            StateAction::Tap("selectButtons"),
            StateAction::Tap("echoButton"),
        ],
        markers: &["Echo: tapped"],
        absent: &[],
    },
    StateScenario {
        name: "buttons-reset",
        actions: &[
            StateAction::Tap("selectButtons"),
            StateAction::Tap("incButton"),
            StateAction::Tap("resetButton"),
        ],
        markers: &["Count: 0", "Echo: reset"],
        absent: &[],
    },
    StateScenario {
        name: "lists-add-toggle",
        actions: &[
            StateAction::Tap("selectLists"),
            StateAction::Tap("addItem"),
            StateAction::Tap("togglePanel"),
        ],
        markers: &["Item 3", "Items: 3"],
        absent: &["Conditional panel visible"],
    },
    StateScenario {
        name: "state-reactive-ref",
        actions: &[
            StateAction::Tap("selectState"),
            StateAction::Tap("incState"),
            StateAction::Tap("bumpRef"),
        ],
        markers: &[
            "Reactive count: 1",
            "Ref counter: 8",
            "Computed doubled: 2",
            "Watch log: 0 -> 1",
        ],
        absent: &[],
    },
    StateScenario {
        name: "state-reset",
        actions: &[
            StateAction::Tap("selectState"),
            StateAction::Tap("incState"),
            StateAction::Tap("bumpRef"),
            StateAction::Tap("resetState"),
        ],
        markers: &[
            "Reactive count: 0",
            "Ref counter: 0",
            "Computed doubled: 0",
            "Watch log: 1 -> 0",
        ],
        absent: &[],
    },
    StateScenario {
        name: "input-focused",
        actions: &[StateAction::Tap("selectInput"), StateAction::FocusInput(0)],
        markers: &["Counts: 0/0/1/0"],
        absent: &[],
    },
    StateScenario {
        name: "input-edited",
        actions: &[
            StateAction::Tap("selectInput"),
            StateAction::FocusInput(0),
            StateAction::Type("Hi"),
            StateAction::KeyEnter,
            StateAction::Blur,
        ],
        markers: &["Echo: blur=Hi", "Counts: 1/1/1/1"],
        absent: &[],
    },
    StateScenario {
        name: "updates-tick",
        actions: &[
            StateAction::Tap("selectUpdates"),
            StateAction::Tap("tickUpdate"),
        ],
        markers: &["Updates: 1", "Partial update note: tick 1"],
        absent: &[],
    },
    StateScenario {
        name: "updates-reset",
        actions: &[
            StateAction::Tap("selectUpdates"),
            StateAction::Tap("tickUpdate"),
            StateAction::Tap("resetUpdates"),
        ],
        markers: &["Updates: 0", "Partial update note: reset"],
        absent: &[],
    },
];

pub fn apply_native(view: &mut NativeView, scenario: &StateScenario) -> Result<(), GalleryError> {
    for action in scenario.actions {
        match action {
            StateAction::Tap(method) => view.tap_method(method)?,
            StateAction::FocusInput(index) => focus_input(view, *index)?,
            StateAction::Type(text) => {
                view.handle(HostInputEvent::Key {
                    key: None,
                    text: Some((*text).to_string()),
                    repeat: false,
                })?;
            }
            StateAction::KeyEnter => {
                view.handle(HostInputEvent::Key {
                    key: Some(EditKey::Enter),
                    text: None,
                    repeat: false,
                })?;
            }
            StateAction::Blur => {
                view.handle(HostInputEvent::Focused(false))?;
            }
        }
    }
    Ok(())
}

pub fn check_markers(tree: &DynamicNode, scenario: &StateScenario) -> Result<(), GalleryError> {
    let mut leaves = Vec::new();
    collect_leaf_text(tree, &mut leaves);
    for marker in scenario.markers {
        if !leaves.iter().any(|text| text == marker) {
            return Err(GalleryError::NativeInput(format!(
                "state {} missing marker {marker:?}",
                scenario.name
            )));
        }
    }
    for absent in scenario.absent {
        if leaves.iter().any(|text| text == absent) {
            return Err(GalleryError::NativeInput(format!(
                "state {} has absent leaf {absent:?}",
                scenario.name
            )));
        }
    }
    Ok(())
}

fn collect_leaf_text<'a>(node: &'a DynamicNode, out: &mut Vec<&'a str>) {
    if node.children.is_empty()
        && let Some(text) = node.text.as_deref()
    {
        out.push(text);
    }
    for child in &node.children {
        collect_leaf_text(child, out);
    }
}

fn focus_input(view: &mut NativeView, index: usize) -> Result<(), GalleryError> {
    let uid = input_uid(view.session().tree(), index).ok_or_else(|| {
        GalleryError::NativeInput(format!("input index {index} not found"))
    })?;
    let rect = view
        .session()
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .map(|node| node.rect)
        .ok_or_else(|| GalleryError::NativeInput(format!("input {uid} not in frame")))?;
    let x = rect.x as f32 + rect.width as f32 / 2.0;
    let y = rect.y as f32 + rect.height as f32 / 2.0;
    view.handle(HostInputEvent::PointerTap { x, y })?;
    Ok(())
}

fn input_uid(node: &DynamicNode, index: usize) -> Option<String> {
    fn walk(node: &DynamicNode, seen: &mut usize, target: usize) -> Option<String> {
        if node.input.is_some() {
            if *seen == target {
                return Some(node.uid.clone());
            }
            *seen += 1;
        }
        node.children
            .iter()
            .find_map(|child| walk(child, seen, target))
    }
    let mut seen = 0;
    walk(node, &mut seen, index)
}
