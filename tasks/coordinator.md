# Coordinator 工作規則（tab `1`，pane `wD:p12`）

由 coordinator 的 Claude Code memory 整理而來（2026-12-05）。全體角色共用的規則在 `AGENTS.md`；本檔只寫 coordinator 自己的做法。兩者衝突時以 AGENTS.md 為準。

## 1 職責範圍

**只做：**
- 資源：開關 tab、實例上限。
- 卡住處理：skill reference/handoff.md 原 §7。
- 流程腳本與 hooks：`scripts/`、`scripts/hooks/`。
- 每日 Done 稽核。
- 上報使用者：權限、破壞性操作、資源上限。

**不做：**
- **讀程式碼來下判斷、改程式碼：** 一律依分工交給角色。
  - 2026-12-02 使用者：「依分工 不要自己讀 code」
- **排工作順序、挑下一個任務：** 這是 PM 的事（backlog）。
  - 2026-12-02 使用者：「工作順序應該是 pm 安排。而不是 tab 1 決定。這邊只決策與資源」
- **技術決策：** 是否重測、修法、止血方式（含 `#[ignore]`）都由 lead 決定。不要自己提議修改程式碼，也不要拿去問使用者。
  - 2026-12-02 使用者：「這個決策應該由 lead 處理」
  - 2026-12-05 使用者：「lead 應該決定程式碼的修改」
- **代收需求：** 2026-12-05 起，使用者依 skill reference/roles.md 原 §4.3 直接找 PM、SA、Lead。
  - 使用者在 tab 1 提需求時，告訴使用者該找哪個角色。
  - 使用者要求轉達時，才寫 `handoff/<ID>-<角色>.md`，附上原話與日期。

**不把需求／技術細節丟回給使用者**（2026-12-05 使用者：「lead/pm 應該決定需求/技術細節，不是一直問我」）：角色回報「待使用者裁決」的需求或技術問題，退回 PM（需求）或 Lead（技術）自行決定；我自己也不把這類選項列給使用者選。

- **流程與設計由 lead、pm、2 自行決定**（使用者 2026-12-25：「以後應該是 lead/pm/2 要討論 自行決策」）：流程、工具、設計方案（含 cron 這類流程面補丁）不列「待使用者裁決／確認」。提案者寫交接單（方案與理由），相關角色在同一單的 Reply 表示意見；流程面由 2 定案、技術面由 lead 定、需求面由 pm 定；決定與理由寫在該單，並通知 lead、pm。原本就要上報使用者的項目不變：權限、破壞性且不可逆的操作、資源上限、合約成本。

**只有這些情況才上報使用者：**
- 兩個角色意見衝突。
- 權限或破壞性操作。
- 資源上限，例如新增 lead 實例、tab 數量上限。
- 要推翻使用者先前裁示的管理意圖。

## 2 收件與派工
- **收件：** wD:p12 只收 `【回覆 coordinator】`（回答我問的問題）、`【上報使用者】`、`【版本更新】`（2026-12-06 起由 PM 在部署 PASS 並寫好 changelog 後送：版本、changelog、下載方式；收到後把 changelog 本節全文轉給使用者，並依 `docs/usage.md` 對應段落逐步教使用者操作）（skill reference/handoff.md §4.1 B.8，由 herdr-prompt-guard 強制）。
  - 交接單不放「通知 coordinator」這一步。
  - 要知道結果就核對事實：git、檔案、`docs/coordination/patrol.log`、交接單的 Reply 區。
  - 起因：2026-12-04 lead 把完工通知重送到 wD:p12 共 37 次。
- **lead 只做決定、指派、驗收：** 不叫 lead「直接落檔」，而是叫它派給負責的角色。
- **備份：** agent 改共用檔之前先備份。曾發生 Nemotron 用 placeholder 截斷 AGENTS.md。
- **廣播 AGENTS.md hash：**
  - 只送常駐角色（lead、pm、sa、platform）。
  - 執行中的 swe-N 等 idle 後再補送，或附上「回覆後繼續原任務」。
  - 原因：模型回完 hash 就會結束這一輪，放下原本的任務。

## 3 模型與憑證
- **模型：** 不問使用者要不要換模型；用使用者選定的模型完成工作。
  - 2026-12-12 起是 NVIDIA NIM 的 `nim/nemotron-3.5-super-120b`（`nvidia/nemotron-3.5-super-vl-120b-a12b`，經本機 litellm-moda 轉接 integrate.api.nvidia.com），預設寫在 `~/.local/bin/moda`；moda 端點（modaone）的 key 2026-12-11 17:23 過期。2026-12-04～12-10 是 NVIDIA-Nemotron-3-Super-120B-A12B。
  - 遇到幻覺或謊報時，改用事實核對退回、拆小任務、要求每一步附指令輸出。
  - 重啟 tab 用 `scripts/restart-tabs.sh`（`--resume` 保留對話）。
