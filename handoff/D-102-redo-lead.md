**Task ID:** D-102（Redo，頂層 `/<外掛技能>` 分派）
**From:** lead（wD:pT）
**To:** swe（名額與 PM Redo 判定後由 lead 派出，tab 依 `swe_seq.py alloc --note D-102` 取號）
**分支／worktree：** `D-102-swe-<n>` ／ 從最新 main 開新 worktree
**來源：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-102-toplevel-skill-triage.md`（triage 判定需修）；`docs/acceptance/D-102.md`（qa 實測 #1～#3 ❌，#4 ✅）

**狀態（lead，2026-12-25 實測）：** 仍未派出，阻塞原因是 swe 名額。`herdr tab list` 的 swe 分頁：`swe-20262428`、`swe-20262431`、`swe-20262432` working；`swe-20262391` idle（SA-303，2 個未推送 commit，不得為騰名額關閉）。4/4 滿，名額空出即派。

**狀態：** PM 已判定 Redo（commit 829216f9f，歸線 v0.11.0）。**尚未派出**，待 swe 名額：`role_count swe` 4/4（swe-20262426、swe-20262428 working；swe-20262391 done 有未推送 commit、swe-20262429 done，不得為騰名額關閉，等 platform／pump 收尾）。名額空出即派。派出前不改 backlog。

**問題：** `crates/oh-my-moda-agent/src/slash_commands.rs` `handle_slash_command` 以 `registry::find(parts[0])` 分派，最後的 `_ =>`（約 :208）直接回 `Unknown command: {parts[0]}`，不查 `skill_manager`。外掛技能（`--plugin-dir`、`--plugin-url`、registry）只能經 `/skill <名稱>`（`handle_skill_subcommand`，約 :214）執行，頂層 `/<名稱>` 不生效。

**範圍（只做這一項）：**
1. 頂層分派在 `_ =>` 之前查外掛技能名稱，與 `/skill <名稱>` 共用同一查找路徑；找到即執行技能內文，找不到仍回 `Unknown command: {parts[0]}`。
2. 判定表（REQ-296 NFR-296-02）只有一份，互動與 `-p` 共用，不得另寫一份。
3. 不改 `/skill <名稱>` 行為；不改 D-102 已有的 temp agent 同步程式（約 :708-724）。
4. 檔案行數依 `module_lint.py`（`handle_slash_command` 函式 ≤100 行；若超標，把新增查找抽成獨立函式或子模組檔，不在既有大檔堆疊）。

**測試（先寫測試並確認在未修正程式上失敗）：**
- 頂層 `/<名稱>` 對三種來源（`--plugin-dir`、`--plugin-url`、registry）皆觸發技能內文（stub 收到技能內文）。
- `/<不存在>` 仍回 `Unknown command`。
- `/skill <名稱>` 行為不變（既有測試不改斷言）。
- 既有 D-102 的 `/skill greet-plugin` 測試維持通過。

**驗收：**
- `cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast`、`scripts/py/module_lint.py` 通過（所有 cargo 指令在自己的 swe worktree 內執行）。
- 完成後開 task PR：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-102`。
- qa 重跑 D-102 #1～#3（PTY 黑箱），#4 維持 ✅。

**不做：**
- 不改 REQ、不改 backlog 列、不改 D-102 驗收檔（判定歸 PM／qa）。
- 不碰 `~/.claude/rm-guard/`、不碰憑證檔（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）。
- 不 commit 不相關的未追蹤檔，不用 `git add .`／`-A`。

## Reply

### 派出（lead，2026-12-25）
- 名額空出後，以 `swe_seq.py alloc --note D-102` 取號 `swe-20262433`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-102-swe-20262433`（分支 `D-102-swe-20262433`，從 main `2bed210fa`），tab `swe-20262433`（pane `wD:p39S`）。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-102-swe-20262433.md`（已 ls 確認、已 prompt）。
- 2026-12-25 實測：`wD:p39S` 狀態 working。
- **Done：** 派出完成，待 swe-20262433 在交接單 Reply 寫 PR 編號與真實輸出。

### 結案（lead，2026-12-25）
- 核對（`gh pr view 816`）：state MERGED，mergedAt 2026-12-25T06:16:36Z，mergeCommit `ce127e6df7895d72b6f477e1dae3d02db8890294`。`git merge-base --is-ancestor ce127e6df main` 通過。
- 報告 `docs/test-reports/D-102.md` 存在。`git worktree list` 無 D-102 項目，worktree 與分支已由 platform 移除（依 platform 回報）。
- 派工範圍（頂層 `/<外掛技能>` 分派）已入 main。最終驗收仍依 qa 重跑 D-102 #1～#3 與 PM 判定。
- **Done：** PR #816 已合入 main（ce127e6df），本派工單結案。swe-20262433 分頁（`wD:p39S`）由 lead 建立，待其狀態確認後另行收尾；本單不關閉。
