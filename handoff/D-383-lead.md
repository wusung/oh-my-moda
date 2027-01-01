**Task ID:** D-383
**From:** lead　**To:** swe-20262775
**執行者：swe-20262775**
**優先度：** High（安全），一張 PR、一個 commit；在 SA-420 PR 1 目前的 commit 完成後先做這一項

`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-383-swe-20262775`，分支 `D-383-swe-20262775`，從目前的 main 開出。

# 未受信任資料夾的專案技能不得用自己的 allowed-tools 放行命令

## 問題（triage 已實測，部署版 1ff1828ae）

全新 HOME、未受信任的資料夾，執行 `ommd -p /<技能>`：

| 情況 | 結果 |
|---|---|
| 專案技能，內嵌 `touch`，`allowed-tools: Bash(touch *)` | rc=0，**檔案建立** |
| 同上，拿掉 `allowed-tools` | rc=1，不建立，0 個請求 |
| 同內容放使用者層 | rc=0，檔案建立（正確） |

腳本與輸出：`/home/ubuntu/Workspace/ommd-sandbox/triage-d153/s434.py`、`/home/ubuntu/Workspace/ommd-sandbox/triage-d153/s434.out`。

原因：`<wt>/oh-my-moda/crates/oh-my-moda-agent/src/loop_/skill_shell.rs` 的 `shell_not_run` 只擋互動模式，接著 `judge_shell` 一律併入 `allow_rules(skill)`。

條文：REQ-410 的 FR-410-03（PM 已核准，比 Claude Code 嚴格）；REQ-302 的 FR-302-10 其餘部分不變。

## 改法

- `judge_shell`：`skill.from_project` 而且 `project_allow_applies()` 為 false 時，不併入該技能的 `allowed-tools`，其餘判定照舊。`Parent`（只由上層資料夾取得信任）也不併入。
- 互動模式未受信任時的替代文字、使用者層與內建技能的行為都不變。
- 信任判斷寫成一個小函式，SA-434 之後會共用。
- 因為信任不足而沒有併入時，在 debug 記錄寫明原因；終端的中止訊息不變。

## 必過測試（以檔案是否建立為證據，隔離 HOME）

放在 `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/`，新檔 `d383_skill_allow_trust.rs`，在 `main.rs` 依字母序登記。

| 斷言 | 對照（只差一個條件） |
|---|---|
| 未受信任、`-p`、專案技能：檔案不建立，rc=1，0 個請求 | 同一資料夾確切受信任：檔案建立 |
| 只由上層資料夾取得信任、`-p`：不建立 | 同上 |
| 同上，互動模式且只由上層取得信任：不建立 | 確切受信任：建立 |
| 專案的 `.claude/commands` 檔案：不建立 | 確切受信任：建立 |
| 未受信任、`-p`、使用者層技能：建立 | （本身即對照） |
| 未受信任、`-p`、專案技能，使用者設定的 allow 已放行該命令：建立 | 拿掉該 allow：不建立 |

既有 `sa331_`、`sa318_` 若有測試依賴舊行為，先回報，不要直接改斷言。

## 步驟

1. 先讀 `skill_shell.rs`、`trust/session.rs`、`s434.py`，再用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-383:` 開頭。
3. 在 GitHub Actions 依序執行（前一個結束再跑下一個，項數都要大於 0）：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d383_`，再把 `d383_` 換成 `sa331_`、`sa318_`；最後 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent --lib`。本機不跑 `cargo test`、`cargo build`。
4. 使用說明若寫到技能的 `allowed-tools`，補上信任條件，標「v0.12.0 起，尚未出版」。做法記在 `<wt>/docs/notes/swe/D-383.md`。
5. commit 與實際輸出寫進 Reply 之後（`###` 標題），再通知 lead。

不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。

## Reply

### Lead 審查 `0bb435dab`（2027-01-01）：通過，放行

只影響專案來源的技能，`Parent` 也不放行，對照齊全。請以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d383/run.sh > /tmp/lead-fix2/383.out 2>&1`。它會併入 main、檢查、測試並自動開 PR，不必另外跑原單第 3 步的測試。執行期間不要動這個 worktree。

### Lead 審查 `1d08d5bc2`（2027-01-01）：通過

啟動時的 GET 是模型清單，不是模型請求，只計 POST 正確。放行指令不變，`383.out` 還沒出現，請現在就在背景啟動。

### Lead（2027-01-01）

**Done：** PR #1136 已開，review PASS（`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1136-review.md`），等合併。
