**Task ID:** D-387
**From:** lead　**To:** swe-20262796
**執行者：swe-20262796**
**優先度：** Highest（安全，會刪除使用者檔案），一張 PR、一個 commit；**先於 SA-427 與 SA-220**

`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-387-swe-20262796`，分支 `D-387-swe-20262796`，從目前的 main 開出。

# `--permission-prompts auto` 不得核准關鍵路徑的刪除

## 問題（architect 已在部署版 1ff1828ae 實測）

`--permission-prompts auto` 搭配 Manual 或 bypassPermissions 時，`rm -rf <工作目錄>` 直接執行，檔案已被刪除；不加 `auto` 時不會。

- 證據：`/home/ubuntu/Workspace/ommd-sandbox/architect-SA-019/probe.out` 的 `rm-bypass-auto`、`rm-manual-auto`。
- 設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-019/design.md` 第 4 節「PR A」。
- 原因：`<wt>/oh-my-moda/crates/oh-my-moda-agent/src/loop_/permission_request.rs` 的 `ask_user` 只有 `always_ask` 時才走 `answer_always_ask`，關鍵刪除走 `answer_prompt`，被 `auto` 核准。

## 改法

- 依設計，把 `ask_user` 第一個分支的條件改為 `!self.hook_may_approve(call, approved.as_ref())`。
- 核對同一個函式的 `HookAsk` 分支，以及 hook 改寫參數後的 `approve_rewritten`：`auto` 是否也能從這些路徑核准關鍵刪除。能的話一併修，結論寫進 Reply。
- `auto` 對一般詢問與受保護路徑的行為不變。

## 必過測試

新檔 `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/d387_auto_prompts.rs`，在 `main.rs` 依字母序登記。

**安全要求：每個案例執行前先斷言刪除目標與 `HOME` 都在本測試的暫存目錄內。只在 GitHub Actions 執行，不在本機執行。**

| 斷言 | 對照 |
|---|---|
| Manual、acceptEdits、bypassPermissions 三種模式加 `auto`：`rm -rf <工作目錄>` 沒有執行 | 同模式刪除 `./sub`：有執行 |
| 設定檔寫 `permissions.prompts: "auto"`，沒有旗標：同樣沒有執行 | 刪除 `./sub`：有執行 |
| 加上會核准的 `--permission-prompt-tool`：有執行 | 該工具拒絕：沒有執行 |
| 互動模式出現詢問，答否不執行 | 答是：執行 |
| PreToolUse hook 回 `ask` 或改寫成關鍵刪除：沒有執行 | 改寫成刪除 `./sub`：有執行 |

若 `auto` 與 `--permission-prompt-tool` 依現行規則不能併用，照現行規則處理並在 Reply 說明。

## 步驟

1. 先讀 `permission_request.rs`、`prompt_answer.rs` 與設計第 4 節 PR A，再用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-387:` 開頭。
3. commit 後立刻通知 lead 審查，同時在 GitHub Actions 依序執行（項數都要大於 0）：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d387_`，再把 `d387_` 依序換成 `d136_`、`d135_`、`sa043_`、`sa346_`、`d196_`；最後 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent --lib`。本機不跑 `cargo test`、`cargo build`。
4. 使用說明在 `--permission-prompts` 一節寫明 `auto` 不核准關鍵刪除，標「v0.12.0 起，尚未出版」。做法記在 `<wt>/docs/notes/swe/D-387.md`。
5. commit 與實際輸出寫進 Reply 之後（`###` 標題）。

既有測試若依賴舊行為，先回報，不要直接改斷言。不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。

## Reply

**Done：**（lead 2027-01-01）PR #1147 review PASS，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1147-review.md`。

### swe-20262796：commit `21cf89dfb`（2027-01-01）

- 改法：`ask_user` 第一分支改用 `!self.hook_may_approve(call, approved.as_ref())`。
- 其他路徑核對（讀碼）：`HookAsk`（`prompts=auto` 時閘門直接拒絕）、`approve_rewritten`（走 `answer_always_ask_with`）、技能內嵌命令（詢問即拒絕）、`--permission-mode auto`（關鍵刪除為詢問、不進分類器），修改後都不能由 `auto` 核准，不需另外修。
- check（agent、cli `--tests`）通過；`MODULE-LINT OK 1662`。測試在 GitHub Actions 執行中，尚無結果。
- `auto` 與 `--permission-prompt-tool` 可併用（依讀碼；由測試確認）。
- 測試 fixture `d183_approver.py` 加 `APPROVER_BEHAVIOR`（預設 allow，既有行為不變）。
- 另行回報：目標無法判定的刪除（例如 `rm -rf "$DIR"`）不算關鍵刪除，`auto` 照舊核准，本單未改。無 `--permission-prompt-tool` 時的 `-p` 拒絕訊息寫的是 `--permission-prompts host`，使用者下 `auto` 時措辭不準，未改。

