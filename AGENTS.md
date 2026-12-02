# AGENTS Workflow for oh-my-omda

This document describes the workflow for setting up and running agents across multiple Herdr tabs for different roles, as well as sharing reusable agent skills/scripts in the repository.

## Status

- The `omd` agent is currently **under development** and is **not yet self-hosting**.
- All development of `omd` is being done using the **moda CLI** directly.
- Once `omd` reaches a usable state, specific tabs (e.g., swe, pm) may transition to using `omd` for their tasks.

## Overview

The workflow provisions the following tabs in the current Herdr workspace (`wD`):

| Tab Label | Purpose | pane ID | Default Command |
|-----------|---------|---------|-----------------|
| lead      | Architecture, technical design, non‑functional requirements, risk, design & code quality | `wD:pT` | `moda` |
| lead-2    | 開發線                                    | `wD:p13` | `moda` |
| swe-N     | Software engineering: implementation, unit testing, peer review, defect fixing, documentation. Instances are named swe-1, swe-2, …; the tab label and herdr agent name follow this pattern. Currently swe-1 corresponds to pane `wD:pV`. To add a new swe-N: `herdr tab create --workspace wD --label swe-<N> --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda` then note the returned pane ID and run `herdr pane run <pane_id> \"moda\"`. | `wD:pV` (swe-1) | `moda` |
| pm        | Proposal owner: writing proposals | `wD:pW` | `moda` |
| test-N    | Test engineering: test planning, execution, defect management, verification. Instances are named test-1, test-2, …; the tab label and herdr agent name follow this pattern. Currently test-1 corresponds to pane `wD:pY`. To add a new test-N: `herdr tab create --workspace wD --label test-<N> --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda` then note the returned pane ID and run `herdr pane run <pane_id> \"moda\"`. | `wD:pY` (test-1) | `moda` |
| platform  | Platform / deploy / ops: environment, CI/CD, configuration, version baseline, deployment, rollback, monitoring, backup/restore, incident handling | `wD:pZ` | `moda` |
| qa-N      | Process and Quality Assurance Lead: maintain processes/templates, audit, track non‑conformities, improvement, training needs. Instances are named qa-1, qa-2, …; the tab label and herdr agent name follow this pattern. Currently qa-1 corresponds to pane `wD:p0`. To add a new qa-N: `herdr tab create --workspace wD --label qa-<N> --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda` then note the returned pane ID and run `herdr pane run <pane_id> \"moda\"`. | `wD:p0` (qa-1) | `moda` |
| sa        | 系統分析，持續分析 Claude Code 功能並撰寫需求 | `wD:p18` | `moda` |
| coordinator | Coordination: only interfaces with users, does not read or modify code | `wD:p12` | Claude Code |
| (existing) | Default Claude Code agent (already running) | `wD:pN` | (pre‑existing) |

## Decision Making vs Implementation

- **Lead (Architecture Lead)** is responsible for **decisions**: approving technical designs, standards, tool frameworks, and overall architectural direction.
- **Implementation** is carried out by the respective specialist roles:
  - **SWE** (Software Engineer): implements features, writes unit tests, performs peer review, fixes defects, maintains necessary documentation and change logs.
  - **Test** (Test Engineer): plans and executes testing, manages defects, provides test results, quality risk assessments, and acceptance support.
  - **Platform** (Platform/Deploy/Ops Engineer): maintains environments, CI/CD, configurations, version baselines; executes deployments and rollbacks; handles monitoring, backup/restore, and incident handling.
  - **QA** (Process and Quality Assurance Lead): maintains processes and templates; objectively audits processes and outputs; tracks non‑conformities, improvements, and training needs.

The lead ensures that all implementation adheres to the decided architecture and standards.

## Role Handoff Interfaces

