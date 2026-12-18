# pitfalls — archive

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

## PIT-1: CEF Response mime_type carrying a "; charset=..." parameter → text/plain fallback (2026-10-20)
- **Symptom**: omnilet:// page load_end=200, all bytes delivered (read n=82), but rendered as a single-line 649px blob of tiny black text (HTML source shown as text), no background or styles
- **Root cause**: the `cef_response.mime_type` field accepts a bare type only (`text/html`); stuffing in `text/html; charset=utf-8` breaks MIME parsing and Chromium falls back to text/plain
- **Solution**: pass the bare type for mime; charset goes through the separate `Response::set_charset("utf-8")` (the method exists at bindings line 24386)
- **Verification**: `cef_lifecycle` OFFLINE-CONTENT proof green=true; frame bbox went from a single-line source dump to full-bleed green
- **Forbidden**: passing any parameterized (`;`-carrying) string to set_mime_type

## PIT-2: example wrote data:-URL-style %23 into a real HTML file → illegal CSS color, transparent background (2026-10-20, the true black-frame root cause)
- **Symptom**: after the supply chain was fixed (mime), the center pixel stayed (0,0,0) with whole-frame alpha=0 — the page "rendered empty"
- **Root cause**: `cef_lifecycle.rs` generated the demo page via `std::fs::write` with CSS `background:%2300aa44` — `%23` is percent-encoding for data: URLs; file content is never URL-decoded, so CSS received an illegal color → transparent body (under OSR, a frame with no background layer is alpha=0 black)
- **Solution**: use the real `#00aa44` inside file content; escape only URL strings (data: / navigate parameters)
- **Verification**: green=true pixel=(0,170,68), rc=0
- **Forbidden**: carrying URL-context escaping/encoding into file/string content; when debugging an empty frame, dump the whole frame first (ppm/PIL) and read what actually rendered before guessing at the pipeline

## PIT-3: cef-rs message_router cefQuery silently sends nothing if either callback is missing (2026-10-20)
- **Symptom**: window.cefQuery exists (typeof=function), calls throw nothing, eval ok — yet the browser side receives zero messages (bridge_hits=0)
- **Root cause**: RendererSideV8Handler::execute reads onSuccess/onFailure via value_bykey; with a key missing, V8 reads back undefined and hits the `is_function()==0 → return_exception` branch — once the exception is set at the handler layer, **the JS side only sees an undefined return, and a facade that ignores the return value silently drops the call**
- **Solution**: the facade passes BOTH functions on every cefQuery (a noop / onError-console suffices); see the D20 BOOTSTRAP_JS
- **Verification**: example probe matrix (raw call with both callbacks delivers immediately; the same-shaped call missing a callback sends nothing); acceptance hit counter
- **Forbidden**: guessing "optional callbacks" from upstream comments — the behavioral probe matrix is authoritative

## PIT-4: CefV8Context::eval with null output slots → false, no exception (2026-10-20)
- **Symptom**: eval of a long JS block returns ok=0 with exc=None, while short expressions in the same context succeed
- **Root cause**: in cef-rs `eval(code, url, line, retval, exception)` the retval/exception are Option slots; passing None yields a null pointer, and the C++ implementation treats a null out-parameter as an invalid call and returns false outright — nothing compiled, nothing executed, no exception set
- **Solution**: always provide Some(&mut Option<T>) containers for both output slots; discard the result when unused
- **Verification**: the ONLY change that flipped bootstrap eval from ok=0 to ok=1 was adding the retval container
- **Forbidden**: passing null to a C API's out-parameters to "ignore the return value"

## PIT-5: jsdom/browser-environment tests mask real-device crashes (2026-10-21, compile-slice1 T11, final review caught 2)
- **Symptom**: the behavior tier was all green under miniprogram-simulate (jsdom), but the artifact crashes on a real WeChat device — two jsdom masks: (1) an adapter zombie line `stop?.()` (jsdom has window.stop and swallows it; a real device throws ReferenceError before onUnload); (2) bare `process.env.NODE_ENV` in vendor (node has process; a real device explodes at load)
- **Root cause**: the test host's global set (jsdom/node) is a superset of the target runtime (WeChat JSC/V8 page environment); any assertion green under jsdom answers only for "what jsdom has", never for "what the real device has"
- **Solution**: environment-independent critical paths (vendor load, lifecycle hooks) get a **bare node:vm leg**: load in a global environment with no window/document/process and run created→detached once; assert missing globals via `typeof === 'undefined'` FIRST, then test behavior (see `compiler/tests/device-detach.test.ts`, dual legs dev+prod)
- **Verification**: `pixi run pnpm --dir compiler test device-detach` green + bite-probe: replaying the old bundle (the git object containing the zombie line) must go red (`ReferenceError: stop is not defined`)
- **Forbidden**: claiming an artifact "runs on real devices" with only jsdom/browser-host legs; before the human-review tier, every environment assertion must name its host environment
