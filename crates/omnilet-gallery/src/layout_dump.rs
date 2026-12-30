//! Headless layout/frame dump for the macOS parity gate (`--dump-layout`).
//! Runs native, WKWebView, or CEF over all 7 sections and 10 interactive states.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use omnilet_displaylist::{NodeRole, Op};
use omnilet_gallery::interactive_states::{STATE_SCENARIOS, apply_native, check_markers};
use omnilet_gallery::mode_router::{CapturedFrame, WebBackendPort};
use omnilet_gallery::native_view::NativeView;
use omnilet_gallery::shell::{BODY_HEIGHT, BODY_WIDTH, UiRect, WINDOW_HEIGHT, WINDOW_WIDTH};
use omnilet_gallery::web_view::WebView;
use omnilet_gallery::web_wkwebview::WkWebViewBackend;
use omnilet_hmi_render::dynamic::DynamicNode;
use serde_json::{Value, json};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

const RELOAD_JS: &str = "(function(){window.__omniletDumpRun=1;location.reload();return true;})()";
const READY_JS: &str = "(function(){return {tag:'ready',run:!!window.__omniletDumpRun,ok:document.readyState==='complete'&&!!document.querySelector('.omnilet-root')};})()";
const DUMP_TREE_JS: &str = r#"(function(){
  var root=document.querySelector('.omnilet-root');
  if(!root) throw new Error('missing omnilet-root');
  function hexColor(value){
    var m=/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([0-9.]+))?\)/.exec(value);
    if(!m) return null;
    if(m[4]!==undefined && Number(m[4])===0) return null;
    function hex(n){ return Number(n).toString(16).padStart(2,'0'); }
    return '#'+hex(m[1])+hex(m[2])+hex(m[3]);
  }
  function dump(el){
    var rect=el.getBoundingClientRect();
    var style=getComputedStyle(el);
    var children=Array.from(el.children);
    var tag=el.tagName.toLowerCase();
    var role=tag==='button'?'button':tag==='input'?'input':tag==='span'?'text':'box';
    var leafText=children.length===0&&role!=='input'?(el.textContent||'').trim():null;
    var hasText=leafText!==null||role==='input';
    var textRect=leafText!==null&&leafText!==''?(function(){
      var pl=parseFloat(style.paddingLeft),pr=parseFloat(style.paddingRight),pt=parseFloat(style.paddingTop),pb=parseFloat(style.paddingBottom);
      return [Math.round(rect.x+pl),Math.round(rect.y+pt),Math.round(rect.width-pl-pr),Math.round(rect.height-pt-pb)];
    })():null;
    var border=(function(){
      var shadow=style.boxShadow;
      if(!shadow||shadow==='none') return {color:null,width:null};
      var cm=/rgba?\([^)]*\)/.exec(shadow);
      var wm=/0px 0px 0px (\d+)px/.exec(shadow);
      if(!cm||!wm) return {color:null,width:null};
      var color=hexColor(cm[0]);
      var width=Number(wm[1]);
      if(!color||width<=0) return {color:null,width:null};
      return {color:color,width:width};
    })();
    var outline=(function(){
      if(style.outlineStyle==='none') return {width:0,color:null};
      var width=Math.round(parseFloat(style.outlineWidth));
      if(!isFinite(width)||width<=0) return {width:0,color:null};
      return {width:width,color:hexColor(style.outlineColor)};
    })();
    return {
      role:role,
      text:leafText===''?null:leafText,
      rect:[Math.round(rect.x),Math.round(rect.y),Math.round(rect.width),Math.round(rect.height)],
      text_rect:textRect,
      background:hexColor(style.backgroundColor),
      border_color:border.color,
      border_width:border.width,
      outline_width:outline.width,
      outline_color:outline.color,
      text_color:hasText?hexColor(style.color):null,
      font_size:hasText?Math.round(parseFloat(style.fontSize)):null,
      children:children.map(dump)
    };
  }
  return dump(root);
})()"#;