### Multi-Instance Roles (swe / test / qa)
1. swe、test、qa 為多實例角色：swe-1..swe-10、test-1..test-10、qa-1..qa-10，每角色上限 10。tab label 與 herdr agent name 相同。按任務需要建立，不預先開滿；達上限時排隊。pm、platform、sa、coordinator 為單一實例。
2. 一個實例只處理一個 Task ID。完工（交付物已落檔、接收方回覆 Accepted）後，由指派者直接關閉該 tab（`herdr tab close <tab_id>`），不保留閒置實例。
3. test-N 發現缺陷退回原 swe-N；原 swe-N 已關閉時，lead 重新指派新 swe-N，並附原 Task ID 與缺陷報告。qa-N 稽核退回同理。peer review 必須由另一個 swe-N 執行（不得自審）。
建立指令範例：`herdr tab create --workspace wD --label swe-N --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda`，再 `herdr pane run <pane_id> moda`（pane_id 取自 JSON 回應）。

### Git Worktree Isolation（swe / test / qa）
1. swe-N／test-N／qa-N 一律在自己的 git worktree 工作，**不得修改主 working tree**（`/home/ubuntu/Workspace/oh-my-moda`）。主 working tree 只作為 main 的合併點。
2. 開工第一步建立 worktree 與分支（命名：`<TaskID>-<label>`）：
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b <TaskID>-<label> /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label> main
   cd /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label>
   ```
   Received 回覆須附 worktree 路徑與分支名。
3. 所有改動與交付物（程式碼、測試、報告）在該 worktree 內完成並 commit 到自己的分支；完工後由 swe-N **直接送測，不經過 lead**：自行寫 `handoff/<TaskID>-test.md`（From: swe-N、Assignee: test-N，寫明分支名與 commit hash），再 `herdr agent prompt <test-N pane> "請執行 handoff/<TaskID>-test.md"`；同時以一行通知原指派 lead「已送測 test-N」，僅告知、不需等待核准。test-N 以 `git worktree add` 檢出該分支驗證，不在他人 worktree 內操作。
4. **swe → test → qa 連續迴圈，中間不停、不等 lead**：test-N FAIL 直接退回原 swe-N（寫缺陷單＋prompt），PASS 直接寫 `handoff/<TaskID>-qa.md` 送 qa-N；qa-N 不合格直接退回原 swe-N，合格則通知原 swe-N 可 merge。swe-N 修完立即重送 test-N，迴圈直到 test PASS 且 qa PASS；每一棒只以一行告知 lead-2，不等回覆。
   merge 條件：test PASS + qa PASS（不需 lead-2 驗收）。merge 前：先 `git rebase main`（或 merge main）並重跑 `cargo build --workspace` 與 `cargo test --workspace` 通過，再於主 working tree `git merge --ff-only <TaskID>-<label>`。build 或 test 未過不得 merge。
5. merge 後由該實例自行清理空間，再回報 Done：
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label>
   git -C /home/ubuntu/Workspace/oh-my-moda branch -d <TaskID>-<label>
   ```
   Done 回覆附 merge 後的 main hash 與 `git worktree list` 輸出（不得仍含自己的 worktree）。指派者確認後才 `herdr tab close`。
6. 禁止在任何 worktree 執行 `git clean`、`git stash`、`git checkout -- .`、`git reset --hard` 等會丟棄他人或未追蹤檔案的指令。
7. 中斷或關 tab 前未完成的 worktree：§8.3 的「保存半成品」改為保留該分支並 commit WIP，交接單註明分支名供新實例接續。

### Lead instances
1. lead 為多實例角色：lead（即 lead-1，pane `wD:pT`）、lead-2（pane `wD:p13`）、…。新增 lead 實例須經使用者核准。
2. 每個 lead 實例負責一條工作線，各 Task ID 只屬於一個 lead（交接單 From 欄寫明 lead 或 lead-2），不得跨線指派或驗收他線任務：
   - lead：流程／文件線（AGENTS.md、proposal 審查、platform 與 qa 任務、跨線協調）。
   - lead-2：開發線（里程碑 M1 以後的技術決策、swe-N／test-N 的開發任務指派與驗收）。
