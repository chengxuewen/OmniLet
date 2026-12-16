---
name: observability-and-instrumentation
description: "Instrument OmniLet with useful logs, metrics, and traces: structured fields, RED metrics, spans across container/host/compiler boundaries, symptom-based alerts, and low-cardinality labels. Use when adding visibility or diagnosing production behavior."
type: process
---

# Observability and Instrumentation

> Instrument the question you will ask at 3 a.m.

## Trigger Conditions

- A new container, host/CEF bridge, or compiler path needs visibility.
- A runtime symptom cannot be explained by existing logs.
- You need latency/error/throughput metrics or a trace across package verification, serving, or bridge dispatch.
- The user says "add logs / metrics / traces / alerts / observability" or "加日志 / 指标 / 追踪 / 告警 / 可观测性" <!-- c1:allow:trigger -->

## Do Not Use

- Pure performance tuning: use `performance-optimization`.
- A one-off debug print or failure investigation: use `debugging-and-error-recovery`.
- Security audit logging and secret redaction review: coordinate with `security-hardening`.

## Signal Selection

| Question | Signal |
|---|---|
| Is it failing? | error counter + structured error log |
| Is it slow? | latency histogram (p50/p95/p99) + span |
| Is it saturated? | queue depth, worker utilization, connection count |
| Where did it fail? | trace/span with correlation ID |
| Who is affected? | low-cardinality dimensions (route, flavor, error class, stage) |

## Workflow

### 1. State the question

Write the question first: "Why does a signed package fail to open on a host after a hot update?"
The question decides the signal; a generic "add logs" does not.

### 2. Place the signal at the boundary

- Container (`crates/omnilet-container`): boot, package verify, signature/hash checks, offline serving, navigation/cage decisions, `--dir` smoke.
- Host/CEF bridge (`crates/omnilet-cef`): lifecycle transitions, renderer/pump events, bridge dispatch, injected-script calls, navigation/policy blocks.
- Compiler (`compiler/`): ingest, rewrite, rule-table selection, codegen per target, diagnostics and build duration.
- Operator/console surfaces later: request in/out, error class, queue depth, freshness (do not instrument code-zero slices ahead of implementation).

### 3. Use structured fields

```text
event=package_verify_failed stage=signature app=<id> version=<n> result=reject reason=<code>
```

- Stable event names; no prose-only messages.
- Include correlation/app/version IDs where useful, but never secrets, tokens, keys, or raw user content.
- One log per state transition, not per event/tick.

### 4. Metrics: RED + saturation

- **Rate**: requests, package opens, bridge calls, or compile jobs per second.
- **Errors**: failures by class, not one generic counter.
- **Duration**: histogram with explicit buckets.
- **Saturation**: queue/worker/connection limits.

Keep labels low-cardinality; never put app IDs, URLs, paths, or timestamps in metric labels.

### 5. Traces

- One span per boundary crossing; propagate trace context across container, bridge, and compiler steps.
- Record the outcome (ok/error) and key attributes, not the payload.
- Sample deliberately; keep errors sampled at 100% where possible.

### 6. Alerts

- Alert on symptoms users feel: startup failure rate, bridge dispatch error rate, renderer crash rate, compile failure rate, p95 latency.
- Do not alert on a single log line or a raw counter without a threshold/window.
- Every alert needs an owner, a runbook, and a rollback/ack path.

### 7. Verify

- Trigger the path and confirm the signal appears once, with the right fields.
- Check cardinality and volume; a metric that explodes is an outage risk.
- Run the relevant gates and a smoke/load scenario where applicable (`pixi run test`, `pixi run ci`).

## Anti-Patterns

| Smell | Fix |
|---|---|
| Logging every event or tick | Log state transitions; use metrics for volume. |
| `println!` in a hot path | Structured logging with level control. |
| High-cardinality labels | Route/flavor/error-class/stage only. |
| Alert on CPU alone | Alert on user-visible symptoms. |
| Secret or token in a log | Redact at the source; add a test. |
| Trace without outcome | Record status and error class. |

## Exit Criteria

- The question is answerable from the new signals.
- Logs are structured and redacted.
- Metrics are low-cardinality with a documented meaning.
- The alert (if any) has an owner and a runbook.
- Volume/cardinality checked; relevant gates green.

## Boundaries

- `performance-optimization`: uses the signals to tune; this skill adds them.
- `debugging-and-error-recovery`: consumes the signals for one failure.
- `security-hardening`: reviews log redaction and audit requirements.

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|---|---|
| "Log everything and grep later" | Unstructured volume hides the question and explodes cost. |
| "Add metrics after release" | Boundary placement must match the transition; retrofitting invites wrong labels. |
| "This label makes debugging easy" | A high-cardinality label can take down metrics storage. |

## Red Flags

- A secret, token, key, or raw user content in a log.
- High-cardinality metric labels.
- Alerts without an owner, runbook, or threshold.
- A trace without an outcome.
- A dashboard nobody can explain at 3 a.m.

## Verification (evidence)

- The stated question, the chosen signals, and the boundary where each is placed.
- A triggered path showing the signal appears once with the expected fields.
- Cardinality/volume check and the gate/smoke output quoted.