const HELPERS_JS: &str = r#"
  function byText(sel,label){
    var list=Array.from(document.querySelectorAll(sel));
    return list.find(function(e){return (e.textContent||'').trim()===label;});
  }
  function click(label){
    var b=byText('button',label);
    if(!b) throw new Error('missing button '+label);
    b.click();
  }
  function field(){
    var el=document.querySelector('input[placeholder="First field"]');
    if(!el) throw new Error('missing first field');
    return el;
  }
"#;

struct Scenario {
    kind: &'static str,
    name: &'static str,
    reload: bool,
    setup_js: Option<String>,
    setup_wait_js: Option<String>,
    action_js: String,
    wait_js: String,
}

fn json_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

fn section_scenarios() -> Vec<Scenario> {
    [
        ("layout", "Layout"),
        ("text", "Text"),
        ("buttons", "Buttons"),
        ("lists", "Lists"),
        ("state", "State"),
        ("input", "Input"),
        ("updates", "Updates"),
    ]
    .into_iter()
    .map(|(name, label)| {
        let label = json_string(label);
        let heading = json_string(&format!("Gallery section: {name}"));
        Scenario {
            kind: "section",
            name,
            reload: false,
            setup_js: None,
            setup_wait_js: None,
            action_js: format!(
                "(function(){{{HELPERS_JS} click({label}); return {{tag:'action',ok:true}};}})()"
            ),
            wait_js: format!(
                "(function(){{var h=document.querySelector('.omnilet-heading'); return {{tag:'wait',ok:!!(h&&(h.textContent||'').trim()==={heading})}};}})()"
            ),
        }
    })
    .collect()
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

fn all_scenarios() -> Vec<Scenario> {
    let mut out = section_scenarios();
    out.extend(state_scenarios());
    out
}

fn expected_frame_size(scale: f32) -> (u32, u32) {
    (
        (f64::from(BODY_WIDTH) * f64::from(scale)).round() as u32,
        (f64::from(BODY_HEIGHT) * f64::from(scale)).round() as u32,
    )
}

fn write_ppm(frame: &CapturedFrame, path: &Path) -> Result<(), String> {
    let header = format!("P6\n{} {}\n255\n", frame.width, frame.height);
    let mut out = Vec::with_capacity(header.len() + frame.width as usize * frame.height as usize * 3);
    out.extend_from_slice(header.as_bytes());
    for px in frame.rgba.chunks_exact(4) {
        out.extend_from_slice(&px[..3]);
    }
    fs::write(path, out).map_err(|error| format!("write frame {}: {error}", path.display()))
}

fn rgba_frame(width: u32, height: u32, rgba: Vec<u8>) -> CapturedFrame {
    CapturedFrame {
        width,
        height,
        rgba,
    }
}

struct DumpWriter {
    engine: &'static str,
    scale: f32,
    frames_dir: PathBuf,
    frames_dir_rel: String,
    sections: Vec<Value>,
    states: Vec<Value>,
    expected: (u32, u32),
}

impl DumpWriter {
    fn new(engine: &'static str, scale: f32, out_path: &Path) -> Result<Self, String> {
        let stem = out_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("dump");
        let parent = out_path.parent().unwrap_or_else(|| Path::new("."));
        let frames_dir_rel = format!("{stem}-frames");
        let frames_dir = parent.join(&frames_dir_rel);
        fs::create_dir_all(&frames_dir)
            .map_err(|error| format!("create frames dir {}: {error}", frames_dir.display()))?;
        Ok(Self {
            engine,
            scale,
            frames_dir,
            frames_dir_rel,
            sections: Vec::new(),
            states: Vec::new(),
            expected: expected_frame_size(scale),
        })
    }

    fn push(
        &mut self,
        scenario: &Scenario,
        tree: Value,
        frame: CapturedFrame,
        mask_rects: Vec<[u32; 4]>,
    ) -> Result<(), String> {
        if (frame.width, frame.height) != self.expected {
            return Err(format!(
                "frame size {}x{} != expected {}x{} for {} {}",
                frame.width,
                frame.height,
                self.expected.0,
                self.expected.1,
                scenario.kind,
                scenario.name
            ));
        }
        let file = format!("{}.ppm", scenario.name);
        write_ppm(&frame, &self.frames_dir.join(&file))?;
        if scenario.kind == "section" {
            self.sections.push(json!({
                "section": scenario.name,
                "tree": tree,
                "frame": file,
            }));
        } else {
            self.states.push(json!({
                "state": scenario.name,
                "tree": tree,
                "mask_rects": mask_rects,
                "frame": file,
            }));
        }
        Ok(())
    }

    fn write(self, out_path: &Path) -> Result<(), String> {
        let value = json!({
            "engine": self.engine,
            "scale_measured": self.scale,
            "frames_dir": self.frames_dir_rel,
            "sections": self.sections,
            "states": self.states,
        });
        if let Some(parent) = out_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|error| format!("create output dir: {error}"))?;
        }
        let text = serde_json::to_string_pretty(&value)
            .map_err(|error| format!("serialize dump: {error}"))?;
        fs::write(out_path, text)
            .map_err(|error| format!("write {}: {error}", out_path.display()))
    }
}