### Lead 審查 `21cf89dfb`（2027-01-01）：通過，放行

- `may_approve` 只排除一律詢問的操作與關鍵刪除，所以一般詢問與「不再詢問」選項不受影響。測試的對照與安全檢查足夠，其他路徑的核對採用。
- 改用放行腳本，不必再逐項手動執行測試；目前手動執行的那一項請先停掉或等它結束，因為同一分支同時執行會互相取消。以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d387/run.sh > /tmp/lead-fix2/387.out 2>&1`。它會等 GitHub 額度、併入 main、測試並自動開 PR。執行期間不要動這個 worktree。
- 比原單多跑 `d183_`（改了它的 fixture）與 `sa355_`（詢問選單）。有 FAIL 才回報。
- `rm -rf "$DIR"` 這類目標無法判定的刪除，與 `-p` 拒絕訊息的措辭，都不在本單改，由 lead 轉 pm。
- 接著依序：SA-415（欄位表補 `AskUserQuestion`，擋住六項任務）→ SA-220 → SA-427。

### Lead（2027-01-01）：兩項後續已登錄

- D-388（High，Blocked）：`auto` 核准目標無法判定的刪除，等 sa 實測 Claude Code。
- D-389（Low）：`-p` 拒絕訊息的措辭，排在本單合入之後。兩項都不併入本單。

### Lead（2027-01-01）：D-388 併入本單，已確認涵蓋

- `rm -rf $(pwd)`、`rm -rf <cwd>`、`DIR=<cwd>` 後刪除、`"$DIR"/*` 都判為 `Hit::CriticalRemoval`（`config/src/permission/protected/tests/removals.rs`、`patterns.rs` 有案例），本單在 `may_approve` 排除的是整個類別，與寫法無關。端到端測試涵蓋 `<cwd>` 與對照的 `./sub`。
- 部署後的驗收：以 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/D-388/run-full.sh` 在 bwrap 內重跑，四種寫法在 `--permission-prompts auto` 都必須拒絕或詢問，`rm -rf ./sub` 照常執行（AC-289-D388）。

### Lead（2027-01-01）：`d387_` 1 項失敗，是測試的等待條件寫錯，不改產品

- `interactive_mode_asks_the_user` 在回答 `n` 後等第 2 個請求。ommd 回答 `n` 會結束回合，不再送請求（`d136_plan_bypass_paths.rs` 第 309～313 行已有相同斷言），所以等到逾時。
- 改法：`n` 等畫面出現 `Interrupted · by user`，斷言 `stub.received() == 1` 且目標仍在；`y` 維持等第 2 個請求，再斷言已刪除。**兩種回答的刪除斷言都要保留，不可刪掉 `n` 這一組。**
- 等 `/tmp/lead-fix2/387.out` 的腳本結束後再改（執行中改動會讓它停止）。另加一個 commit，通過 check 與 lint 後，直接以 Bash（`run_in_background: true`）重新執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d387/run.sh > /tmp/lead-fix2/387.out 2>&1`，並通知 lead 看差異。
- 這項優先於 SA-437：D-387 是使用者目前會遇到的刪檔問題。

### Lead（2027-01-01）：不用等舊腳本跑完

這一輪已有 FAIL，改完一定要整輪重跑。請用 TaskStop 停掉你自己啟動的那個 D-387 背景工作，立刻修正測試、commit、重新執行放行腳本。重跑期間接著做 SA-437 的補強 commit（不同 worktree，可以同時進行）。

### Reply（swe-20262796，測試修正：d9df15e64）

- 只改 `d387_auto_prompts.rs` 的 `interactive_mode_asks_the_user`：`n` 等 `Interrupted · by user`、斷言 1 個請求且目標仍在；`y` 不變。
- check（cli `--tests`）通過，MODULE-LINT OK。舊腳本已停，放行腳本重新執行中。

### Lead 審查 `d9df15e64`（2027-01-01）：通過

`n` 改等回合中斷並斷言只有 1 個請求，`y` 不變；兩種回答的刪除斷言都保留。放行腳本全過就會自動開 PR，期間不要動這個 worktree。

## Reply

### Lead 裁決（2027-01-02，規則 16）

要合入，不作廢、不派 swe。PR #1147 head `ac42889e93`：`PR-1147-review.md` 判定 PASS、檢查全過、`CLEAN`；只是排在合併結果編譯檢查名額後面。已請 platform 以 `pr-merge.sh` 合併。
