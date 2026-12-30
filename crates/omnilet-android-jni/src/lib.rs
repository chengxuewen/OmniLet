//! Thin Android JNI glue over the C ABI v1 (D39 card 3 + D40; Task 4.2).
//!
//! No package verification, storage, or update logic lives here; every call
//! translates Java types and forwards to `omnilet-abi`.

use jni::errors::{Result as JniResult, ThrowRuntimeExAndDefault};
use jni::objects::{Global, JClass, JObject, JString, JValue};
use jni::sys::{jbyteArray, jfloat, jint, jlong, jstring};
use jni::{jni_sig, jni_str, Env, EnvUnowned, JavaVM};
use omnilet_abi::{
    OmAbiConfig, OmContainer, om_abi_version, om_container_attach_view, om_container_background,
    om_container_create, om_container_destroy, om_container_detach_view, om_container_foreground,
    om_container_open, om_container_post_event, om_container_set_event_callback, OM_OK,
};
#[cfg(feature = "hmi")]
use omnilet_hmi_host::editor::EditKey;
#[cfg(feature = "hmi")]
use omnilet_hmi_host::session::{DynamicSession, InputOutcome};
#[cfg(feature = "hmi")]
use omnilet_hmi_render::dynamic::{DynamicNode, ViewportSize};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};

#[cfg(feature = "hmi")]
const HMI_WIDTH: u32 = 1024;
#[cfg(feature = "hmi")]
const HMI_HEIGHT: u32 = 712;
#[cfg(feature = "hmi")]
const HMI_SECTION_METHODS: [&str; 7] = [
    "selectLayout",
    "selectText",
    "selectButtons",
    "selectLists",
    "selectState",
    "selectInput",
    "selectUpdates",
];

#[cfg(feature = "hmi")]
struct HmiHandle {
    session: DynamicSession,
}

struct CallbackCtx {
    vm: JavaVM,
    view: Global<JObject<'static>>,
}

struct AttachHolder {
    _view: Global<JObject<'static>>,
}

struct JniHandle {
    container: *mut OmContainer,
    attach: Option<Box<AttachHolder>>,
    callback: Option<Box<CallbackCtx>>,
}

fn c_string(value: &str) -> Option<CString> {
    CString::new(value).ok()
}

unsafe extern "C" fn on_container_event(user_data: *mut c_void, kind: u32, message: *const c_char) {
    if user_data.is_null() {
        return;
    }
    // SAFETY: user_data points to a live CallbackCtx owned by JniHandle until destroy.
    let ctx = unsafe { &*(user_data as *const CallbackCtx) };
    let message_text = if message.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned()
    };
    let _ = ctx.vm.attach_current_thread(|env| -> JniResult<()> {
        let java_string = env.new_string(&message_text)?;
        env.call_method(
            &ctx.view,
            jni_str!("onContainerEvent"),
            jni_sig!("(ILjava/lang/String;)V"),
            &[JValue::Int(kind as jint), JValue::Object(&java_string)],
        )?;
        Ok(())
    });
}

fn with_handle<'a>(handle: jlong, f: impl FnOnce(&'a mut JniHandle) -> jint) -> jint {
    if handle == 0 {
        return omnilet_abi::OM_ERR_INVALID_ARG;
    }
    // SAFETY: handle is a JniHandle pointer created by nativeCreate and consumed by nativeDestroy.
    let handle_ref = unsafe { &mut *(handle as *mut JniHandle) };
    f(handle_ref)
}

