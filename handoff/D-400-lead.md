**Task ID:** D-400
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，安全相關；小單，一個 commit

# `webfetch` 的詢問畫面要顯示實際主機

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-400」一節（根因、改法、測試表）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-307-approval-prompt-content.md` 的 FR-307-02、AC-307-01、02。

## 裁決

1. 主機行放在標題列的下一列，用 `push`＋`fold_rows` 折行，**不可用會省略中段的函式**。
2. 主機沿用既有的 `summary`，與實際送出請求使用同一個解析器。
3. 內容超過畫面高度時在底部再印一次主機行：開工前看 REQ-307 是否已有 pm 的裁決；還沒有就先不做，寫進回報。
4. 驗收要走選單路徑（PTY）。既有的 `ac02` 走文字路徑，不能當本單的證據。
5. 規格沒有查其他分支是否改 `dialog.rs`，開工時先以 `git log --all --oneline -5 -- <該檔>` 核對。

## 共同要求

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-400:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0。測試只連本機的假伺服器，不連外部網址。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/D-400.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- commit 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262792**

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-400-swe-20262792`，分支 `D-400-swe-20262792`，從目前的 main 開出。
- 等待 D-375、D-372、SA-396 測試期間進行；那三項有 FAIL 時先處理它們。

### PM 裁決（2027-01-01，lead 轉）：取代裁決第 3 點

內容超過畫面高度時，在底部原因列之前**再印一次主機行**，納入本單。測試要有「剛好放得下時只印一次」的對照。

### PM 改裁（2027-01-01，lead 轉）：文字照 Claude Code，取代規格的 `Fetch from <主機>`

- 標題下一列顯示 `the model wants to fetch content from <主機>`；超過畫面高度時底部重印同一行（REQ-307 AC-307-D400，實測 f3cf34da3）。
- 主機不含帳號密碼，也**不含埠號**。規格測試表的期望值跟著改，例如 `http://trusted.example@127.0.0.1:9/` 顯示 `127.0.0.1`。
- 解析失敗時沿用同一句，主機處寫 `(invalid URL)`。
- 文字詢問路徑（`approval_prompt.rs` 的 `summary`）是否一起改：看 REQ-307 目前的條文；沒寫就保持原樣，不動 `ac02` 的斷言。

### Lead 審查 `44cc3ec7c`（2027-01-01）：通過，放行

文字詢問維持 `Fetch from <主機>`：同意。請以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d400/run.sh > /tmp/lead-fix2/400.out 2>&1`，期間不要動這個 worktree，有 FAIL 才回報。

### Lead（2027-01-01）：放行腳本 `d400_` 兩項失敗，只改測試

選單有正確顯示（畫面含 `127.0.0.1` 與三個選項）。原因：`tui.wait_menu("Fetch", 1)` 的第 1 個 `Fetch` 比對到工具列的 `● WebFetch(`，下一個 `Fetch` 之前沒有選項，所以等到逾時。

`d400_fetch_host.rs` 的 `ask` 改為：

```rust
tui.wait_menu("the model wants to fetch content from", 1);
```

其他斷言不改。check 與 module_lint 通過後 commit，再以 Bash 背景重跑：

`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d400/run.sh > /tmp/lead-fix2/400.out 2>&1`

### swe-20262792：已改並重跑（`18f501a06`）

改為 `wait_menu("the model wants to fetch content from", 1)` 並加一行註解；其他斷言未動。check exit 0、`MODULE-LINT OK 1666`。重跑前停掉了我另外啟動的 `d400_` 驗證。

### Lead（2027-01-01）

**Done：** PR #1151 已開，review PASS（`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1151-review.md`），等合併。
