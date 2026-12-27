use omnilet_hmi_host::clipboard::{ClipboardBackend, ClipboardError, HostClipboard};
use omnilet_hmi_host::editor::{EditKey, InputEditor};
use omnilet_hmi_host::runtime::DynamicError;
use omnilet_hmi_host::session::DynamicSession;
use omnilet_hmi_render::dynamic::{DynamicNode, ViewportSize, parse_dynamic_tree};
use omnilet_hmi_render::font::FontRegistry;
use omnilet_hmi_render::renderer::rasterize_pixels_with_fonts;
use omnilet_render::DamageRect;
use serde_json::{Value, json};

const SCRIPT: &str = r#"
const { reactive, createPage } = require('omnilet-hmi-runtime.js')
const state = reactive({
  first: 'INITIAL',
  inputCount: 0,
  focusCount: 0,
  lastValue: '',
})
createPage({
  state,
  methods: {
    onFirstInput(ev) {
      state.inputCount++
      state.lastValue = ev.value
      if (ev.value === 'boom') throw new Error('input boom')
      state.first = ev.value
    },
    onFirstFocus(ev) { state.focusCount++; state.lastValue = ev.value },
    onFirstBlur(ev) { state.lastValue = ev.value },
  },
  onLoad() {},
})
globalThis.__omniletRender = function (stateJson) {
  var s = JSON.parse(stateJson)
  return JSON.stringify({
    uid: '1',
    role: 'box',
    style: {
      width: 300,
      height: 200,
      flexDirection: 'column',
      padding: 8,
      gap: 4,
      fill: '#f0f0f0',
    },
    children: [
      {
        uid: '2',
        role: 'input',
        style: {
          width: 284,
          height: 40,
          flexDirection: 'row',
          padding: 8,
          gap: 0,
          fill: '#ffffff',
          stroke: '#cccccc',
          strokeWidth: 1,
          textColor: '#112233',
          fontSize: 16,
        },
        input: {
          value: s.first,
          placeholder: 'First',
          input: 'onFirstInput',
          focus: 'onFirstFocus',
          blur: 'onFirstBlur',
        },
        children: [],
      },
    ],
  })
}
"#;

struct FakeBackend {
    text: Option<String>,
    writes: Vec<String>,
    read_error: bool,
    write_error: bool,
    ignore_write: bool,
}

impl FakeBackend {
    fn new(text: Option<&str>) -> Self {
        Self {
            text: text.map(str::to_string),
            writes: Vec::new(),
            read_error: false,
            write_error: false,
            ignore_write: false,
        }
    }
}

impl ClipboardBackend for FakeBackend {
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError> {
        if self.read_error {
            Err(ClipboardError::Io("read boom".into()))
        } else {
            Ok(self.text.clone())
        }
    }
    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        self.writes.push(text.to_string());
        if self.write_error {
            return Err(ClipboardError::Unavailable("write boom".into()));
        }
        if !self.ignore_write {
            self.text = Some(text.to_string());
        }
        Ok(())
    }
}

fn viewport() -> ViewportSize {
    ViewportSize {
        width: 300,
        height: 200,
    }
}

fn new_session(initial: &str) -> DynamicSession {
    let script = SCRIPT.replace("'INITIAL'", &format!("'{initial}'"));
    DynamicSession::load(&script, viewport()).expect("session load")
}

fn state(session: &DynamicSession) -> Value {
    serde_json::from_str(session.state_json()).expect("state json")
}

fn rect_of(session: &DynamicSession, uid: &str) -> DamageRect {
    session
        .frame()
        .nodes
        .iter()
        .find(|node| node.uid == uid)
        .unwrap_or_else(|| panic!("missing node {uid}"))
        .rect
}

fn center(session: &DynamicSession, uid: &str) -> (f32, f32) {
    let rect = rect_of(session, uid);
    (
        rect.x as f32 + rect.width as f32 / 2.0,
        rect.y as f32 + rect.height as f32 / 2.0,
    )
}

fn focus(session: &mut DynamicSession) -> Vec<u8> {
    let (x, y) = center(session, "2");
    session.pointer_tap(x, y).expect("focus tap");
    assert_eq!(session.editor().focused_uid(), Some("2"));
    session.frame_rgba().to_vec()
}

fn assert_pixels_match_full(session: &DynamicSession) {
    let full = rasterize_pixels_with_fonts(session.display_list(), &FontRegistry::new())
        .expect("full raster");
    assert_eq!(session.frame_rgba(), full.rgba.as_slice());
}

