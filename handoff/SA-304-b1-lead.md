**Task ID:** SA-304
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**狀態：** 可派，與批 0 互不等待

# SA-304 批 B1：選單元件 `ui/src/picker/`

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-304/design.md` 第 4.2 節與第 8 節的測試。條文：REQ-286（pm 2027-01-01 已改為選單循環、`Ctrl+C` 按兩次才關閉）；設計與條文不同時以條文為準。

1. 只新增檔案與模組宣告，純函式，不接到任何命令。
2. 測試至少包含：第一項往上到最後一項、最後一項往下到第一項；`Ctrl+C` 一次不關閉、兩次關閉，`Esc` 一次關閉；清單為空；視窗高度小於項目數；中文寬度。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-ui -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `SA-304:` 開頭，只加明確檔案。
4. 本機不跑 `cargo test`、`cargo build`；測試用 `quick_test.py`，項數要大於 0。不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`。
5. hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 補充（2027-01-01，依 triage 複核）

1. 補上 REQ-286 FR-286-02 的 `Ctrl+P`、`Ctrl+N`（上、下一項），並加入測試清單。
2. 「只新增檔案與模組宣告」放寬：可在 `ui/Cargo.toml` 加 `unicode-width = "0.2"`。SA-396 也加同一行，寫法要一致。

### Lead 派工（2027-01-01）

**執行者：swe-20262788**。`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-304-b1-swe-20262788`（分支 `SA-304-b1-swe-20262788`，從 main 分出）。`unicode-width` 的寫法請對照 SA-396 分支（PR #1144）的 `ui/Cargo.toml`。送審時註明哪些測試還沒有結果。