3. 影響兩條線的架構決策：發起方以 `herdr agent prompt <另一 lead pane>` 通知對方；兩個 lead 意見不一致時，由 coordinator 回報使用者裁決。
4. swe-N／test-N／qa-N 編號全域共用、上限仍為每角色 10；建立前先 `herdr tab list --workspace wD` 確認 label 未被使用。
5. lead 實例為常駐，不適用「完工即關 tab」規則（該規則只適用 swe-N／test-N／qa-N）。
6. 每個 swe-N／test-N／qa-N 實例必須在自己的 git worktree 工作（不得改主 working tree）；開工時建 worktree 與分支（建議 `../wt/<TaskID>-<label>`、branch `<TaskID>-<label>`），完工並經驗收後才 merge 回 main，merge 後由該實例 `git worktree remove` 並刪分支，清理自己的空間再回報 Done。
6. lead-N 自行負責所屬工作線的技術決策（是否重測、驗收與否、修復方式、續做或捨棄、merge 時機），決定後在交接單 Reply 區記錄理由，不往上請示 coordinator 或使用者。只有下列情況才經 coordinator 上報使用者：兩條線 lead 意見不一致、涉及權限或破壞性操作、資源上限（新增 lead 實例、實例數超限）。

### 1. Role Responsibilities, Inputs, Outputs, and DoD

| Role | Responsibilities (Do / Do Not) | Inputs (From Whom) | Outputs (Artifacts) | Definition of Done (DoD) |
|------|--------------------------------|--------------------|---------------------|--------------------------|
| **Lead** | **Do**: Define architecture, technical standards, risk assessment, tool/framework decisions, overall design; only responsible for decisions, decomposition, assignment, acceptance; do not directly produce deliverables (code, documents, tests); all deliverables are assigned via `herdr agent prompt` to the corresponding role.<br>**Do Not**: Write production code, perform detailed testing, manage CI pipelines. | From **PM**: approved proposals, scope, acceptance criteria.<br>From **Coordinator**: clarification of user needs. | Architecture diagrams, design documents, tool framework specs, decision records (Markdown). | Design reviewed and approved by PM; architecture documents stored in repo under `docs/architecture/`; decisions recorded with clear rationale. |
| **SWE** | **Do**: Implement features per design, write unit & integration tests, perform peer review, fix defects, update docs/changelogs.<br>**Do Not**: Set architectural direction, define test strategies (that’s Test), manage releases/deploys (that’s Platform). | From **Lead**: design specs, tool/framework decisions.<br>From **PM**: refined requirements, user stories.<br>From **Test**: defect reports, test feedback. | Source code changes, unit test files, updated documentation, peer review comments, changelog entries. | Code passes all unit/integration tests, peer review approved, documentation updated, changes merged to main branch. |
| **PM** | **Do**: Gather requirements, write proposals, define scope & acceptance criteria, prioritize work.<br>**Do Not**: Design technical solutions, write code, execute tests. | From **Coordinator**: user requests, business goals.<br>From **Lead**: feedback on feasibility, architectural impact. | Proposal documents (Markdown), requirement specs, priority backlog, acceptance criteria. | Proposal approved by Lead and Coordinator; requirements clearly documented and traceable. **Responsible for prioritizing and sorting the backlog.** |
| **Test** | **Do**: Plan test strategy, write test cases, execute testing (manual/automated), track defects, provide test reports, assess quality risks.<br>**Do Not**: Define architecture, implement features, manage CI/CD pipelines. | From **Lead**: design specifics affecting testability.<br>From **SWE**: implementation to test, defect reports from SWE.<br>From **QA**: process guidelines. | Test plans, test cases, test execution logs, defect reports, test summary reports. | All planned tests executed, defects logged and tracked, test report signed off, exit criteria met. |
| **Platform** | **Do**: Provision & maintain environments, CI/CD pipelines, configuration management, version baselines, deployment/rollback, monitoring, backup/restore, incident handling.<br>**Do Not**: Define product features, write application code, design test cases. | From **Lead**: infrastructure/ops requirements (e.g., tool needs).<br>From **SWE**: build artifacts, deployment scripts.<br>From **QA**: environment & process compliance needs. | CI/CD configuration files, environment provisioning scripts, deployment playbooks, monitoring alerts, runbooks, version tags. | Environments stable and versioned, pipelines green, deployments successful, monitoring in place, runbooks documented. |
| **QA** | **Do**: Maintain/QA processes & templates, audit processes & outputs, track non‑conformities, drive improvements, identify training needs.<br>**Do Not**: Execute functional tests (that’s Test), set technical architecture, manage CI/CD. | From **Lead**: process-related design decisions.<br>From **Test**: test results, defect trends.<br>From **Platform**: deployment & ops metrics.<br>From **SWE**: code quality metrics. | Process documents, audit reports, non‑conformance logs, improvement action plans, training matrices. | Audits completed, non‑conformities tracked and resolved, improvement actions assigned, training needs identified. |
| **SA** | **Do**: 分析 Claude Code 功能與 oh-my-moda 差距、撰寫 REQ（功能描述、FR、NFR、可測試驗收條件、來源）。<br>**Do Not**: 寫 code、決定優先順序（PM）、做架構決策（Lead）。 | From **Lead**: 指派批次<br>From **PM**: 澄清需求。 | docs/requirements/sa/README.md 與 REQ-NNN-*.md | DoD：PM 接收並排入 backlog. |
| **Coordinator** | **Do**: Serve as the primary point of contact for the user, clarify requirements, facilitate communication, ensure alignment, relay decisions.<br>**Do Not**: Read or modify code, make technical decisions, perform testing or ops. | From **User**: requests, feedback, clarifications.<br>From **Lead**: decisions, architecture updates.<br>From **PM**: proposal status.<br>From **SWE/Test/Platform/QA**: progress updates, blockers. | Meeting minutes, clarification notes, status updates, decision relay logs. | All stakeholder communications logged, user feedback addressed, blockers escalated appropriately. |

