---
name: oh-my-moda-workflow
description: oh-my-moda 多 agent 開發工作流（herdr 多 tab：coordinator／lead／architect／pm／sa／swe-N／platform／triage／qa／swe-ommd）的完整操作手冊——需求→backlog→派工→swe worktree→task PR（task_pr.py）→review／CI→main→release 分支候選版 rc→部署→qa 驗收／PM 判定→回歸→正式版→changelog→push，以及各角色職責、交接單寫法、防護 hooks、推進器規則、腳本輸出契約。在 oh-my-moda repo 內處理派工、交接、合併、出版、版號、驗收、backlog、卡住的 agent、或查「為什麼還沒出版」時使用。
---

# oh-my-moda 工作流

**規則正本分工**：產品原則在 `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（只放原則與索引）；流程、角色、交接、出版、防護、自動化的正本是本 skill 的 `reference/*.md`（AGENTS.md 不再重複）。文件與腳本實際行為衝突時以腳本為準；發現衝突回報 coordinator 修正。coordinator 規則在 `tasks/coordinator.md`，歷次事件在 `tasks/evidence-history.md`。

## 先找到自己的角色

| 角色 | pane | 一句話 | 細節 |
|---|---|---|---|
| coordinator | wD:p12 | 資源（tab／實例）、卡住處理、腳本與 hooks；不讀不改程式碼 | [roles](reference/roles.md) |
| lead | wD:pT | 技術決策、backlog Pending 派工、部署後標 Deployed、QA 抽審；不寫交付物 | [roles](reference/roles.md) |
| pm | wD:pW | backlog 唯一登錄者、排序、驗收判定、定版號、寫 changelog | [roles](reference/roles.md)・[release](reference/release.md) |
| sa | wD:p18 | 對標 Claude Code 寫 REQ | [roles](reference/roles.md) |
| architect | wD:p3BK | 跨模組架構與設計審查、方案比較，建議交 lead 決定；固定用 Opus | [roles](reference/roles.md) |
| triage | wD:pF8 | 擋出版／部署的缺陷，決策權同 lead | [roles](reference/roles.md) |
| platform | wD:pZ | task PR 合入後收尾（報告、QA、清理、通知 lead）；批次流程僅回退用 | [lifecycle](reference/lifecycle.md) |
| swe-N | 臨時 | 在自己的 worktree 改 code、本機 cargo check／test 通過後 commit（CI 最終判定），在該 worktree 內以 `task_pr.py open <ID>` 開 task PR 即關 tab | [lifecycle](reference/lifecycle.md) |
| qa | 臨時 | 用已部署的 ommd 在沙盒逐條實測 REQ 驗收條件 | [lifecycle](reference/lifecycle.md) |
| review | 臨時 | 只讀審查 task／fix PR（回退用批次 PR、coordinator 的 pr/* 同）（沒有 Bash），判定寫回 `handoff/PR-<n>-review.md`（PASS 合併；FAIL 逐任務退回） | [roles](reference/roles.md)・[automation](reference/automation.md) |
| swe-ommd | 常駐 | 以 ommd 執行正式任務（開 task PR）；`-swe-ommd` 分支為試跑，成果不進系統 | [roles](reference/roles.md) |

## 整體流程

```mermaid
flowchart LR
  U[使用者] -->|業務/功能| SA -->|REQ| PM
  U -->|合約/時程| PM
  U -->|技術異常| Lead
  PM -->|backlog Pending| Lead -->|worktree＋交接單| SWE[swe-N]
  SWE -->|task_pr.py open：task／fix PR| PG[pr-merge.sh：merge-guard→衝突]
  PG -->|FAIL／衝突：verify-fail| SWE2[新 dev-N 同分支修]
  PG --> RV{review tab 只讀審查}
  RV -->|PASS＋白名單＋CI：推進器背景 gh pr merge／使用者 Merge| M[main]
  RV -->|FAIL 逐任務：verify-fail| SWE2
  RV -->|使用者退回／清單無法採用| PMR[PM 裁決 PR-n-review-fail-pm.md（依 head）]
  M -->|PR-n-done-platform.md| PF[platform 收尾]
  M -->|release.sh：第一次切 rc 即凍結（切點紀錄）<br/>之後 revert＋cherry-pick 本線修正| RC[release/vX.Y.Z → rc.N 部署]
  RC -->|FAIL| TR[triage]
  RC --> QA[qa 實測] --> PMJ[PM 判定 Done/Redo]
  RC --> RG[回歸 regress]
  PMJ & RG -->|每天 cadence 時間後| F[正式版 vX.Y.Z → push]
```

多版號線並行：版號第一次切 rc（寫切點紀錄、建 release 分支）即凍結，不論 rc.1 成不成功（使用者 2026-12-08：有了 rc 表示該版不會再有新需求 commit，應建新的下一版號收 commits）；release 分支只從 main 切一次、之後的 rc（含重試 rc.1）以本線基底（最新 rc，沒有 rc 時＝切點）＋revert（計畫排除、main 已 revert）＋cherry-pick 屬於本線的修正（衝突走 `backport-register.sh`），新功能進下一條開放線（升 MINOR）；舊正式版走 hotfix（升 PATCH）；正式版依序打（[release.md](reference/release.md)）。

狀態：`Pending → In Progress → Deployed → Done`（失敗 `Redo`）。詳見 [reference/lifecycle.md](reference/lifecycle.md)。

## 不能違反的規則

1. **事實優先**：宣稱完成要附 tool 的真實輸出；報告不可盡信，以原始碼、`cargo test`、已部署執行檔實測為準。
2. **真的執行**：寫 `<bash>` 標籤或貼指令文字＝沒執行；改 repo 檔用 Claude Code 原生 Edit／Write（使用者 2026-12-10 移除 codemod 與 edit-guard），Edit 前先 Read，old_string 逐字複製。
3. **交接用檔案**：`handoff/<TaskID>-<slug>.md`（專案根目錄、絕對路徑），prompt 只寫「請執行 <路徑>」；不 prompt 自己。寫法見 [reference/handoff.md](reference/handoff.md)。
4. **swe 只在自己的 worktree**（從 main 開，`<TaskID>-<label>`）；不碰主 tree、不合併、不跑 build/test。完成後在該 worktree 內執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <ID> --title "<摘要>" --body-file -`（不收 `--root`／`--branch`；出版線修正分支 `RELEASE-v*`／`REGRESS-*`／`INTEGRATE-*`／`FIX-*`／`DEVELOP-*` 同樣開 fix PR）。
5. **main 的程式碼只由 task／fix PR 合入（review PASS 後由 platform 執行 `pr-merge.sh` 以 `gh pr merge` merge commit，使用者 2026-12-12；batch-done.sh 只在回退時用）**：merge-guard（fix 另加規則 4）→ 衝突退回 swe → review agent（`review` tab）PASS → 分級（只有資源類／策略面與 next.md／changelog.md 等使用者 Merge，其他自動合併；正本 `scripts/py/pr_policy.py`）→ CI 通過才合併；FAIL 寫 verify-fail 交 swe-fix；使用者退回交 PM 依 head 裁決（`**放行：** <head>`）。agent 不得直接 `gh pr merge`（platform 一律經 `pr-merge.sh`）；release 分支只由 `release.sh` 管理。
6. **backlog 由 PM 登錄與排序**（lead 只在部署後標 Deployed），一律用 Edit 工具改（sed／重導向／python open() 會被擋）；changelog 只由 PM 在 `changelog-*` 分支的 worktree 寫（流程規則，2026-12-10 起無 hook 強制）。
7. **git 禁區**：clean／stash／reset --hard／整目錄還原／碰遠端／改 main 參照／刪改 tag／push；主 tree commit 只提交自己的檔案（`git commit -- <路徑>`）。
8. **產品原則**（對標 Claude Code、需求與技術由 PM／Lead 決定、模型由使用者決定、報告不可盡信、憑證不讀不印不傳）：見 AGENTS.md「產品原則」。
9. **監看用事件觸發＋長間隔 loop 備援**，不得只用短間隔輪詢。

## 常用查詢（唯讀）

| 想知道 | 指令 |
|---|---|
| 為什麼 main 還沒部署 | 版本控管已停用（2026-12-25，release.md 首節）；看 `docs/coordination/deploy-main.log`、`bash scripts/deploy-ommd.sh --status` |
| 目前部署版本 | `bash scripts/deploy-ommd.sh --status` |
| backlog 是否完整 | `bash scripts/backlog-check.sh` |
| 未推送範圍是否乾淨 | `bash scripts/push-preflight.sh` |
| 推進器／事件紀錄 | `tail -50 docs/coordination/patrol.log` |
| tab 與 pane | `herdr tab list --workspace wD`、`herdr pane list --workspace wD` |

## 參考
- [reference/roles.md](reference/roles.md)：各角色職責、輸入輸出、常設程序單、禁止事項
- [reference/lifecycle.md](reference/lifecycle.md)：從需求到 Done 的每一步、狀態、退回路徑
- [reference/release.md](reference/release.md)：版號、release 分支、候選版／正式版、cadence、排除、push
- [reference/handoff.md](reference/handoff.md)：交接單模板、派工寫法、coordinator 收件規則
- [reference/guards.md](reference/guards.md)：Claude hooks 與 git hooks 擋什麼、被擋時怎麼辦
- [reference/automation.md](reference/automation.md)：watchdog 各層、推進器規則表
- [reference/scripts.md](reference/scripts.md)：腳本目錄、用法、最後一行輸出契約
