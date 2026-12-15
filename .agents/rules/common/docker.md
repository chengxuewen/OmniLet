# Docker & Network Constraints

> Topic file, loaded on demand (not in opencode.json instructions). Docker, network, and container-specific constraints. Language-specific delivery notes live in rules/<lang>/, not here.

## Volume Mount Performance

- Bind mounts on macOS (osxfs / VirtioFS) are slow for build-heavy trees. If a full workspace bind-mount makes builds crawl, keep build artifacts (`target/`, `node_modules/`) inside a named volume or the container image, and bind-mount only source.
- When the container is recreated, tools installed ad-hoc inside it (`apt install` debuggers, profilers) are lost — install debug tooling in the Dockerfile dev target instead of per-container.

## Dependency Cache Discipline

- Persist the package-manager cache across container rebuilds:
  - Rust: mount a cargo cache volume (`~/.cargo/registry`, `~/.cargo/git`) or use a bake-stage image.
  - JS: volume for `~/.npm` or use npm ci with a layer-cached `node_modules`.
- First full dependency build of a heavy native tree inside Docker can take 15–30 minutes (vs. minutes natively) — cache aggressively, measure against a clean build.

## No Media Plane / No UDP Port Mapping

This repo has no media plane (no WebRTC, no UDP transport): the engine is a CEF webview plus a
local bridge. The UDP-port and ICE/STUN sections that existed in the ported donor rule were
removed rather than carried as dead advice. If a UDP or media transport ever lands, bring the
port-range mapping and NAT-traversal notes back with a decision behind them.

## curl / Proxy Pitfalls (host shell)

- When a shell environment has `http_proxy` set, `curl http://127.0.0.1:<port>` walks into the proxy and times out — use `curl --noproxy "*" http://127.0.0.1:<port>/` for local services.
- Container tcpdump filtering: traffic from the host to a container subnet has its source IP rewritten to the gateway address by NAT — distinguish by source port, not by source IP.