### 2. Handoff Matrix (From → To)

| From → To | Trigger Condition | Delivered Artifact(s) | Acceptor / Validator |
|-----------|-------------------|-----------------------|----------------------|
| PM → Lead | Proposal ready for technical review | Proposal doc, scope, acceptance criteria | Lead reviews and approves or sends back for clarification |
| Lead → swe-N | Architecture/design approved; task assigned to a specific swe-N with clear file/crate ownership | Design spec, tool/framework decisions, architecture diagrams | swe-N acknowledges receipt and begins implementation |
| Lead → SA | 指派分析批次 | 分析批次 | SA acknowledges receipt and begins analysis |
| swe-N → test-N（直接送測，不經過 lead） | Code ready for testing (feature branch) | Source code, unit tests, changelog, build artifacts | test-N creates test plan and starts testing |
| test-N → qa-N（PASS，直接送，不經過 lead） | Test cycle passed | Test execution log, test summary | qa-N audits immediately; FAIL 則 test-N 直接退回 swe-N |
| Lead → PM | Design decision impacting scope | Design decision record, updated architecture | PM updates proposal if needed |
| Platform → swe-N/qa-N | Environment ready for deployment/de verification | Environment provisioning details, CI/CD pipeline status | swe-N validates build; qa-N validates process compliance |
| SA → PM | 需求批次完成 | 更新的 proposal/backlog | PM updates proposal/backlog and replies to Lead |
| qa-N → swe-N（直接，不經過 lead） | Process audit completed | Audit report, non‑conformance log | 不合格：swe-N 修正後重送 test-N；合格：swe-N merge |
| swe-N → Platform | test PASS + qa PASS 且已 merge main | merge 後 main hash、變更摘要 | Platform 排定 deploy 時間並執行 |
| Coordinator ↔ All Roles | Any need for clarification or status update | Clarification request, status update, meeting notes | Respective role responds and updates artifact |
| swe-N → Lead (defect) | Defect found during implementation | Defect report, reproduction steps | Lead assesses impact on design and directs fix |
| test-N → swe-N (defect) | Defect found during testing | Defect test case, logs, reproduction steps | swe-N fixes and returns for retest |
| Platform → Lead (infra issue) | Environment/CI issue affecting build | Incident description, logs, impact assessment | Lead decides on architectural or process mitigation |