#[test]
fn clipboard_internal_system_precedence_and_fallback() {
    let mut clipboard = HostClipboard::new();
    assert_eq!(clipboard.read(), None);
    clipboard.write("internal");
    assert_eq!(clipboard.read().as_deref(), Some("internal"));
    assert_eq!(clipboard.internal(), Some("internal"));

    let mut clipboard = HostClipboard::with_backend(Box::new(FakeBackend::new(Some("sys"))));
    assert_eq!(clipboard.read().as_deref(), Some("sys"));

    let mut empty_system = FakeBackend::new(Some(""));
    empty_system.ignore_write = true;
    let mut clipboard = HostClipboard::with_backend(Box::new(empty_system));
    clipboard.write("internal");
    assert_eq!(clipboard.read().as_deref(), Some("internal"));

    let mut failing_read = FakeBackend::new(Some("sys"));
    failing_read.read_error = true;
    failing_read.ignore_write = true;
    let mut clipboard = HostClipboard::with_backend(Box::new(failing_read));
    clipboard.write("internal");
    assert_eq!(clipboard.read().as_deref(), Some("internal"));

    let mut failing_write = FakeBackend::new(None);
    failing_write.write_error = true;
    let mut clipboard = HostClipboard::with_backend(Box::new(failing_write));
    clipboard.write("mirrored");
    assert_eq!(clipboard.internal(), Some("mirrored"));
    assert_eq!(clipboard.read().as_deref(), Some("mirrored"));

    let mut mirrored = HostClipboard::with_backend(Box::new(FakeBackend::new(None)));
    mirrored.write("value");
    assert_eq!(mirrored.read().as_deref(), Some("value"));
}

#[test]
fn paste_replaces_selection_and_breaks_coalescing() {
    let mut session = new_session("");
    focus(&mut session);
    session.insert_text("ab").expect("type ab");
    assert_eq!(session.editor().value(), "ab");
    assert_eq!(state(&session)["inputCount"], json!(1));

    let pasted = session.paste_text("X").expect("paste");
    assert_eq!(pasted.value.as_deref(), Some("abX"));
    assert_eq!(session.editor().value(), "abX");
    assert_eq!(session.editor().cursor(), 3);
    assert_eq!(session.editor().selection(), None);
    assert_eq!(state(&session)["inputCount"], json!(2));
    assert_pixels_match_full(&session);

    session.insert_text("c").expect("type c");
    assert_eq!(session.editor().value(), "abXc");
    let undo = session.undo().expect("undo c");
    assert_eq!(undo.value.as_deref(), Some("abX"));
    let undo = session.undo().expect("undo paste");
    assert_eq!(undo.value.as_deref(), Some("ab"));
    let undo = session.undo().expect("undo typing");
    assert_eq!(undo.value.as_deref(), Some(""));
    let noop = session.undo().expect("undo exhausted");
    assert!(noop.outcome.is_none());
    assert_eq!(session.editor().value(), "");

    let mut session = new_session("");
    focus(&mut session);
    session.insert_text("ab cd").expect("type");
    let before_paste = state(&session)["inputCount"].as_u64().expect("count");
    session.select_all().expect("select all");
    assert_eq!(session.editor().selection(), Some((0, 5)));
    session.ime_preedit("ni", None).expect("preedit");
    assert!(session.editor().preedit().is_some());
    let replaced = session.paste_text("new").expect("paste replaces");
    assert_eq!(replaced.value.as_deref(), Some("new"));
    assert_eq!(session.editor().value(), "new");
    assert_eq!(session.editor().cursor(), 3);
    assert_eq!(session.editor().selection(), None);
    assert_eq!(session.editor().preedit(), None);
    assert_eq!(state(&session)["inputCount"], json!(before_paste + 1));
    let undo = session.undo().expect("undo replace");
    assert_eq!(undo.value.as_deref(), Some("ab cd"));
    assert_eq!(session.editor().selection(), Some((0, 5)));
    let undo = session.undo().expect("undo typing after replace");
    assert_eq!(undo.value.as_deref(), Some(""));
}