// ---------- native dump ----------

fn native_role(node: &DynamicNode) -> &'static str {
    if node.input.is_some() {
        return "input";
    }
    match node.role {
        NodeRole::Box => "box",
        NodeRole::Text => "text",
        NodeRole::Button => "button",
            NodeRole::Canvas => "canvas",
    }
}

fn native_node(
    node: &DynamicNode,
    rects: &HashMap<&str, (i32, i32, u32, u32)>,
    text_rects: &HashMap<&str, (i32, i32, u32, u32)>,
) -> Value {
    let rect = rects
        .get(node.uid.as_str())
        .copied()
        .unwrap_or((0, 0, 0, 0));
    let has_text = node.text.is_some() || node.input.is_some();
    let text_rect = if node.text.is_some() {
        text_rects
            .get(node.uid.as_str())
            .map(|r| json!([r.0, r.1, r.2, r.3]))
            .unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    json!({
        "role": native_role(node),
        "text": node.text,
        "rect": [rect.0, rect.1, rect.2, rect.3],
        "text_rect": text_rect,
        "background": node.style.fill,
        "border_color": node.style.stroke,
        "border_width": node.style.stroke_width,
        "outline_width": 0,
        "outline_color": null,
        "text_color": if has_text { node.style.text_color.clone() } else { None },
        "font_size": if has_text { node.style.font_size } else { None },
        "children": node.children.iter().map(|c| native_node(c, rects, text_rects)).collect::<Vec<_>>(),
    })
}

fn native_dump_view(view: &NativeView) -> Value {
    let rects: HashMap<&str, (i32, i32, u32, u32)> = view
        .session()
        .frame()
        .nodes
        .iter()
        .map(|n| (n.uid.as_str(), (n.rect.x, n.rect.y, n.rect.width, n.rect.height)))
        .collect();
    let mut text_rect_by_id: HashMap<u32, (i32, i32, u32, u32)> = HashMap::new();
    let mut stack: Vec<u32> = Vec::new();
    for op in &view.session().display_list().ops {
        match op {
            Op::PushNode { id, .. } => stack.push(*id),
            Op::PopNode => {
                stack.pop();
            }
            Op::DrawTextV3 { rect, .. } | Op::DrawTextV4 { rect, .. } => {
                if let Some(id) = stack.last()
                    && !text_rect_by_id.contains_key(id)
                {
                    text_rect_by_id.insert(
                        *id,
                        (
                            rect.x.round() as i32,
                            rect.y.round() as i32,
                            rect.width.round() as u32,
                            rect.height.round() as u32,
                        ),
                    );
                }
            }
            _ => {}
        }
    }
    let text_rects: HashMap<&str, (i32, i32, u32, u32)> = view
        .session()
        .frame()
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(idx, n)| {
            text_rect_by_id
                .get(&(idx as u32 + 1))
                .map(|r| (n.uid.as_str(), *r))
        })
        .collect();
    native_node(view.session().tree(), &rects, &text_rects)
}

