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

### swe-20262788：`b098745bb`，停下等審（2027-01-01）

**新增：** `ui/src/picker.rs`、`picker/{list,screen,keys,text,tests}.rs`；`lib.rs` 加一行；`ui/Cargo.toml` 加 `unicode-width = "0.2"`（寫法同 SA-396；`Cargo.lock` 在 `.gitignore`）。沒有接到任何命令。

**實際輸出：**
- `cargo-limit.sh check -p oh-my-moda-ui -p oh-my-moda-cli --tests`：exit 0，無 error。
- `module_lint.py`：`MODULE-LINT OK 1673`。
- **尚無結果的測試：** `picker` 全部 9 個單元測試（`quick_test.py test oh-my-moda-ui --lib picker` 背景執行中），結果另補。

**設計 §4.2 之外的決定，請審：**
- 多了 `Screen::new`（有私有欄位 `armed`）與 `Screen::expire(now)`：800 ms 過後讓呼叫端收回 `ctrl+c again to close`。B2 要自己定時呼叫。
- `Tabs { labels, active }`、`Key` 的內容由我定。分頁用 `Tab`／`BackTab`，`adjust=false` 時 `←`／`→` 也可切換。
- `keys()` 把 bracketed paste 整段當一個 `Other`，貼上的換行不會選定。
- `keys()` 以「一次讀到的位元組」為單位，序列被拆成兩次讀取時會誤判成 `Esc`；B2 接讀取端時要處理（可沿用 `ESC_WAIT`）。
- `Ctrl+D` 在本元件不作用（條文只列 `Ctrl+C`）。

### Lead 審查 b098745bb（2027-01-01）：通過

- 設計以外的五項決定都接受。`expire` 的定時呼叫，以及序列被拆成兩次讀取的處理，由 B2 接讀取端時負責。
- 放行腳本：`bash /tmp/lead-pr3/restart.sh sa304b1`，以 Bash 背景執行。
- 補：`picker` 單元測試 9 過 0 敗（run 53019180081）。第一次放行腳本停在「推分支失敗」，是與我那次測試共用暫存分支所致，已重跑。

### lead 稽核（2027-01-01）

**Done：** PR #1156 已開（MERGEABLE、檢查無失敗），後續由 PR 審查與合併追蹤。

**合入（2027-01-01）：** `35876a1ea60e`，報告 `docs/test-reports/SA-304-b1.md`。backlog SA-304 維持 In Progress：批 0（`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-304-pr0-lead.md`）仍等 PR #1158 與 #1144。
