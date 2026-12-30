# Testing Requirements

## Minimum Test Coverage: 80%

Test Types (ALL required):
1. **Unit Tests** - Individual functions, utilities, components
2. **Integration Tests** - API endpoints, database operations
3. **E2E Tests** - Critical user flows (framework chosen per language)

## Test-Driven Development

MANDATORY workflow:
1. Write test first (RED)
2. Run test - it should FAIL
3. Write minimal implementation (GREEN)
4. Run test - it should PASS
5. Refactor (IMPROVE)
6. Verify coverage (80%+)

## Troubleshooting Test Failures

1. Use **tdd-guide** agent
2. Check test isolation
3. Verify mocks are correct
4. Fix implementation, not tests (unless tests are wrong)

## Agent Support

- **tdd-guide** - Use PROACTIVELY for new features, enforces write-tests-first

## Test Structure (AAA Pattern)

Prefer Arrange-Act-Assert structure for tests:

```typescript
test('calculates similarity correctly', () => {
  // Arrange
  const vector1 = [1, 0, 0]
  const vector2 = [0, 1, 0]

  // Act
  const similarity = calculateCosineSimilarity(vector1, vector2)

  // Assert
  expect(similarity).toBe(0)
})
```

### Test Naming

Use descriptive names that explain the behavior under test:

```typescript
test('returns empty array when no markets match query', () => {})
test('throws error when API key is missing', () => {})
test('falls back to substring search when Redis is unavailable', () => {})
```

## Testing Honesty (distilled predecessor lessons, portable)

1. **Name the tier of every claim**: when reporting "tests pass", state what was actually exercised (unit / integration / E2E / human-verified). An interaction or visual surface that no automated test covers must be reported as "not verified", never implied by green unit tests.
2. **No observable assertions on HashMap/set iteration order**: green in a single local run, red in a full CI run. Lock deterministic semantics by counts/contents, not order; re-run a flaky-suspect test ~5x before committing.
3. **A gate that greps must prove it can bite**: before trusting a new grep-based check, run it once against a known-positive sample; a pattern that never matches is a permanently green false gate. Gate commands must not end in a pipe (the pipe's exit code masks the command's failure).
4. **Host-environment masking** — a test green in jsdom/browser/node proves only that host's globals exist; artifacts running on a leaner runtime (mini-program JSC, embedded engine) need a bare-context leg (`node:vm` with window/document/process asserted undefined first). jsdom-green ≠ device-green; see PIT-5.
5. **A user-reported runtime bug needs a red-capable automated proof**: after adding a regression test, run it against the unfixed code first; if it passes before the fix, it is not evidence (XCUITest `doubleTap()` did not reproduce WKWebView double-tap zoom for three rounds). Find a probe that actually fails — e.g., a pinch-zoom frame assertion (`testGalleryWebZoomGesturesDoNotZoom`) or a config/meta assertion — observe the red failure, then make it green. Check: `bash scripts/test_ios_gallery_zoom.sh` (and its red log in `docs/plans/_archive/mobile-typography-parity/evidence/ios-zoom-pinch-red.log`). See PIT-53.
6. **WebView/UI tests must wait for real content and model mobile event ordering**: shell chrome buttons exist before the WKWebView page is ready, so wait for an initial rendered content marker (`Gallery section: layout`) before tapping shell navigation; and synchronous fake-DOM focus tests miss real mobile focus transitions (`blur` → state-driven microtask → second focus) that destroy input nodes. Cover cross-input focus/keyboard switching in real iOS/Android WebView tests and in a JSDOM test that flushes after blur before focusing the next input. Check: `pnpm --dir compiler exec vitest run src/input-dom-adapter.test.ts`, `bash scripts/test_ios_gallery_zoom.sh`, `python3 scripts/testlab/mobile_gallery_web_regression.py --serial emulator-5554`. See PIT-54.

7. **Real-device UI automation must respect OS chrome, signing and device state**: XCUITest/WebView accessibility can expose page DOM buttons with the same label as host controls; query stable accessibility identifiers (`shell-*`, `hmi-view`), compute native coordinates from the layout tokens rather than a single-device constant, wait for a rendered heading after navigation, and set the required orientation in `setUp`. Real iOS needs Developer Mode + Trust + a selected Team + keychain codesign approval + device developer-app trust, and must stay unlocked while `xcodebuild test` runs; Android real-device WebView may need device-specific multiprocess diagnosis (see PIT-57..PIT-59). Check: `OMNILET_IOS_DEVICE=1 OMNILET_IOS_UDID=<udid> DEVELOPMENT_TEAM=<team> bash scripts/test_ios_gallery_zoom.sh`; `python3 scripts/testlab/mobile_gallery_web_regression.py --serial <serial>`.

## Runnable Check

```bash
# Tier structure + red-lines defined in docs/contracts/test-matrix.md (D6). Runner commands land with T1 CI at scaffold (see mvp-checklist F1).
echo 'test matrix defined (docs/contracts/test-matrix.md); runner wiring lands at scaffold — see mvp-checklist F1'
```