fn native_frame(view: &NativeView, scale: f32) -> CapturedFrame {
    let rgba = view.session().frame_rgba().to_vec();
    let (width, height) = expected_frame_size(scale);
    rgba_frame(width, height, rgba)
}

fn run_native_dump(hmi_dir: &Path, out_path: &Path, scale: f32) -> Result<(), String> {
    let mut writer = DumpWriter::new("native", scale, out_path)?;
    let mut view = NativeView::load_with_scale(hmi_dir, scale).map_err(|e| e.to_string())?;
    let sections = [
        ("selectLayout", "layout"),
        ("selectText", "text"),
        ("selectButtons", "buttons"),
        ("selectLists", "lists"),
        ("selectState", "state"),
        ("selectInput", "input"),
        ("selectUpdates", "updates"),
    ];
    for (method, name) in sections {
        view.tap_method(method).map_err(|e| e.to_string())?;
        let tree = native_dump_view(&view);
        let scenario = Scenario {
            kind: "section",
            name,
            reload: false,
            setup_js: None,
            setup_wait_js: None,
            action_js: String::new(),
            wait_js: String::new(),
        };
        writer.push(&scenario, tree, native_frame(&view, scale), Vec::new())?;
    }
    for scenario in STATE_SCENARIOS {
        let mut view = NativeView::load_with_scale(hmi_dir, scale).map_err(|e| e.to_string())?;
        apply_native(&mut view, scenario).map_err(|e| e.to_string())?;
        check_markers(view.session().tree(), scenario).map_err(|e| e.to_string())?;
        let tree = native_dump_view(&view);
        let mask_rects: Vec<[u32; 4]> = view
            .caret()
            .map_err(|e| e.to_string())?
            .map(|caret| [caret.x, caret.y, caret.width, caret.height])
            .into_iter()
            .collect();
        let spec = Scenario {
            kind: "state",
            name: scenario.name,
            reload: true,
            setup_js: None,
            setup_wait_js: None,
            action_js: String::new(),
            wait_js: String::new(),
        };
        writer.push(&spec, tree, native_frame(&view, scale), mask_rects)?;
    }
    writer.write(out_path)
}

// ---------- CEF dump (synchronous headless loop) ----------