#[test]
fn paste_rejects_nul_and_1025_bytes_atomically() {
    let mut session = new_session("");
    focus(&mut session);
    session.insert_text("ab").expect("type");
    assert_eq!(state(&session)["inputCount"], json!(1));
    session.select_all().expect("select all");
    assert_eq!(session.editor().selection(), Some((0, 2)));
    let before_pixels = session.frame_rgba().to_vec();
    let before_state = session.state_json().to_string();

    let nul = session.paste_text("a\0b");
    assert!(matches!(nul, Err(DynamicError::Input(_))));
    assert_eq!(session.editor().value(), "ab");
    assert_eq!(session.editor().cursor(), 2);
    assert_eq!(session.editor().selection(), Some((0, 2)));
    assert_eq!(session.frame_rgba(), before_pixels.as_slice());
    assert_eq!(session.state_json(), before_state);
    assert_eq!(state(&session)["inputCount"], json!(1));

    let too_long = "a".repeat(1025);
    let rejected = session.paste_text(&too_long);
    assert!(matches!(rejected, Err(DynamicError::Input(_))));
    assert_eq!(session.editor().value(), "ab");
    assert_eq!(session.editor().selection(), Some((0, 2)));
    assert_eq!(session.frame_rgba(), before_pixels.as_slice());
    assert_eq!(session.state_json(), before_state);

    let max = "a".repeat(1024);
    let accepted = session.paste_text(&max).expect("exact 1024 bytes allowed");
    assert_eq!(accepted.value.as_deref(), Some(max.as_str()));
    let undo = session.undo().expect("undo max paste");
    assert_eq!(undo.value.as_deref(), Some("ab"));
    let undo = session.undo().expect("undo typing");
    assert_eq!(undo.value.as_deref(), Some(""));
}

#[test]
fn cut_delete_error_atomicity() {
    let mut session = new_session("boomX");
    focus(&mut session);
    session
        .handle_key_extend(EditKey::Left)
        .expect("select last char");
    assert_eq!(session.editor().selection(), Some((4, 5)));
    let before_pixels = session.frame_rgba().to_vec();
    let before_state = session.state_json().to_string();
    let before_caret = session
        .input_caret()
        .expect("caret lookup")
        .expect("focused caret");
    let failed = session.handle_key(EditKey::Backspace);
    assert!(matches!(failed, Err(DynamicError::Handler(_))));
    assert_eq!(session.editor().value(), "boomX");
    assert_eq!(session.editor().cursor(), 4);
    assert_eq!(session.editor().selection(), Some((4, 5)));
    assert_eq!(session.frame_rgba(), before_pixels.as_slice());
    assert_eq!(session.state_json(), before_state);
    assert_eq!(
        session.input_caret().expect("caret after failure"),
        Some(before_caret)
    );
    let undo = session.undo().expect("no history from failed cut");
    assert!(undo.outcome.is_none());
    assert_eq!(session.editor().value(), "boomX");

    let mut session = new_session("boomX");
    focus(&mut session);
    session.select_all().expect("select all");
    let before_pixels = session.frame_rgba().to_vec();
    let before_state = session.state_json().to_string();
    let failed = session.paste_text("boom");
    assert!(matches!(failed, Err(DynamicError::Handler(_))));
    assert_eq!(session.editor().value(), "boomX");
    assert_eq!(session.editor().selection(), Some((0, 5)));
    assert_eq!(session.frame_rgba(), before_pixels.as_slice());
    assert_eq!(session.state_json(), before_state);
    let undo = session.undo().expect("no history from failed paste");
    assert!(undo.outcome.is_none());
    assert_eq!(session.editor().value(), "boomX");
}

fn input_tree(value: &str) -> DynamicNode {
    let raw = json!({
        "uid": "1",
        "role": "box",
        "style": { "width": 300, "height": 200, "flexDirection": "column", "padding": 8, "gap": 4 },
        "children": [{
            "uid": "2",
            "role": "input",
            "style": { "width": 284, "height": 40, "flexDirection": "row", "padding": 8, "gap": 0, "fill": "#ffffff" },
            "input": {
                "value": value,
                "placeholder": "Type",
                "input": "onInput",
                "focus": "onFocus",
                "blur": "onBlur"
            },
            "children": []
        }]
    });
    parse_dynamic_tree(&raw.to_string()).expect("valid tree")
}

#[test]
fn selected_text_utf8_exact() {
    let value = "a\u{4f60}b";
    let tree = input_tree(value);
    let mut editor = InputEditor::new();
    editor.focus_uid(&tree, "2").expect("focus");
    assert_eq!(editor.selected_text(), None);
    editor.set_selection(&tree, 1, 4).expect("select cjk");
    assert_eq!(editor.selected_text(), Some("\u{4f60}"));
    editor.set_selection(&tree, 0, 5).expect("select all");
    assert_eq!(editor.selected_text(), Some(value));
    editor.set_caret(&tree, 0).expect("clear selection");
    assert_eq!(editor.selected_text(), None);
    let empty = input_tree("");
    let mut editor = InputEditor::new();
    editor.focus_uid(&empty, "2").expect("focus empty");
    assert_eq!(editor.selected_text(), None);
}
