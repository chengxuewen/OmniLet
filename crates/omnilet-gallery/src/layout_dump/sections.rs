//! Gallery section/state scenario catalogs and group selection for parity dumps.

use super::scripts::HELPERS_JS;

pub(super) const FUNCTIONAL_SECTIONS: &[(&str, &str)] = &[
    ("layout", "Layout"),
    ("text", "Text"),
    ("buttons", "Buttons"),
    ("lists", "Lists"),
    ("state", "State"),
    ("input", "Input"),
    ("updates", "Updates"),
];

pub(super) const CANVAS_SECTIONS: &[(&str, &str)] = &[
    ("hello", "Hello"),
    ("colors", "Colors"),
    ("paths", "Paths"),
    ("transform", "Transform"),
    ("font", "Font"),
    ("align", "Align"),
    ("stress", "Stress"),
    ("pointer", "Pointer"),
];

/// Native section methods in parity catalog order: (group switch, section switch, name).
pub(super) const NATIVE_SECTIONS: &[(&str, &str, &str)] = &[
    ("selectGroupFunctional", "selectLayout", "layout"),
    ("selectGroupFunctional", "selectText", "text"),
    ("selectGroupFunctional", "selectButtons", "buttons"),
    ("selectGroupFunctional", "selectLists", "lists"),
    ("selectGroupFunctional", "selectState", "state"),
    ("selectGroupFunctional", "selectInput", "input"),
    ("selectGroupFunctional", "selectUpdates", "updates"),
    ("selectGroupCanvas", "selectHello", "hello"),
    ("selectGroupCanvas", "selectColors", "colors"),
    ("selectGroupCanvas", "selectPaths", "paths"),
    ("selectGroupCanvas", "selectTransform", "transform"),
    ("selectGroupCanvas", "selectFont", "font"),
    ("selectGroupCanvas", "selectAlign", "align"),
    ("selectGroupCanvas", "selectStress", "stress"),
    ("selectGroupCanvas", "selectPointer", "pointer"),
];

pub(super) struct Scenario {
    pub(super) kind: &'static str,
    pub(super) name: &'static str,
    pub(super) reload: bool,
    pub(super) setup_js: Option<String>,
    pub(super) setup_wait_js: Option<String>,
    pub(super) action_js: String,
    pub(super) wait_js: String,
}

fn json_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

fn button_wait_js(label: &str) -> String {
    let label = json_string(label);
    format!(
        "(function(){{var ok=Array.from(document.querySelectorAll('button')).some(function(e){{return (e.textContent||'').trim()==={label};}});return {{tag:'wait',ok:ok}};}})()"
    )
}

pub(super) fn section_scenarios() -> Vec<Scenario> {
    let mut out = Vec::new();
    for (group_label, catalog) in [("Func", FUNCTIONAL_SECTIONS), ("Canvas", CANVAS_SECTIONS)] {
        for (name, label) in catalog {
            let group_json = json_string(group_label);
            let label_json = json_string(label);
            let heading = json_string(&format!("Gallery section: {name}"));
            out.push(Scenario {
                kind: "section",
                name,
                reload: false,
                setup_js: Some(format!(
                    "(function(){{{HELPERS_JS} click({group_json}); return {{tag:'action',ok:true}};}})()"
                )),
                setup_wait_js: Some(button_wait_js(label)),
                action_js: format!(
                    "(function(){{{HELPERS_JS} click({label_json}); return {{tag:'action',ok:true}};}})()"
                ),
                wait_js: format!(
                    "(function(){{var h=document.querySelector('.omnilet-heading'); return {{tag:'wait',ok:!!(h&&(h.textContent||'').trim()==={heading})}};}})()"
                ),
            });
        }
    }
    out
}

fn state_scenarios() -> Vec<Scenario> {
    let actions: [(&str, &'static str, &str, &[&str], &[&str]); 10] = [
        (
            "buttons-increment",
            "Buttons",
            "click('Increment');",
            &["Count: 1", "Echo: increment"],
            &[],
        ),
        (
            "buttons-echo",
            "Buttons",
            "click('Echo tap');",
            &["Echo: tapped"],
            &[],
        ),
        (
            "buttons-reset",
            "Buttons",
            "click('Increment'); click('Reset');",
            &["Count: 0", "Echo: reset"],
            &[],
        ),
        (
            "lists-add-toggle",
            "Lists",
            "click('Add item'); click('Toggle panel');",
            &["Item 3", "Items: 3"],
            &["Conditional panel visible"],
        ),
        (
            "state-reactive-ref",
            "State",
            "click('Reactive +1'); click('Ref +1');",
            &[
                "Reactive count: 1",
                "Ref counter: 8",
                "Computed doubled: 2",
                "Watch log: 0 -> 1",
            ],
            &[],
        ),
        (
            "state-reset",
            "State",
            "click('Reactive +1'); click('Ref +1'); click('Reset');",
            &[
                "Reactive count: 0",
                "Ref counter: 0",
                "Computed doubled: 0",
                "Watch log: 1 -> 0",
            ],
            &[],
        ),
        (
            "input-focused",
            "Input",
            "var el=field(); el.dispatchEvent(new FocusEvent('focusin',{bubbles:true}));",
            &["Counts: 0/0/1/0"],
            &[],
        ),
        (
            "input-edited",
            "Input",
            "var el=field(); el.dispatchEvent(new FocusEvent('focusin',{bubbles:true})); el.value='Hi'; el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',code:'Enter',keyCode:13,which:13,bubbles:true})); el.dispatchEvent(new FocusEvent('focusout',{bubbles:true}));",
            &["Echo: blur=Hi", "Counts: 1/1/1/1"],
            &[],
        ),
        (
            "updates-tick",
            "Updates",
            "click('Tick update');",
            &["Updates: 1", "Partial update note: tick 1"],
            &[],
        ),
        (
            "updates-reset",
            "Updates",
            "click('Tick update'); click('Reset updates');",
            &["Updates: 0", "Partial update note: reset"],
            &[],
        ),
    ];
    actions
        .into_iter()
        .map(|(name, section, action, markers, absent)| {
            let markers = serde_json::to_string(markers).unwrap_or_else(|_| "[]".into());
            let absent = serde_json::to_string(absent).unwrap_or_else(|_| "[]".into());
            let label = json_string(section);
            let heading = json_string(&format!("Gallery section: {}", section.to_lowercase()));
            Scenario {
                kind: "state",
                name,
                reload: true,
                setup_js: Some(format!(
                    "(function(){{{HELPERS_JS} click({label}); return {{tag:'action',ok:true}};}})()"
                )),
                setup_wait_js: Some(format!(
                    "(function(){{var h=document.querySelector('.omnilet-heading'); return {{tag:'wait',ok:!!(h&&(h.textContent||'').trim()==={heading})}};}})()"
                )),
                action_js: format!(
                    "(function(){{{HELPERS_JS} {action} return {{tag:'action',ok:true}};}})()"
                ),
                wait_js: format!(
                    "(function(){{var markers={markers},absent={absent};var leaves=Array.from(document.querySelectorAll('.omnilet-root *')).filter(function(e){{return e.children.length===0;}}).map(function(e){{return (e.textContent||'').trim();}});var ok=markers.every(function(m){{return leaves.indexOf(m)>=0;}})&&absent.every(function(t){{return leaves.indexOf(t)<0;}});return {{tag:'wait',ok:ok}};}})()"
                ),
            }
        })
        .collect()
}

pub(super) fn all_scenarios() -> Vec<Scenario> {
    let mut out = section_scenarios();
    out.extend(state_scenarios());
    out
}