### 3. Standard Workflow (with Loops)

0. **SA** 分析 Claude Code 功能寫成 REQ → **PM**
1. **PM** writes proposal → sends to **Lead**.
2. **Lead** reviews design feasibility → either approves design (sends to **SWE**) or sends back to **PM** for clarification.
3. **SWE** implements per design → creates feature branch → writes test handoff and notifies **Test** directly (not via Lead; Lead only informed).
4. **Test** plans & executes testing → if fails, sends defect reports directly to **SWE**; if passes, sends directly to **QA** (not via Lead).
5. **QA** audits process & outputs → if not compliant, returns directly to **SWE**; if compliant, tells **SWE** to merge.
6. **SWE ↔ Test ↔ QA loop runs without stopping** until test PASS and qa PASS; Lead is only informed (one line per hop), never a gate.
7. **SWE** merges (rebase main, build/test pass, ff-only) → hands off to **Platform** with main hash.
8. **Platform** schedules the deploy time → executes deployment → monitors.
9. (removed: Lead final sign-off; Lead only decides design and handles escalations/stuck instances.)
10. **Coordinator** facilitates communication at each step, logs decisions, and relays information between user and roles.

**Return paths:** Any role can send work back to the preceding role when acceptance criteria are not met (e.g., Test → SWE on defect, QA → SWE/Process non‑compliance, Lead → PM on scope mismatch).

### 4. Handoff Mechanism

- **Herdr Commands:** Use `herdr agent prompt <pane_id> "<message>"` to send a targeted message to a role’s pane.
- **Message Template** (Markdown):
  ```
  **Task ID:** <ID>
  **From:** <Role>
  **To:** <Role>
  **Assignee:** <specific swe-N or other role>
  **Background:** <brief context>
  **Scope:** <what is being handed off>
  **Acceptance Criteria:** <measurable conditions>
  **Artifact Location:** <relative path in repo>
  **Notes:** <any additional info>
  ```
- **Rule 5:** Handoff messages are stored as files in `handoff/<TaskID>-<slug>.md`; when assigning work, use `herdr agent prompt <pane> "請執行 handoff/<file>.md"` to point to that file.
- **Artifact Storage Convention:**
  - Design/architecture: `docs/architecture/`
  - Proposals/requirements: `docs/requirements/`
  - SA requirements: `docs/requirements/sa/`
  - Source code: under respective crate/src/
  - Test artifacts: `tests/` and `docs/test-reports/`
  - Platform/CI: `ci/` and `infra/`
  - QA/audit: `docs/qa/`
  - Coordinator logs: `docs/coordination/`
  - Handoff messages: `handoff/`
- **Verification:** Receiver confirms receipt by replying with a short acknowledgment message via the same Herdr mechanism, including the Task ID and status (Received/Needs Clarification/Accepted).

### 5. Escalation Rules

- **Conflicts or blockers** that cannot be resolved at the peer level are escalated to the **Lead** for architectural decisions, or to the **PM** for scope/priority issues.
- **Scope expansion** (new features or changes to requirements) must be approved by the **Lead** (if technical) and **PM** (if business) before implementation proceeds.
- If a role determines that a handoff artifact is insufficient, they must send a **clarification request** back to the sender using the message template, specifying what is missing.

### 6. Pane ID Verification (as of current session)

Run `herdr pane list --workspace wD` to confirm the following pane‑ID → role mapping (used in the tables above):

