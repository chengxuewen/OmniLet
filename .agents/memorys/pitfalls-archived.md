# pitfalls — archive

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
