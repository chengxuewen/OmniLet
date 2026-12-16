---
name: skill-router
description: "Analyze user intent and output a recommended skill list. Auto-activates when the user says '怎么做' or '用什么技能', or when intent is ambiguous. Use when the user asks 'what skill should I use', 'how to approach this', or when intent is ambiguous."  # <!-- c1:allow:trigger -->
---

# skill-router — Skill Routing Analysis

> When user intent is vague or several skills compete, analyze and recommend the best skill combination.

## Trigger Conditions

- The user says "怎么做" / "用什么技能" / "帮我选择" (how-to / which skill / help me choose) <!-- c1:allow:trigger -->
- User intent is ambiguous and needs clarifying before recommending
- Multiple skills could apply and a comparative choice is needed

## Analysis Flow

### Step 1: Intent Classification

Read the user message and classify it:

| Class | Keywords | Default recommendation |
|------|--------|---------|
| **Implement** | "添加"/"实现"/"创建"/"修改" | `/think-before-act` + `/test-driven-development`  <!-- c1:allow:trigger --> |
| **Fix** | "修复"/"bug"/"错误"/"不工作" | `/debugging-and-error-recovery`  <!-- c1:allow:trigger --> |
| **Refactor** | "重构"/"优化"/"简化"/"清理" | `/think-before-act` + `/code-simplification`  <!-- c1:allow:trigger --> |
| **Design** | "设计"/"架构"/"方案"/"怎么做" | `/brainstorming` + `/writing-plans`  <!-- c1:allow:trigger --> |
| **Adjudication** | "裁决逐项过"/"一个个来"/"不要一起列出"/"walk the options one by one" | `/adjudication-walkthrough`  <!-- c1:allow:trigger --> |
| **Test** | "测试"/"E2E"/"覆盖率" | `/test-driven-development` + `/browser-testing`  <!-- c1:allow:trigger --> |
| **Docs** | "文档"/"README"/"说明" | `/doc-audit`  <!-- c1:allow:trigger --> |
| **Security** | "安全"/"权限"/"认证" | `/security-hardening`  <!-- c1:allow:trigger --> |
| **Explore** | "调研"/"对比"/"有什么方案" | `/repo-audit` + an `explore` subagent  <!-- c1:allow:trigger --> |
| **Plan-write** | "写计划"/"方案落地"/"怎么实施" | `/writing-plans`  <!-- c1:allow:trigger --> |
| **Plan-execute** | "开工"/"按计划执行"/"一步步来" | `/executing-plans`  <!-- c1:allow:trigger --> |
| **Repo health** | "全仓体检"/"哪里没门禁"/"仓库健康" | `/repo-audit`  <!-- c1:allow:trigger --> |
| **Layer unclear** | spans crates + TS + docs | `/repo-triage` |
| **New skill** | "加技能"/"改技能触发" | `/skill-authoring`  <!-- c1:allow:trigger --> |
| **Rust** | ".rs 改动"/"clippy"/"unsafe" | `/rust-engineering` + `/rust-patterns`  <!-- c1:allow:trigger --> |
| **Ambiguous** | no clear keyword | propose 2-3 possible directions and let the user choose |

### Step 2: Context Check

Before recommending, check the current state:

1. **Which tasks are in_progress?** — if tasks are already running, only recommend skills related to the current task
2. **Which skills did the user recently use?** — avoid re-recommending one just used
3. **Current project phase?** — new feature vs fix vs refactor; each phase gets different recommendations
4. **Tech-stack match?** — ensure the recommended skill fits the current stack (Rust/TS/Docker/Web)

### Step 3: Output the Recommendation

**Single-skill case** (intent clear):
```
Recommendation: /debugging-and-error-recovery
Reason: two consecutive fix commits — systematic root-cause diagnosis is needed first
```

**Multi-skill case** (a combination is needed):
```
Recommended combination:
1. /think-before-act — investigate options first, avoid blind edits
2. /test-driven-development — write tests before implementing
Reason: non-trivial multi-module change that needs test cover
```

**Ambiguous case** (needs clarifying):
```
Intent unclear; possible directions:
1. Implementing a new feature → /think-before-act + /test-driven-development
2. Fixing a bug → /debugging-and-error-recovery
3. Refactoring → /think-before-act
What specifically do you want to do?
```

### Step 4: Execution Suggestion

After the recommendation, if the user confirms, invoke the skill directly:
```
Confirmed: loading the /think-before-act skill...
```

## Relation to context-engineering

- **context-engineering**: passive triggering (auto-recommends when a scenario is detected, via the AGENTS.md directory table)
- **skill-router**: active invocation (deep-analysis recommendation when the user asks "怎么做" or intent is vague) <!-- c1:allow:trigger -->

The two are complementary: context-engineering's routing table handles keyword matching, skill-router handles ambiguous intent and multi-skill combination recommendations.

## When NOT to Recommend

| Scenario | Don't recommend | Reason |
|------|--------|------|
| The user is mid urgent-fix | any skill | don't interrupt; discuss after the fix |
| A 1-line change | /think-before-act | overkill (using a sledgehammer to crack a nut) |
| The user explicitly named a skill | other skills | respect the user's choice |
| The same skill was just recommended | the same skill | anti-harassment |

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "I'll recommend the whole skill set to be safe" | A recommendation list of ten is a non-answer. Name the one to two that fit. |
| "The user named a skill, but I think another fits better" | Respect the explicit choice; mention the alternative in one line, do not override. |
| "Intent is ambiguous, I'll pick one silently" | Ambiguous means say so and offer two or three directions. Silent picking hides the guess. |
| "I'll recommend the same skill I just recommended" | Anti-harassment: check what was just used before repeating. |
| "This is a 1-line change, recommend think-before-act anyway" | Overkill. Name the small change and skip the meta-skill. |

## Red Flags

- A recommendation that names a skill not present in `AGENTS.md` SKILL DIRECTORY.
- Recommending `/think-before-act` for a trivial edit.
- Recommending skills unrelated to an in-progress task.
- A silent pick when the intent was ambiguous.
- The same skill recommended twice in a row with no new reason.

## Verification (evidence)

- Every recommended skill name resolves to a real directory under `.agents/skills/`.
- The output names the intent class that drove the recommendation.
- For an ambiguous case: two or three concrete directions, not a shrug.
- No skill recommended for a trivial change; state why it was skipped.
