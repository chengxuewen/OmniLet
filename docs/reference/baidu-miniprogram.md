# Baidu Smart Program — open-alliance host: search-traffic distribution model reference

> Translation note (2026-12-15): English rendering of the Chinese snapshot written 2026-10-16; facts, numbers and links are as of that snapshot date.
> Snapshot date: 2026-10-16 | Sources: GitHub org `swan-team` (api.github.com measured same-day, per-repo check), smartprogram.baidu.com documentation (cross-checked with model knowledge) | Container core is closed-source; anything marked *UNCERTAIN* must be re-verified before use

## 1. Project profile

**The mini-program runtime (Swan) inside the Baidu App**, launched 2018-07, focused on **direct search-traffic connection** (search-result cards link directly to mini-programs; pages can be indexed by Baidu) and the **open alliance** (from 2018-11 it output the runtime to iQiyi/Baidu Maps/WiFi Master Key and other Baidu-family and alliance hosts, forming the "host App openly embeds the runtime" alliance model — `swan-team/host-app-guide`, the "open host integration doc", is this artifact). Governance is WeChat-style closed, and **open-source investment has effectively ended**: org `swan-team`, all 5 repositories measured same-day — swan-docs (official docs mirror) pushed **2020-04**, host-app-guide pushed **2019-09**, swan-example pushed **2018-12**, specs pushed **2019-11**, awesome-swan pushed 2020-03 — **six years without activity on GitHub**; the ecosystem's center of gravity has fully fallen back to its own doc site and Baidu App client grey release.

## 2. Architecture and principles (parts relevant to OmniLet)

1. **Same dual-thread lineage**: logic layer (Swan core, JS engine chosen per end) separated from render layer (system WebView); syntax is highly isomorphic to WeChat (`swan.*` APIs, view/scroll-view component family, Page/App lifecycles), with an official WeChat migration tool — **the strongest evidence chain for "alliance end ≈ WeChat dialect"**.
2. **Alliance output architecture** (the most valuable part for OmniLet): the Swan runtime is embedded in several host Apps as an SDK (iQiyi/Baidu Maps/WiFi Master Key etc.); **the host can customize the API surface and visual skin** (capability declarations/component openness/API allowlists trimmed per host; host-app-guide records the documentation shape) — this is the **earliest scaled practice of the "sell the container SDK to multiple hosts" model, earlier than FinClip's commercialization**.
3. **Search distribution protocol**: mini-program pages enter Baidu's index through page configuration + structured-data declarations, and search-result cards link directly to mini-programs — a unique design coupling **traffic distribution with the runtime**, absent from WeChat/Alipay.
4. **Render stack**: mainly system-WebView hybrid rendering; no public evidence of an in-house GPU engine.

## 3. Features and capabilities

- **Publishing system**: Baidu Smart Program platform review + grey release; distribution across alliance hosts relies on a protocol rather than a unified review (each host keeps its own admission threshold).
- **Sandbox and permissions**: container-level sandbox + API allowlist trimmed per host — the same mini-program may have different capability surfaces in different alliance hosts (the runtime expression of host customization points).
- **Natural-language/search toolchain**: page index declarations, structured data, mini-program sitemap — an SEO-style toolchain aimed at search engines that others do not have.
- **Toolchain status**: Baidu developer tools (IDE) are closed-source; all official GitHub toolchains have stopped updating (see 1).
- **Niche**: search/long-tail information mini-programs (questionnaires, tools, local services); the developer ecosystem is contracting.

## 4. Pros and cons

**Pros**: alliance-model precedent — the architecture and documentation shape of multi-host container output (capability surfaces trimmed per host) has been validated at scale; the search distribution protocol is a unique traffic model coupled with the runtime; syntax is isomorphic to WeChat, so compiler adaptation cost is low; host customization faces (API allowlist/skin) have ready-made documentation paradigms.

**Cons/shortfalls**: the official open-source surface has fully stopped updating after 2019-2020, and the ecosystem is clearly contracting; the traffic pool depends on the single Baidu App end, and the search-distribution dividend has not translated into developer prosperity; as a compilation target its commercial priority is low — whitepaper §7's comparison table does not list the Baidu end as an independent publishing target; OmniLet's roadmap covers it incidentally under alliance-family convergence.

## 5. Takeaways for OmniLet (mapped to modules)

1. **Architecture precedent for multi-host container output**: the Swan alliance = the earliest scaled practice of "one runtime + API surface/visuals trimmed per host" — OmniLet container SDK's host-customization mechanism (capability declarations/allowlist/skin) can follow this design; host-app-guide's doc structure (capability declarations + component openness + API allowlist) is a ready-made template for host-integration docs (-> container SDK / docs).
2. **Runtime mechanism for host capability trimming**: the same mini-program package has different capability surfaces in different hosts -> OmniLet container's permission-set injection (architecture.md §3 "sandbox creation (permission-set injection)") already covers this shape in design, and Swan is its validated precedent — OmniLet's own container can reuse it directly when output as an SDK to multiple hosts in the future (-> container SDK / sandbox).
3. **"Alliance family" compile convergence**: Baidu-end syntax is highly isomorphic to WeChat's — the compile engine adapts through a dialect difference table (API prefix `swan.*` + a few component differences), validating the "per-end adaptation -> family convergence" saving path (-> compile engine / conditional compilation; complementary to alipay-miniprogram.md §5.3's alliance convergence).
4. **Traffic distribution coupled with the runtime** (contrast value): direct search connection is Baidu's unique "container as traffic entry" design — OmniLet's management console can reference its page-index protocol when building "content distribution/search" value-added capabilities (-> management console, long-term).
5. **Protocolizing signature verification across the alliance**: distribution between alliance hosts relies on a protocol agreement — OmniLet's offline-package signature verification (architecture.md invariant 5, fail-closed) needs an equivalent "inter-host trust protocol" design space in enterprise multi-host scenarios (-> sandbox / offline package, long-term).

## 6. Non-adopted / avoided points

1. **The open-source toolchain shutdown route**: six years without activity on GitHub = chronic loss of ecosystem trust. If OmniLet's compiler/toolchain is open-source, it must receive sustained investment rather than a one-off showcase (-> product positioning).
2. **Single-host dependence**: alliance distribution fluctuates with the Baidu App's commercial focus — OmniLet's own-container route is precisely the antidote to this kind of platform dependence; do not slide back to "depend on a single external host" (-> product positioning).
3. **Priority as a compilation target**: the Baidu end is not listed separately in the stage-2 landing list; cover it incidentally with alliance-family adaptation; do not design a separate conditional-compilation branch for it (-> compile engine / roadmap).

## 7. Sources + snapshot date

- api.github.com measured same-day (2026-10-16): all 5 `swan-team/*` repositories checked per repo for pushed dates (2018-12 ~ 2020-04)
- Alliance host list, search distribution mechanism, host API allowlist mechanism: smartprogram.baidu.com public documentation (cross-checked with model knowledge, not fetched page by page; *UNCERTAIN* items are marked in the text)
- Launch timeline (2018-07) and alliance timeline (2018-11): industry common knowledge, not verified same-day