- **Lead**: `wD:pT` (tab `wD:tQ`)
- **lead-2**: `wD:p13` (tab `wD:tY`)
- **swe-N**: `wD:pV` (swe-1, tab `wD:tR`)
- **PM**: `wD:pW` (tab `wD:tS`)
- **test-N**: `wD:pY` (test-1, tab `wD:tT`)
- **Platform**: `wD:pZ` (tab `wD:tV`)
- **qa-N**: `wD:p0` (qa-1, tab `wD:tW`)
- **Coordinator (user‑facing Claude Code)**: `wD:p12` (tab `wD:tX`)
- **SA**: `wD:p18` (tab `wD:t12`)
- **Existing default Claude Code agent**: `wD:pN` (tab `wD:tK`)
- Additional swe-N, test-N, qa-N instances will have new pane IDs; use `herdr pane list --workspace wD` to discover them.

### 7. Stuck Agent Detection & Recovery

**1. Detection Signals**

| Signal | Check Command | Threshold |
|--------|---------------|-----------|
| Loop | `herdr agent read <pane> --source recent-unwrapped --lines 60` | Same tool call repeated consecutively ≥3 times with no output |
| No progress | Working >10 minutes with no deliverable or no dispatch record | — |
| Overreach | Lead edits file/writes code | — |
| Destructive edit | File contains placeholder text or line count abnormal decrease (diff backup, `wc -l`, `rg 'remains unchanged'`) | — |
| Empty pane | `herdr agent get <pane>` returns `agent_not_found` or agent is null in pane list | — |
| Stuck in dialog | Status `blocked` | — |

**2. Handling Steps (in order)**

a. **Prevention**: Before dispatching a job that modifies shared files, back up the target file (Coordinator responsibility).  
b. **Interrupt**: `herdr agent send-keys <pane> esc`, then `herdr agent wait <pane> --timeout 60000`.  
c. **Check damage**: Diff against backup; if truncated, restore deleted sections from backup.  
d. **Empty pane**: `herdr pane run <pane> moda`, wait until `herdr agent get` shows idle before dispatching.  
e. **Redispatch**: Write the handoff as a file placed at `handoff/<TaskID>-<slug>.md`; prompt only points to that file, and include the full herdr command to be executed verbatim; explicitly state “Do not load any skill”, “Do not edit files yourself” (for Lead).  
f. **Blocked**: First `herdr agent read` to inspect dialog content; do not blindly answer; if involves permissions or destructive operations, ask the user.

**3. Responsibility Division & Escalation**

- Lead, PM, SA (single-instance) stuck: Coordinator detects and handles.  
- swe-N, test-N, qa-N stuck: Lead handles; after two retries still fail, close that tab and dispatch a new instance (attach original Task ID).  
- Single-instance role redispatched twice still fails: Coordinator reports to user, user decides either “change model for that pane” or “Coordinator temporarily acts as dispatch per Lead decision”.  
- All stuck incidents logged to `docs/coordination/incidents.md` (time, pane, signal, handling, result).

### 8. Rule Acknowledgement & No-Takeover
1. 每個角色收到交接單時，第一步必須 Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，並在 Received 回覆中附上 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 的 hash 與 `wc -l AGENTS.md` 行數；未附者視為未讀規範，指派者應退回。
2. AGENTS.md 有變更並 commit 後，coordinator 以 `herdr agent prompt <pane> \"AGENTS.md 已更新至 <hash>，請重新 Read 後回覆 hash\"` 廣播給所有常駐角色（lead、lead-2、pm、platform）及執行中的 swe-N／test-N／qa-N。
3. lead 實例中斷 swe-N／test-N／qa-N 後，不得自行接手修改檔案；必須：(a) 保存半成品 diff 至 `handoff/backup/<TaskID>/`；(b) 關閉該 tab 或退回；(c) 指派新實例（附原 Task ID）。lead 自行編輯程式碼或交付物一律視為 §7 的「越權」訊號。
4. 違規處置：coordinator 偵測到 lead 越權時，送 esc 中斷、保存 diff、回報使用者，由使用者決定還原或保留。

---

### 9. Push Mechanism

