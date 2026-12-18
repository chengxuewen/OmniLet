# Gate T4 — Real-device sampling record (template)

- **Status**: unverified (not executed; simulator/emulator evidence never ticks T4)
- **Execute**: follow `docs/contracts/manual-acceptance.md` Gate T4 steps on real devices.
- **Evidence**: attach per-device logs/screenshots paths after human execution.

## Record

| Platform/Device | OS/build | Engine/flavor | Package sha256 | Checks executed | Result | Operator/date | Evidence |
|---|---|---|---|---|---|---|---|
| Windows `<device>` | `<build>` | WebView2/V8 | `<sha256>` | `<checks>` | `<pass\|fail\|blocked>` | `<name/date>` | `<path>` |
| Linux `<device>` | `<build>` | WebKitGTK/V8 or lite | `<sha256>` | `<checks>` | `<pass\|fail\|blocked>` | `<name/date>` | `<path>` |
| macOS/iOS `<device>` | `<build>` | WKWebView/JSC | `<sha256>` | `<checks>` | `<pass\|fail\|blocked>` | `<name/date>` | `<path>` |
| Android `<device>` | `<build>` | WebView/V8 or lite | `<sha256>` | `<checks>` | `<pass\|fail\|blocked>` | `<name/date>` | `<path>` |

- Overall result: `<unverified|blocked|pass|fail>`
- Blocker notes: `<platform resource or device availability notes>`
