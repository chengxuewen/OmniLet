# QuickApp competitor profile

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-16; facts, numbers and links are as of that snapshot date.
> Snapshot date: 2026-10-16 | Sources: quickapp.cn site, doc.quickapp.cn official specification docs (framework/manifest/APIs) | Public pages are the source of truth; engine-version capability annotations follow the doc site's version of that day

## 1. Project profile

QuickApp is a standardized "install-free app" form defined by a **phone-vendor alliance**: developed with the front-end stack, **native rendering**, deeply integrated into vendor phone OSes; users reach services directly from system-level entries (global search, minus-one screen, browser, desktop, etc.) without downloading or installing.

Official background introduction:

> In March 2018, 10 major domestic phone vendors including Xiaomi, OPPO, vivo and Huawei founded the QuickApp alliance, unified the technical specifications, and guaranteed that a QuickApp developed by a developer can run directly on phones from all vendors in the alliance.

- **Essence**: another light-app standard contemporaneous with WeChat mini-programs, differing by its **vendor OS-level integration** (the engine is built into the phone OS) rather than embedding inside a super-app — therefore entries are at the system layer (global search, voice assistant, app store, browser, system desktop, security center, information assistant, PUSH, ads, SMS templates, etc.).
- **Value proposition**: web pages need no install but have poor experience; native Apps feel good but need download/install. QuickApp = install-free + native experience, "having both the dual advantages of H5 and native apps".
- **Relation to OmniLet**: QuickApp is **one of the target platforms** of OmniLet's multi-end compilation (whitepaper §4.1: emit `.rpk` packages), not a container-side competitor — OmniLet reaches vendor OS traffic through the QuickApp alliance; its DSL/spec is one reference frame for the unified DSL design.

## 2. Architecture and principles (parts relevant to OmniLet)

**Tech stack**: front-end stack + native rendering. MVVM design pattern, "similar to how Vue is developed", data-driven, no DOM manipulation needed.

**Project structure**: one `manifest.json` + multiple page/component `.ux` files; a `.ux` file inlines the UI template, styles, data definitions and event callbacks.

**manifest.json core fields** (must be generated when OmniLet compiles to QuickApp):

- `package` / `name` / `icon` / `versionName` / `versionCode` / `minPlatformVersion` (compatibility check)
- `features`: **explicit interface-permission declaration** — most system interfaces (such as `system.network`) must be declared here or cannot be called; `config.background.features` requests background-running interfaces (audio/geolocation/record/request etc.)
- `router`: page route table (entry, pages[].component/path/filter/launchMode, errorPage); a filter can declare a page handling a URL request (deeplink-like routing)
- `display`: titleBar, status-bar immersion, portrait/landscape, notch drawing, themeMode, menuBar share config, pageCache and many UI settings
- `subpackages` (1040+): subpackage loading, with "base" reserved as the base package name
- `trustedSslDomains` (1060+): trusted https sites for the web component

**Interface system**: synchronous interfaces return directly; asynchronous interfaces use callbacks or Promises (1010+). Interfaces are mounted on demand in the form of `system.*` service/feature, covering network, storage, audio, recording, geolocation and other system features plus third-party service integration (payments etc.).

**Runtime model**: the framework is deeply integrated into each vendor's OS; it manages page routing and lifecycle; rendering uses each vendor engine's native controls/self-drawn pipeline (not WebView).

## 3. Features and capabilities

- **Developer tools**: QuickApp IDE (or command-line hap toolchain) + Chrome DevTools debugging; preview, real-device debugging, upload then distribution after **vendor signing**.
- **Listing process**: register on the QuickApp site -> complete profile -> **bind at least one vendor developer account** -> submit for review -> distributed through vendor channels. Develop once and run on alliance vendor devices, but review/signing/traffic entries remain fragmented per vendor.
- **Engine-version fragmentation**: capabilities are annotated with `1040+` / `1050+` / `1060+` / `1070+` / `1080+` / `1100+` etc.; the engine versions built into vendor phone OSes vary widely, and `minPlatformVersion` compatibility checking is a must for listing — one of the "dirtiest" targets in compile-side multi-end adaptation.

## 4. Pros and cons

**Pros**: vendor OS-level engine integration brings system-level entries and install-free direct access; unified specs mean develop once and run on alliance devices; the front-end stack + native rendering gives a smooth experience (the founding premise validated non-WebView rendering feasibility); the permission declaration model is clear.

**Cons/risks**: distribution dividends are diminishing — many entries but weak user mindshare, single-vendor traffic is fragmented, ecosystem heat is below mini-programs; engine-version fragmentation is severe and compatibility cost is high; after Huawei moved to HarmonyOS its investment statement changed, and the alliance coverage is mainly domestic Android; several third-party multi-end frameworks have lowered the maintenance priority of this target.

## 5. Takeaways for OmniLet (mapped to modules)

1. **A realistic sample of the compile-target adaptation layer**: QuickApp's `.ux` + manifest structure differs greatly from WeChat mini-programs (template/style inlining, features permission declaration, router/filter model); it is one of the best touchstones for verifying OmniLet invariant "platform differences appear only in the compile-time adapter layer" — if the QuickApp target cannot stay free of business-side `#ifdef`, the IR design has a hole (-> compile engine).
2. **The explicit permission-declaration model is worth absorbing**: manifest `features` declares interface permissions on demand, `background.features` requests background capabilities separately — OmniLet's own container permission model can reference this: unified API default minimal grant + manifest declaration escalation (-> container SDK / sandbox).
3. **Engine-version fragmentation = the compiler needs a "capability-check shim"**: capabilities are annotated up to 4-digit platform version numbers (1040+...); compiling to QuickApp must support degrading/trimming features by `minPlatformVersion`; design this into the compile pipeline once (-> compile engine).
4. **Native rendering validates the OmniLet HMI mode direction**: QuickApp's "front-end stack + native rendering" founding premise points the same way as OmniLet's in-house GPU rendering (Display List + Dirty Rect); it proves "a front-end-stack app with non-WebView rendering" is feasible and feels smooth to users (-> render engine).

## 6. Non-adopted / avoided points

- **Not used as the unified DSL baseline syntax**: QuickApp as a compile target sits in the second tier (whitepaper §8 already places it in the 6-12 month stage); the `.rpk` packaging spec (manifest/ux structure, subpackages, features declaration) corresponds to the "QuickApp compile-target adapter layer", but the DSL baseline remains the WeChat syntax family.
- **Do not bet on its distribution traffic**: expectations of it as a distribution channel should be conservative; the value of keeping `.rpk` output capability lies in "full-platform coverage" completeness, not traffic acquisition.

## 7. Sources + snapshot date

- Site: https://www.quickapp.cn/
- Doc center: https://doc.quickapp.cn/
- Framework introduction: https://doc.quickapp.cn/framework/
- Manifest spec: https://doc.quickapp.cn/framework/manifest.html
- Interface system: https://doc.quickapp.cn/features/
- Overview (background/entries/flow): https://doc.quickapp.cn/