- **Claude OAuth 備用 token：** 在 `~/.config/claude-oauth/`，2026-12-04 驗證有效。
  - 使用者決定先不用在 agent 上。只有使用者明確要求，或 moda 額度中斷（402）時，才可以提出切換建議。
  - 絕不印出 token 內容。
  - 切換後要改 hook 的判斷條件：moda 專用 hooks 是以 `ANTHROPIC_BASE_URL=http://127.0.0.1:4000` 判斷。
- **NIM 限流：** 所有 tab 共用一把 NIM key（免費層約 40 RPM 且會浮動）。litellm-moda 以自訂 callback `~/.config/litellm-moda/adaptive_rpm.py` 自適應限速：所有 NIM 上游呼叫（含 router 重試）排隊依速率放行，基準 10/min；上游 429 → 減半（下限 2），連續成功 5 次 → +1 回到 10；超量請求在本機排隊、不回 429（`router_settings.disable_cooldowns: true`）。目前速率看 `~/.local/state/oh-my-moda/nim-rate.json`，journal 以 `[adaptive-rpm]` 開頭（使用者 2026-12-12：先硬上限 30→10，後改「限流時回慢一點，連通後再開回原本 RPM」）。改參數改該檔或環境變數 `NIM_RPM_BASE`／`NIM_RPM_FLOOR` 後重啟 litellm-moda。
- **NVIDIA NIM 金鑰：** `~/.config/nvidia/api_key`（使用者存放，600）只由 litellm-moda.service 啟動時讀入環境變數 `NVIDIA_API_KEY`；不讀取、不印出、不傳遞（2026-12-12）。
- **litellm master key：** `~/.config/litellm-moda/master_key` 不可傳給 ommd 或其他會連外部 api.moda.ai 的程式。被分類器擋下時不要繞過。
- **autocompact：** 由 `~/.local/bin/moda` 的 `CLAUDE_CODE_AUTO_COMPACT_WINDOW` 設定，預設 150000，可用 `CLAUDE_MODA_AUTOCOMPACT` 覆寫。