Documenting the push mechanism for workflow automation:
- **PM updates backlog** → **prompt lead/lead-2** → **lead assigns/verifies** → **SA self-driven notifies PM** → **PM sorts** → **prompts lead**
- Includes SA self-driven rule: SA works self-driven on Claude Code features, completes REQ implementation, then notifies PM to absorb into backlog

## Shared Agent Skill/Script in Repository

To promote code reuse and consistency across agent development, a shared agent skill or script is maintained in the repository under `oh-my-omda-skills` crate (or `scripts/` directory). This includes:

- A standardized **Tool trait** definition (already in `oh-my-omda-agent/src/tool/mod.rs`).
- Example implementations (e.g., `FsTool`, `BashTool`).
- Documentation on how to create new tools and register them with an agent.
- Guidelines for error handling, async execution, and JSON argument parsing.

### Current Location

- **Tool trait and base**: `crates/oh-my-omda-agent/src/tool/`
- **Example tools**: `FsTool` (file system), `BashTool` (shell commands)
- **Design document**: `TOOL_FRAMEWORK_DESIGN.md` (architectural overview)

### How to Use

1. Depend on `oh-my-omda-agent` in your crate.
2. Implement the `Tool` trait for your new tool (see `FsTool` or `BashTool` as reference).
3. Register the tool with an `Agent` instance via `agent.register_tool(YourTool::new())`.
4. The agent can then invoke your tool via the agentic loop.

### Development Workflow

- **Lead** maintains the core tool framework and ensures design consistency (decision-making).
- **SWE** implements new tools following the framework, writes unit tests, and updates documentation (implementation).
- **Test/QA** validates tool functionality, edge cases, and integrates them into automated test suites (validation).
- **Platform** may integrate tooling into CI/CD pipelines (e.g., linting, doc generation) (ops).
- All changes should be submitted via pull requests and reviewed per the swe role’s peer review process.

## Notes

- The `omd` binary must be built (`cargo build --workspace`) before running.
- Ensure the moda model endpoint and API key are configured via `~/.claude/settings.json` or environment variables for omd to work.
- Currently all tabs use `moda` CLI for consistency during development.
- The lead tab focuses on architectural decisions and task assignment.
- The swe tab handles implementation, testing, and code reviews.
- The pm tab handles proposal writing.
- The test tab handles test planning, execution, and defect management.
- The platform tab handles environment, CI/CD, deployment, and operations.
- The qa tab handles process audits, quality gates, and improvement initiatives.
- Existing Claude Code agent in tab `wD:tK` remains available for general interaction.

## Example Session

```bash
# 1. Verify Herdr
test "${HERDR_ENV:-}" = 1

# 2. Create tabs (if needed)
herdr tab create --workspace wD --label lead --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda
herdr tab create --workspace wD --label swe  --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda
herdr tab create --workspace wD --label pm   --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda
herdr tab create --workspace wD --label test --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda
herdr tab create --workspace wD --label platform --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda
herdr tab create --workspace wD --label qa   --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-omda

# 3. Rename tabs (optional; adjust IDs as needed)
herdr tab rename wD:tQ lead   # replace wD:tQ with actual tab ID from create response
herdr tab rename wD:tR swe
herdr tab rename wD:tS pm
herdr tab rename wD:tT test
herdr tab rename wD:tV platform
herdr tab rename wD:tW qa

# 4. Get pane IDs
herdr pane list --workspace wD   # look for pane_id under each tab

# 5. Start moda in each tab
herdr pane run wD:pT "moda"
herdr pane run wD:pV "moda"
herdr pane run wD:pW "moda"
herdr pane run wD:pY "moda"
herdr pane run wD:pZ "moda"
herdr pane run wD:p0 "moda"

# 6. (Optional) Split panes for monitoring
herdr pane split --current --direction down --cwd "$PWD" --no-focus
```

This workflow enables parallel work across roles — each swe-N/test-N/qa-N in its own git worktree, merged to main only after acceptance — with coordination via Herdr.