fn string_arg(env: &mut Env, arg: &JString) -> JniResult<String> {
    arg.try_to_string(env)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeAbiVersion<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
) -> jint {
    om_abi_version() as jint
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeCreate<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    data_dir: JString<'local>,
) -> jlong {
    env.with_env(|env| -> JniResult<jlong> {
        let dir = string_arg(env, &data_dir)?;
        let dir_c = c_string(&dir).ok_or(jni::errors::Error::NullPtr("data_dir"))?;
        let cfg = OmAbiConfig {
            struct_size: std::mem::size_of::<OmAbiConfig>() as u32,
            data_dir: dir_c.as_ptr(),
        };
        let mut container: *mut OmContainer = std::ptr::null_mut();
        let code = om_container_create(&cfg, &mut container);
        if code != OM_OK || container.is_null() {
            return Ok(0);
        }
        let boxed = Box::new(JniHandle { container, attach: None, callback: None });
        Ok(Box::into_raw(boxed) as jlong)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeDestroy<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_handle(handle, |h| {
        let code = om_container_destroy(h.container);
        h.attach = None;
        h.callback = None;
        // SAFETY: handle is consumed exactly once here.
        let _ = unsafe { Box::from_raw(h as *mut JniHandle) };
        code as jint
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeAttachView<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    view: JObject<'local>,
) -> jint {
    env.with_env(|env| -> JniResult<jint> {
        let global = env.new_global_ref(view)?;
        Ok(with_handle(handle, |h| {
            if h.attach.is_some() {
                return omnilet_abi::OM_ERR_INVALID_STATE;
            }
            let mut holder = Box::new(AttachHolder { _view: global });
            let ptr = (&mut *holder as *mut AttachHolder).cast::<c_void>();
            let code = om_container_attach_view(h.container, ptr);
            if code == OM_OK {
                h.attach = Some(holder);
            }
            code as jint
        }))
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeDetachView<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_handle(handle, |h| {
        let code = om_container_detach_view(h.container);
        if code == OM_OK {
            h.attach = None;
        }
        code as jint
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeOpen<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    package_dir: JString<'local>,
) -> jint {
    env.with_env(|env| -> JniResult<jint> {
        let dir = string_arg(env, &package_dir)?;
        let dir_c = c_string(&dir).ok_or(jni::errors::Error::NullPtr("package_dir"))?;
        Ok(with_handle(handle, |h| om_container_open(h.container, dir_c.as_ptr()) as jint))
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeForeground<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_handle(handle, |h| om_container_foreground(h.container) as jint)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeBackground<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_handle(handle, |h| om_container_background(h.container) as jint)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeSetEventCallback<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    view: JObject<'local>,
) -> jint {
    env.with_env(|env| -> JniResult<jint> {
        let vm = env.get_java_vm()?;
        let global = env.new_global_ref(view)?;
        Ok(with_handle(handle, |h| {
            let mut ctx = Box::new(CallbackCtx { vm, view: global });
            let ptr = (&mut *ctx as *mut CallbackCtx).cast::<c_void>();
            let code = om_container_set_event_callback(h.container, Some(on_container_event), ptr);
            if code == OM_OK {
                h.callback = Some(ctx);
            }
            code as jint
        }))
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[cfg(feature = "hmi")]
fn with_hmi_handle<'a>(handle: jlong, f: impl FnOnce(&'a mut HmiHandle) -> jint) -> jint {
    if handle == 0 {
        return omnilet_abi::OM_ERR_INVALID_ARG;
    }
    // SAFETY: handle is an HmiHandle pointer created by nativeHmiCreate and consumed by nativeHmiDestroy.
    let handle_ref = unsafe { &mut *(handle as *mut HmiHandle) };
    f(handle_ref)
}

#[cfg(feature = "hmi")]
fn find_tap_uid(node: &DynamicNode, method: &str) -> Option<String> {
    if node.tap.as_deref() == Some(method) {
        return Some(node.uid.clone());
    }
    node.children.iter().find_map(|child| find_tap_uid(child, method))
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiCreate<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    hmi_dir: JString<'local>,
    width: jint,
    height: jint,
    scale: jfloat,
) -> jlong {
    env.with_env(|env| -> JniResult<jlong> {
        let dir = string_arg(env, &hmi_dir)?;
        let script_path = std::path::Path::new(&dir).join("pages/index/index.hmi.js");
        let Ok(script) = std::fs::read_to_string(&script_path) else {
            return Ok(0);
        };
        let viewport = if width > 0 && height > 0 {
            ViewportSize { width: width as u32, height: height as u32 }
        } else {
            ViewportSize { width: HMI_WIDTH, height: HMI_HEIGHT }
        };
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let Ok(session) = DynamicSession::load_with_scale(&script, viewport, scale) else {
            return Ok(0);
        };
        Ok(Box::into_raw(Box::new(HmiHandle { session })) as jlong)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiResize<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    width: jint,
    height: jint,
) -> jint {
    with_hmi_handle(handle, |h| {
        if width <= 0 || height <= 0 {
            return 0;
        }
        let viewport = ViewportSize { width: width as u32, height: height as u32 };
        match h.session.resize(viewport) {
            Ok(()) => 1,
            Err(_) => 0,
        }
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiSelectedSection<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_hmi_handle(handle, |h| {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(h.session.state_json()) else {
            return -1;
        };
        let Some(section) = value.get("activeSection").and_then(|v| v.as_str()) else {
            return -1;
        };
        let methods = [
            ("layout", 0),
            ("text", 1),
            ("buttons", 2),
            ("lists", 3),
            ("state", 4),
            ("input", 5),
            ("updates", 6),
        ];
        methods
            .iter()
            .find_map(|(name, idx)| (*name == section).then_some(*idx))
            .unwrap_or(-1)
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiDestroy<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_hmi_handle(handle, |h| {
        // SAFETY: handle is consumed exactly once here.
        let _ = unsafe { Box::from_raw(h as *mut HmiHandle) };
        omnilet_abi::OM_OK as jint
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiWidth<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_hmi_handle(handle, |h| h.session.pixel_width() as jint)
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiHeight<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_hmi_handle(handle, |h| h.session.pixel_height() as jint)
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiRender<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jbyteArray {
    env.with_env(|env| -> JniResult<jbyteArray> {
        let frame = if handle == 0 {
            Vec::new()
        } else {
            // SAFETY: handle is an HmiHandle pointer live until nativeHmiDestroy.
            let h = unsafe { &*(handle as *const HmiHandle) };
            h.session.frame_rgba().to_vec()
        };
        if frame.is_empty() {
            return Ok(std::ptr::null_mut());
        }
        Ok(env.byte_array_from_slice(&frame)?.into_raw())
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiTap<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    x: jfloat,
    y: jfloat,
) -> jint {
    with_hmi_handle(handle, |h| match h.session.tap_at(x, y) {
        Ok(outcome) if outcome.target.is_some() || outcome.outcome.is_some() => 1,
        _ => 0,
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiTapSection<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    index: jint,
) -> jint {
    with_hmi_handle(handle, |h| {
        let Some(method) = HMI_SECTION_METHODS.get(index as usize) else {
            return 0;
        };
        let Some(uid) = find_tap_uid(h.session.tree(), method) else {
            return 0;
        };
        match h.session.apply_event(&uid) {
            Ok(_) => 1,
            Err(_) => 0,
        }
    })
}

#[cfg(feature = "hmi")]
fn changed(outcome: InputOutcome) -> jint {
    if outcome.target.is_some()
        || outcome.focused.is_some()
        || outcome.outcome.is_some()
        || outcome.value.is_some()
        || !outcome.damage_rects.is_empty()
    {
        1
    } else {
        0
    }
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiPointerTap<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    x: jfloat,
    y: jfloat,
) -> jint {
    with_hmi_handle(handle, |h| match h.session.pointer_tap(x, y) {
        Ok(outcome) if outcome.focused.is_some() => 1,
        _ => 0,
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiInputValue<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jstring {
    env.with_env(|env| -> JniResult<jstring> {
        if handle == 0 {
            return Ok(std::ptr::null_mut());
        }
        // SAFETY: handle is an HmiHandle pointer live until nativeHmiDestroy.
        let h = unsafe { &*(handle as *const HmiHandle) };
        if h.session.editor().focused_uid().is_none() {
            return Ok(std::ptr::null_mut());
        }
        Ok(env.new_string(h.session.editor().value())?.into_raw())
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiInputCaret<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_hmi_handle(handle, |h| {
        if h.session.editor().focused_uid().is_none() {
            -1
        } else {
            h.session.editor().cursor() as jint
        }
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiInsertText<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    text: JString<'local>,
) -> jint {
    env.with_env(|env| -> JniResult<jint> {
        let text = string_arg(env, &text)?;
        Ok(with_hmi_handle(handle, |h| {
            h.session
                .insert_text(&text)
                .map(changed)
                .unwrap_or(0)
        }))
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiBackspace<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_hmi_handle(handle, |h| {
        h.session
            .handle_key(EditKey::Backspace)
            .map(changed)
            .unwrap_or(0)
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiConfirm<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_hmi_handle(handle, |h| {
        h.session
            .handle_key(EditKey::Enter)
            .map(changed)
            .unwrap_or(0)
    })
}

#[cfg(feature = "hmi")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiBlur<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jint {
    with_hmi_handle(handle, |h| {
        h.session.blur_input().map(changed).unwrap_or(0)
    })
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiCreate<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _hmi_dir: JString<'local>,
    _width: jint,
    _height: jint,
    _scale: jfloat,
) -> jlong {
    0
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiResize<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
    _width: jint,
    _height: jint,
) -> jint {
    0
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiSelectedSection<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
) -> jint {
    -1
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiDestroy<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
) -> jint {
    omnilet_abi::OM_OK as jint
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiWidth<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
) -> jint {
    0
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiHeight<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
) -> jint {
    0
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiRender<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
) -> jbyteArray {
    std::ptr::null_mut()
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiTap<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
    _x: jfloat,
    _y: jfloat,
) -> jint {
    0
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiTapSection<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
    _index: jint,
) -> jint {
    0
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiPointerTap<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
    _x: jfloat,
    _y: jfloat,
) -> jint {
    0
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiInputValue<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
) -> jstring {
    std::ptr::null_mut()
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiInputCaret<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
) -> jint {
    -1
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiInsertText<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
    _text: JString<'local>,
) -> jint {
    0
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiBackspace<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
) -> jint {
    0
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiConfirm<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
) -> jint {
    0
}

#[cfg(not(feature = "hmi"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeHmiBlur<'local>(
    _env: EnvUnowned<'local>,
    _class: JClass<'local>,
    _handle: jlong,
) -> jint {
    0
}

fn raw_container(handle: jlong) -> Option<*mut OmContainer> {
    if handle == 0 {
        return None;
    }
    // SAFETY: handle is a JniHandle pointer created by nativeCreate and live until nativeDestroy.
    Some(unsafe { (*(handle as *mut JniHandle)).container })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeStorageGet<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    key: JString<'local>,
) -> jstring {
    env.with_env(|env| -> JniResult<jstring> {
        let key_text = string_arg(env, &key)?;
        let value = match raw_container(handle) {
            Some(container) => omnilet_abi::mobile_storage_get(container, &key_text)
                .ok()
                .flatten(),
            None => None,
        };
        match value {
            Some(text) => Ok(env.new_string(text)?.into_raw()),
            None => Ok(std::ptr::null_mut()),
        }
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativeStorageSet<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    key: JString<'local>,
    value: JString<'local>,
) -> jint {
    env.with_env(|env| -> JniResult<jint> {
        let key_text = string_arg(env, &key)?;
        let value_text = string_arg(env, &value)?;
        let code = match raw_container(handle) {
            Some(container) => match omnilet_abi::mobile_storage_set(container, &key_text, &value_text)
            {
                Ok(()) => omnilet_abi::OM_OK,
                Err(_) => omnilet_abi::OM_ERR_INVALID_STATE,
            },
            None => omnilet_abi::OM_ERR_INVALID_ARG,
        };
        Ok(code as jint)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_omnilet_demo_OmniLetJni_nativePostEvent<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    handle: jlong,
    event_json: JString<'local>,
) -> jint {
    env.with_env(|env| -> JniResult<jint> {
        let text = string_arg(env, &event_json)?;
        let text_c = c_string(&text).ok_or(jni::errors::Error::NullPtr("event_json"))?;
        Ok(with_handle(handle, |h| om_container_post_event(h.container, text_c.as_ptr()) as jint))
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}