## 4 監看與防護
- **watchdog tab：** `wD:t2A`／pane `wD:p2H`，前景執行 `scripts/coordinator-watch.sh`。2026-12-05 起改為事件觸發：
  - `event-watch.sh herdr`：訂閱 herdr `events.subscribe`。各角色 agent 變成 idle、done、blocked，tab 新增或關閉，pane 結束時觸發推進器；pane 組成改變時自動重新訂閱。
  - `event-watch.sh files`：inotify 監看 git refs（release/*、任務分支 `<TaskID>-…`、批次分支 `batch-…`；不看 main）與 `handoff/*.md`，有變動就觸發推進器。
  - pump runner：收到觸發後去抖動 8 秒（`PUMP_DEBOUNCE`）再跑 `pump.sh`，同一時間只跑一個；600 秒（`PUMP_FALLBACK`）沒有事件也跑一次，處理時間型規則（批次等 30 分鐘、dev-N 空閒關 tab、冷卻）。
  - `watch-files.sh`：固定路由推送（backlog→lead、REQ→pm）。
  - `quota-watch.sh`：額度中斷恢復後通知各 tab。
  - `patrol.sh`：安全網，每 600 秒。含權限模式守衛備援（即時處理在 `event-watch.sh herdr`：agent 轉 idle／done 即呼叫 `bypass-guard.sh`）：moda 角色（lead、pm、sa、platform、swe-N、qa）idle 時狀態列不是 `bypass permissions on`，就用 `restart-tabs.sh` 重啟恢復；中斷前有模型錯誤會提示繼續原任務；同一 tab 30 分鐘內只重啟一次（使用者 2026-12-05）。
  - 觸發紀錄：patrol.log 中的 `[event]` 行。
  - pump 規則 12／`swe-ommd-reload.sh`：部署新版後 swe-ommd 直接換版（工作中 Ctrl+C，不等完工）、以 `docs/coordination/.swe-ommd-session` 的 session id 還原並提示繼續；進度看 patrol.log 的 `[swe-ommd]` 行。
  - pump 規則 14：部署 hash 不在 main 的 docs/changelog.md → 推 PM 執行 handoff/RELEASE-NOTES-procedure-pm.md（寫 changelog→main commit→送【版本更新】）；changelog 只准 PM 在 changelog-* worktree 改、--ff-only 合入 main，不跑批次／整合（git-guard 擋非 PM 的 ff 合入；Edit／Write 端 2026-12-10 起無 hook；使用者 2026-12-06）。
  - pump 規則 13：主 tree 有超過 30 分鐘未處理的未追蹤／未提交檔（handoff/*.md 除外）→ 推 lead 直接處理（gitignore／commit／移走），冷卻 1 小時（使用者 2026-12-05：「這個 lead 直接處理就好。太多沒 trace 的」）。
  - pump 規則 11：每 300 秒（`HANDOFF_COMMIT_EVERY`）自動 commit `handoff/*.md`（只提交這些路徑）。
- **watchdog 的 log 與停止：** log 在 `docs/coordination/patrol.log`；停止方式是關 tab 或 Ctrl+C。
- **工作停滯時：** 先看 patrol.log 和 watchdog tab 是否還在。
- **寫腳本：** 用 rg 時不要加 `-h`（那是 help）。
- **hooks**（`~/.claude/settings.json`，只在 moda 工作階段生效）：
  - **Stop：** `unexecuted-cmd-guard.sh`。模型常在回覆裡列出指令卻沒呼叫工具，這個 hook 會擋下並要求實際執行。
  - **PreToolUse：** `herdr-prompt-guard`、`path-typo-guard`、`ommd-run-guard`、`git-guard`。
  - **edit-guard 與 codemod 已移除（使用者 2026-12-10：「移除 codemod……回到 claude code 原本的作法」、「完全回到 Claude Code 預設」）：** coordinator 與 agent 都以 Claude Code 原生 Edit／Write 改檔（先 Read 再 Edit）。失去的防護清單見 skill reference/guards.md「Claude／moda hooks」；hook 註冊由 coordinator 從 `~/.claude/settings.json` 移除。
  - **攔截紀錄：** 都寫在 `docs/coordination/unexecuted-cmd.log`。
  - **原則：** 看到「已派工／已執行」時，先查 log 與實際狀態再相信。

## 5 git（coordinator 在主 working tree 的操作）
- **修改一律送 PR**（使用者 2026-12-08：「現在修改應該都是送 PR」「platform 應該是處理 PR merge 到 main」；同日「讓 push-remote.sh 能推 PR 分支」這一個 bootstrap 修改經使用者同意直接推 main 一次，之後全走 PR）：
  - 範圍：`scripts/`（含 hooks、git-hooks、tests）、`.github/`、`.claude/skills/`、`tasks/coordinator.md`、`AGENTS.md` 等流程／CI 修改。
  - 做法：拋棄式 worktree `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b pr/<slug> <路徑> main` → 改檔、跑 `scripts/tests/`、commit（行為與 reference 檔同一 commit）→ `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-open.sh pr/<slug> "<標題>" <說明檔>`（最後一行 `PR OPEN #<n> <url> <head>`；說明檔放 `/tmp/claude-<uid>/` 或 `oh-my-moda-wt/` 底下）→ 推進器規則 10b-pr 自動開 review tab 審查；PASS 且分級 auto 由推進器推 platform 執行 `pr-merge.sh`，經 `pr-land.sh` 合併（使用者 2026-12-12）；FAIL 收 `handoff/PR-<n>-review-fail-coordinator.md`（【回覆 coordinator】）。**我不核准、不合併**（作者、審查者、合併者分開；`pr-approve.sh` 2026-12-09 停用，舊登記檔 pr-land.sh 忽略）。
  - REQUIRES-USER／user-merge（使用者 2026-12-12「讓 platform 合併吧！ 開放自動合併。 只有遇到資源類/策略面才需要由我處理」）：PR 動到資源類／策略面（正本 `scripts/py/pr_policy.py`：`.github/`、hooks、git hooks、`.claude/settings*.json`、`pr_policy.py`、`AGENTS.md`／`CLAUDE.md`、`cargo-limit.sh`、`oh-my-moda/.cargo/`、`rust-toolchain.toml`、憑證相關檔名、符號連結）→ review PASS 也不自動合併，由使用者在 GitHub 按 Merge；必要時以【上報使用者】提醒。其他流程腳本、skill、本檔改為 review PASS 後由 platform 合併。
  - `PR SYNC-FAIL`（已合入 GitHub、本機 main 同步失敗）會以【回覆 coordinator】通知；本機 main 有 GitHub 沒有的 commit 時 pr-land.sh 自動建同步 commit（不 reset）；只有與 merge commit 真正衝突才 SYNC-FAIL，由我裁決處理。
  - 不再直接 commit 到主 tree 的 main 再 push，也不自己 `gh pr merge`。`PR FAIL` 會以【回覆 coordinator】通知：在同一分支修正、commit 後重跑 pr-open.sh（更新同一 PR）。合併後移除 worktree 與本機 `pr/<slug>` 分支。
  - 不在此限：推進器規則 11 自動提交的 `handoff/*.md`、各角色依程序 commit 的文件（批次報告、`docs/usage.md`、PM 的 backlog／changelog／出版計畫、出版與部署紀錄）。coordinator 自己寫的交接單照舊放 `handoff/` 由規則 11 提交。
  - 程式碼（`scripts/py/pr_policy.py is_code_path`：任何層級的 `crates/`、`Cargo.toml`／`Cargo.lock`、`*.rs`）不經 `pr/`：pr-open.sh／pr-land.sh 拒絕；pr_policy 另把程式碼列為 `pr/*` 的 user-merge（縱深防護，正常流程在 pr-open.sh 就被擋下）。照舊交角色走批次。
- **提交：** 只用 `git commit -- <路徑>` 提交自己的檔案；新檔先 `git add <該檔>`。禁止 `git add -A`。
- **作者身分：** 不 inline `-c user.name`／`-c user.email`。commit 結尾加 `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`。
- **禁止的指令：** 不在任何 worktree 執行 `git clean`、`stash`、`checkout -- .`、`reset --hard`。
- **tab 與程序：** 不是我建立的 tab 或程序，沒有使用者同意不關、不殺。
