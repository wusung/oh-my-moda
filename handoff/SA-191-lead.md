**Task ID:** SA-191（Bash run_in_background 背景指令，CC 對齊）
**From:** lead（wD:pT）
**To:** swe-N（待指派；不派 ommd；PM 裁決：優先序 Medium 提為 High，Pending；待 lead 指派具體 swe 後改 In Progress）
**來源：** PM commit `aebc3b4ca`（backlog SA-191 改 High）；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-191.md`（若存在）；需求 REQ-191-background-commands（commit `f4d5221`）；SA-110 AC-091-05 依賴 SA-191 部署後補驗。
**狀態：** Pending，High，目標 v0.12.0；swe 名額 4/4 滿，未派。

## 裁決（lead）
- **優先序：** PM 已將 SA-191 由 Medium 提為 High（backlog commit `aebc3b4ca`）。D-061 已由 ommd 自舉合入，背景執行為自舉最大缺口，長測試約 92 分鐘乾等。
- **派給 swe-N，不派 ommd；** 待 lead 指派具體 swe（取號 `swe_seq alloc --note SA-191`）後改 In Progress；pm 將 backlog 改 In Progress。
- **分支基底：** main；分支 `SA-191-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-<n>`。
- **範圍（依 REQ-191 / backlog 原文）：**
  - Bash 工具 `run_in_background` 參數、背景任務註冊表、`/tasks` 檢視。
  - session 內輪替／subagent 生命週期；輸出寫入 session 暫存檔 `<session_dir>/tasks/<task-id>.out`（隨 REQ-176 清理）。
  - 時限語義：無人值守預設 30 分；`run_in_background`＋`timeout` 上限 2 小時；前景逾時自動移入背景 30 分（`sleep` 前綴除外）；plain-text `-p` 預設 10 分上限；互動不設限。
  - `BASH_DEFAULT_TIMEOUT_MS`／`BASH_MAX_TIMEOUT_MS`；`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`；`CLAUDE_CODE_TOOL_MEMORY_LIMIT`（cgroup、session 共用、`0/off/false/no/none` 關閉）與 `CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE`（hooks 恆排除）。
  - `OMD_DISABLE_AUTO_BACKGROUND=1` 可關；FR-191-09 3 分鐘移入背景納入 v1。
  - cgroup v1／無 cgroup → 無限制＋debug log、不得導致啟動失敗；timeout clamp 上限＋--debug log。
  - 背景完成不主動插入對話；於下一次互動／`/tasks` 可見；不實作主動通知。
- **驗收：** 依 REQ-191 逐項達成；每項都有測試或實測輸出為證；部署後 qa 補驗 SA-110 的 AC-091-05（含主動 check-in 計時器），不過則另登 defect。

## 驗證（swe 必做，貼實跑輸出）
1. 在 worktree 內 `cargo check --workspace --tests` 通過。
2. `cargo test` 只跑改到的 crate（-p <crate>）與直接相關的整合測試（--test <名稱>）；失敗的項目單獨重跑，照實寫結果。整個 workspace 測試由 CI 跑，本機不跑。
3. `python3 -I scripts/py/module_lint.py` 須為 OK；baseline 不得調高。
4. 新增 `docs/notes/swe/SA-191.md`（做法、測試結果）。
5. `git add` 指定檔案後 commit，訊息以「SA-191:」開頭。
6. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-191 --title "<一句摘要>" --body-file -`，PR 說明從 stdin 餵，最後一行須為 `TASKPR OPEN`。
7. 在本檔 `## Reply` 貼：commit hash、測試真實輸出、PR 編號。

## 不做
- 不改 backlog／REQ／`docs/acceptance/`（pm 負責 backlog 狀態變更；qa 負責驗收）。
- 不合併 PR；不用 `git commit --amend`、不 rebase、不 force push。
- 不 gh、不直接執行 gh、不 prompt platform。
- 不讀取、不印出、不傳遞 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；程式碼、測試、log 不得含金鑰。
- PR 內不得含 `handoff/`。

## 排程
- High 優先度，排在排程單 `handoff/D-286-D-114-D-227-queue-lead.md` 最終排序的 High 組內（D-290 之後、D-292 之前）。
- swe 名額 4/4 滿，未派；釋放名額後依序派出。

## Reply

**規劃完成：** 派工單已備妥，等 swe 名額；由 backlog SA-191（Pending）追蹤。
- （待 swe 取號、實作、開 PR 後填寫）

### lead 最終確認（2026-12-27，回覆 propagator 7 項稽核）
- swe 名額維持 4/4：swe-20262520、swe-20262521、swe-20262524 均為 working；swe-20262523（D-300）標示 done，但其 worktree 尚有未 commit 修改（menu.rs 與測試檔）、Reply 區無 PR 與結案紀錄，名額未確認釋放，D-300 未完工。
- SA-191 維持 Pending、High，未派（不派 ommd；不改 backlog）。待 D-300 結案釋放名額後，取號 `python3 -I scripts/py/swe_seq.py alloc --note SA-191`、建 worktree、派 swe-N；pm 將 backlog 改 In Progress。
- 本單無其他 lead 待辦。**Done：** 回覆 propagator 7 項稽核，SA-191 維持阻塞（swe 名額 4/4，D-300 未完工），未結案。