fn cef_pump_sleep(web: &mut WebView, duration: Duration) -> Result<(), String> {
    let deadline = Instant::now() + duration;
    while Instant::now() < deadline {
        web.pump().map_err(|e| e.to_string())?;
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

fn cef_eval(
    web: &mut WebView,
    js: &str,
    timeout: Duration,
    resend: bool,
    accept: impl Fn(&Value) -> bool,
) -> Result<Value, String> {
    let deadline = Instant::now() + timeout;
    loop {
        web.eval_script(js).map_err(|e| e.to_string())?;
        let send_deadline = if resend {
            Instant::now() + Duration::from_millis(150)
        } else {
            deadline
        };
        while Instant::now() < send_deadline {
            web.pump().map_err(|e| e.to_string())?;
            if let Some(raw) = web.take_eval_result() {
                if let Ok(value) = serde_json::from_str::<Value>(&raw)
                    && accept(&value)
                {
                    return Ok(value);
                }
                // Stale response from an earlier eval or an error payload: keep waiting instead of resending mid-flight.
                continue;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        if !resend || Instant::now() >= deadline {
            return Err(format!("CEF eval timeout for script: {}", &js[..js.len().min(80)]));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn cef_ready(web: &mut WebView, timeout: Duration) -> Result<(), String> {
    cef_eval(web, READY_JS, timeout, true, |value| {
        value.get("tag").and_then(Value::as_str) == Some("ready")
            && value.get("run").and_then(Value::as_bool) == Some(false)
            && value.get("ok").and_then(Value::as_bool) == Some(true)
    })
    .map(|_| ())
}

fn run_cef_dump(web_dir: &Path, out_path: &Path, scale: f32) -> Result<(), String> {
    WebView::boot_early_with_scale(scale).map_err(|e| e.to_string())?;
    let mut web = WebView::new(None);
    WebBackendPort::load(&mut web, web_dir).map_err(|e| e.to_string())?;
    WebBackendPort::set_active(&mut web, true).map_err(|e| e.to_string())?;
    let ready_deadline = Instant::now() + Duration::from_secs(15);
    loop {
        web.pump().map_err(|e| e.to_string())?;
        if web.probe_state().map(|p| p.loaded).unwrap_or(false) && web.served_hits() >= 4 {
            break;
        }
        if Instant::now() >= ready_deadline {
            return Err("CEF dump initial load timeout".into());
        }
        std::thread::sleep(Duration::from_millis(16));
    }
    cef_ready(&mut web, Duration::from_secs(10))?;
    let mut writer = DumpWriter::new("cef", scale, out_path)?;
    let scenarios = all_scenarios();
    for scenario in &scenarios {
        if scenario.reload {
            let _ = web.eval_script(RELOAD_JS);
            cef_pump_sleep(&mut web, Duration::from_millis(60))?;
            cef_ready(&mut web, Duration::from_secs(10))?;
        }
        if let (Some(setup), Some(setup_wait)) = (&scenario.setup_js, &scenario.setup_wait_js) {
            cef_eval(&mut web, setup, Duration::from_secs(5), false, |value| {
                value.get("tag").and_then(Value::as_str) == Some("action")
            })?;
            cef_eval(&mut web, setup_wait, Duration::from_secs(5), true, |value| {
                value.get("tag").and_then(Value::as_str) == Some("wait")
                    && value.get("ok").and_then(Value::as_bool) == Some(true)
            })?;
        }
        cef_eval(&mut web, &scenario.action_js, Duration::from_secs(5), false, |value| {
            value.get("tag").and_then(Value::as_str) == Some("action")
        })?;
        cef_eval(&mut web, &scenario.wait_js, Duration::from_secs(8), true, |value| {
            value.get("tag").and_then(Value::as_str) == Some("wait")
                && value.get("ok").and_then(Value::as_bool) == Some(true)
        })?;
        cef_pump_sleep(&mut web, Duration::from_millis(120))?;
        let tree = cef_eval(&mut web, DUMP_TREE_JS, Duration::from_secs(5), true, |value| {
            value.get("role").is_some()
        })?;
        let frame = WebBackendPort::snapshot_rgba(&mut web).map_err(|e| e.to_string())?;
        writer.push(scenario, tree, frame, Vec::new())?;
    }
    writer.write(out_path)
}

// ---------- WKWebView dump (winit event loop, async eval/snapshot) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WkPhase {
    WaitInitial,
    Ready,
    SetupAction,
    SetupWait,
    Action,
    WaitMarkers,
    Delay,
    Tree,
    Snapshot,
}

struct WkDumpApp {
    web_dir: PathBuf,
    out_path: PathBuf,
    scale: f32,
    window: Option<Arc<Window>>,
    backend: Option<WkWebViewBackend>,
    writer: Option<DumpWriter>,
    scenarios: Vec<Scenario>,
    index: usize,
    phase: WkPhase,
    deadline: Instant,
    started: Option<Instant>,
    pending_kind: Option<&'static str>,
    next_send: Instant,
    snapshot_started: bool,
    saved_tree: Option<Value>,
    result: Option<Result<(), String>>,
}

impl WkDumpApp {
    fn after_ready_phase(&mut self) {
        if self.scenarios[self.index].setup_js.is_some() {
            self.phase = WkPhase::SetupAction;
        } else {
            self.phase = WkPhase::Action;
        }
        self.deadline = Instant::now() + Duration::from_secs(6);
        self.next_send = Instant::now();
        self.pending_kind = None;
    }

    fn begin_scenario(&mut self, backend: &mut WkWebViewBackend) {
        let reload = self.scenarios[self.index].reload;
        let initial = self.index == 0;
        self.pending_kind = None;
        self.snapshot_started = false;
        if reload {
            let _ = backend.evaluate_script(RELOAD_JS);
            self.phase = WkPhase::Ready;
            self.deadline = Instant::now() + Duration::from_secs(10);
            self.next_send = Instant::now() + Duration::from_millis(120);
        } else if initial {
            self.phase = WkPhase::Ready;
            self.deadline = Instant::now() + Duration::from_secs(10);
            self.next_send = Instant::now();
        } else if self.scenarios[self.index].setup_js.is_some() {
            self.phase = WkPhase::SetupAction;
            self.deadline = Instant::now() + Duration::from_secs(6);
            self.next_send = Instant::now();
        } else {
            self.phase = WkPhase::Action;
            self.deadline = Instant::now() + Duration::from_secs(6);
            self.next_send = Instant::now();
        }
    }

    fn send_eval(&mut self, backend: &mut WkWebViewBackend, kind: &'static str, js: &str) {
        if backend.eval_with_callback(js).is_ok() {
            self.pending_kind = Some(kind);
        }
    }

    fn handle_result(&mut self, backend: &mut WkWebViewBackend, raw: String) {
        let Ok(value) = serde_json::from_str::<Value>(&raw) else {
            return;
        };
        match self.pending_kind {
            Some("ready") => {
                if value.get("tag").and_then(Value::as_str) == Some("ready")
                    && value.get("run").and_then(Value::as_bool) == Some(false)
                    && value.get("ok").and_then(Value::as_bool) == Some(true)
                {
                    self.after_ready_phase();
                } else if Instant::now() >= self.next_send {
                    self.pending_kind = None;
                }
            }
            Some("action") => {
                if value.get("tag").and_then(Value::as_str) == Some("action") {
                    self.pending_kind = None;
                    if self.phase == WkPhase::SetupAction {
                        self.phase = WkPhase::SetupWait;
                        self.deadline = Instant::now() + Duration::from_secs(6);
                        self.next_send = Instant::now();
                    } else {
                        self.phase = WkPhase::WaitMarkers;
                        self.deadline = Instant::now() + Duration::from_secs(8);
                        self.next_send = Instant::now();
                    }
                }
            }
            Some("wait") => {
                if value.get("tag").and_then(Value::as_str) == Some("wait")
                    && value.get("ok").and_then(Value::as_bool) == Some(true)
                {
                    self.pending_kind = None;
                    if self.phase == WkPhase::SetupWait {
                        self.phase = WkPhase::Action;
                        self.deadline = Instant::now() + Duration::from_secs(6);
                        self.next_send = Instant::now();
                    } else {
                        self.phase = WkPhase::Delay;
                        self.deadline = Instant::now() + Duration::from_millis(120);
                    }
                } else if Instant::now() >= self.next_send {
                    self.pending_kind = None;
                }
            }
            Some("tree") => {
                if value.get("role").is_some() {
                    self.pending_kind = None;
                    self.saved_tree = Some(value);
                    self.phase = WkPhase::Snapshot;
                    self.deadline = Instant::now() + Duration::from_secs(5);
                    self.snapshot_started = false;
                    let _ = backend;
                }
            }
            _ => {}
        }
    }

    fn tick_backend(&mut self, backend: &mut WkWebViewBackend) -> Result<bool, String> {
        backend.pump().map_err(|e| e.to_string())?;
        if self.started.is_some_and(|t| t.elapsed() > Duration::from_secs(180)) {
            return Err("WK dump timeout".into());
        }
        if self.pending_kind.is_some()
            && let Some(raw) = backend.take_eval_result()
        {
            self.handle_result(backend, raw);
        }
        if self.phase == WkPhase::WaitInitial {
            if Instant::now() >= self.deadline {
                return Err("WK initial load timeout".into());
            }
            if backend.page_loaded() {
                self.begin_scenario(backend);
            }
            return Ok(false);
        }
        if self.phase != WkPhase::Delay && Instant::now() >= self.deadline {
            return Err(format!(
                "WK dump step timeout in phase {:?} scenario {}",
                self.phase,
                self.scenarios
                    .get(self.index)
                    .map(|s| s.name)
                    .unwrap_or("done")
            ));
        }
        match self.phase {
            WkPhase::WaitInitial => {}
            WkPhase::Ready => {
                if self.pending_kind.is_none() && Instant::now() >= self.next_send {
                    self.send_eval(backend, "ready", READY_JS);
                    self.next_send = Instant::now() + Duration::from_millis(120);
                } else if self.pending_kind == Some("ready")
                    && Instant::now() >= self.next_send
                {
                    self.pending_kind = None;
                    self.next_send = Instant::now();
                }
            }
            WkPhase::SetupAction => {
                if self.pending_kind.is_none() && Instant::now() >= self.next_send {
                    if let Some(js) = self.scenarios[self.index].setup_js.clone() {
                        self.send_eval(backend, "action", &js);
                    }
                }
            }
            WkPhase::SetupWait => {
                if self.pending_kind.is_none() && Instant::now() >= self.next_send {
                    if let Some(js) = self.scenarios[self.index].setup_wait_js.clone() {
                        self.send_eval(backend, "wait", &js);
                        self.next_send = Instant::now() + Duration::from_millis(120);
                    }
                } else if self.pending_kind == Some("wait")
                    && Instant::now() >= self.next_send
                {
                    self.pending_kind = None;
                    self.next_send = Instant::now();
                }
            }
            WkPhase::Action => {
                if self.pending_kind.is_none() && Instant::now() >= self.next_send {
                    let js = self.scenarios[self.index].action_js.clone();
                    self.send_eval(backend, "action", &js);
                }
            }
            WkPhase::WaitMarkers => {
                if self.pending_kind.is_none() && Instant::now() >= self.next_send {
                    let js = self.scenarios[self.index].wait_js.clone();
                    self.send_eval(backend, "wait", &js);
                    self.next_send = Instant::now() + Duration::from_millis(120);
                } else if self.pending_kind == Some("wait")
                    && Instant::now() >= self.next_send
                {
                    self.pending_kind = None;
                    self.next_send = Instant::now();
                }
            }
            WkPhase::Delay => {
                if Instant::now() >= self.deadline {
                    self.phase = WkPhase::Tree;
                    self.deadline = Instant::now() + Duration::from_secs(5);
                    self.pending_kind = None;
                    self.next_send = Instant::now();
                }
            }
            WkPhase::Tree => {
                if self.pending_kind.is_none() && Instant::now() >= self.next_send {
                    self.send_eval(backend, "tree", DUMP_TREE_JS);
                }
            }
            WkPhase::Snapshot => {
                if !self.snapshot_started {
                    if let Some(result) = backend.take_snapshot_result() {
                        return self.finish_scenario(backend, result);
                    }
                    backend.start_snapshot().map_err(|e| e.to_string())?;
                    self.snapshot_started = true;
                    self.deadline = Instant::now() + Duration::from_secs(5);
                } else if let Some(result) = backend.take_snapshot_result() {
                    return self.finish_scenario(backend, result);
                }
            }
        }
        Ok(false)
    }

    fn finish_scenario(
        &mut self,
        backend: &mut WkWebViewBackend,
        result: Result<CapturedFrame, omnilet_gallery::GalleryError>,
    ) -> Result<bool, String> {
        let frame = result.map_err(|e| e.to_string())?;
        let tree = self.saved_tree.take().unwrap_or(Value::Null);
        let writer = self.writer.as_mut().expect("writer");
        writer.push(&self.scenarios[self.index], tree, frame, Vec::new())?;
        self.index += 1;
        if self.index >= self.scenarios.len() {
            let writer = self.writer.take().expect("writer");
            let out = self.out_path.clone();
            let _ = backend;
            writer.write(&out)?;
            return Ok(true);
        }
        self.begin_scenario(backend);
        Ok(false)
    }
}

impl ApplicationHandler for WkDumpApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.backend.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("OmniLet Gallery Dump")
            .with_inner_size(winit::dpi::LogicalSize::new(
                WINDOW_WIDTH as f64,
                WINDOW_HEIGHT as f64,
            ))
            .with_position(winit::dpi::LogicalPosition::new(100.0, 100.0))
            .with_visible(true);
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.result = Some(Err(format!("dump window failed: {error}")));
                event_loop.exit();
                return;
            }
        };
        let mut backend = WkWebViewBackend::new(Arc::clone(&window), self.scale);
        if let Err(error) = WebBackendPort::load(&mut backend, &self.web_dir) {
            self.result = Some(Err(error.to_string()));
            event_loop.exit();
            return;
        }
        if let Err(error) = WebBackendPort::set_active(&mut backend, true) {
            self.result = Some(Err(error.to_string()));
            event_loop.exit();
            return;
        }
        if let Err(error) = backend.set_body_bounds(UiRect::new(0, 0, BODY_WIDTH, BODY_HEIGHT)) {
            self.result = Some(Err(error.to_string()));
            event_loop.exit();
            return;
        }
        self.window = Some(window);
        self.backend = Some(backend);
        self.started = Some(Instant::now());
        self.phase = WkPhase::WaitInitial;
        self.deadline = Instant::now() + Duration::from_secs(15);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::CloseRequested) {
            event_loop.exit();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.result.is_some() {
            event_loop.exit();
            return;
        }
        let Some(mut backend) = self.backend.take() else {
            return;
        };
        match self.tick_backend(&mut backend) {
            Ok(true) => {
                self.result = Some(Ok(()));
                event_loop.exit();
                return;
            }
            Ok(false) => {
                self.backend = Some(backend);
                event_loop.set_control_flow(ControlFlow::WaitUntil(
                    Instant::now() + Duration::from_millis(16),
                ));
            }
            Err(error) => {
                self.result = Some(Err(error));
                event_loop.exit();
            }
        }
    }
}

fn run_wk_dump(web_dir: &Path, out_path: &Path, scale: f32) -> Result<(), String> {
    let writer = DumpWriter::new("wkwebview", scale, out_path)?;
    let event_loop = EventLoop::new().map_err(|error| format!("event loop: {error}"))?;
    event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now()));
    let mut app = WkDumpApp {
        web_dir: web_dir.to_path_buf(),
        out_path: out_path.to_path_buf(),
        scale,
        window: None,
        backend: None,
        writer: Some(writer),
        scenarios: all_scenarios(),
        index: 0,
        phase: WkPhase::WaitInitial,
        deadline: Instant::now(),
        started: None,
        pending_kind: None,
        next_send: Instant::now(),
        snapshot_started: false,
        saved_tree: None,
        result: None,
    };
    event_loop
        .run_app(&mut app)
        .map_err(|error| format!("dump run: {error}"))?;
    match app.result {
        Some(Ok(())) => Ok(()),
        Some(Err(error)) => Err(error),
        None => Err("WK dump ended without result".into()),
    }
}

/// Dispatch `--dump-layout <engine> <path>` on macOS.
pub fn run_dump(
    engine: &str,
    web_dir: &Path,
    hmi_dir: &Path,
    out_path: &Path,
    scale: f32,
) -> Result<(), String> {
    match engine {
        "native" => run_native_dump(hmi_dir, out_path, scale),
        "cef" => run_cef_dump(web_dir, out_path, scale),
        "wkwebview" => run_wk_dump(web_dir, out_path, scale),
        other => Err(format!("unknown dump engine: {other}")),
    }
}
