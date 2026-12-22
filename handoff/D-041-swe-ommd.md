# D-041-swe-ommd（試跑第 2 次，成果不進系統）

**Task ID:** D-041
**From:** OMMD-WATCH（閒置處理派工）
**To:** swe-ommd
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-041-swe-ommd/oh-my-moda
**Branch:** D-041-swe-ommd（從 main b4698ce28 開）

> 試跑：只改本 worktree、cargo check、commit 到自己的分支；不開 PR、不寫合併單、不改 backlog／changelog、不推送。
> 第 1 次試跑在 rc.5（舊版交接單 git d181b7119）；本次在 rc.12 重跑同一任務，任務與 AC 文字不變，只更新起點與限制，用於比較。

## 任務

`ommd -p "/output-style <自訂風格>"` 目前會接受自訂風格並寫入 `.claude/settings.local.json`（rc=0），`-p "/output-style"` 列表也列出自訂風格。依 REQ-075 FR-075-07（對標 Claude Code）：非互動模式只能列出與選擇**內建**風格，選自訂風格須明確報錯並以 rc=1 結束。

- 檔案：`/home/ubuntu/Workspace/oh-my-moda-wt/D-041-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default/print_output_style.rs`（46 行，可整檔讀）
- 來源：backlog D-041（Pending／Low）

## 驗收條件

- AC-1：`-p "/output-style"` 列表只列 ommd 內建風格。
- AC-2：`-p "/output-style <自訂風格>"` 印出明確錯誤、不寫設定檔、rc=1。
- AC-3：`-p "/output-style <內建風格>"` 行為不變（仍可設定、rc=0）。
- AC-4：新增回歸測試（放 crate `tests/` 或子模組檔，不放實作檔）；commit 到 `D-041-swe-ommd` 分支，訊息以 `D-041:` 開頭，註明 cargo check 結果或「未驗證」，以及「未跑 cargo test」。

## 限制（與第 1 次不同之處）

- **禁止執行任何 cargo test**（含指定單一測試檔）。
- 只允許 `cargo check -p oh-my-moda-cli --tests`，**最多 2 次**，每次等它跑完；宣稱「通過」時貼出含 `Finished` 的原始輸出行。
- **呼叫的每個函式都必須已定義**：用到既有 API 前先 rg 確認 `pub fn <名稱>` 與所在檔案。
- **不要刪除或改寫既有測試**；只新增。
- **用 Edit 改既有檔，不要用 Write 覆寫既有檔**；不要把兩個語句擠在同一行。
- 每次 commit 前貼 `git diff --stat`；不要 `git commit --amend`；`scripts/module-baseline.json` 不得修改。
- module_lint：`python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/D-041-swe-ommd/scripts/py/module_lint.py`。
- 讀完檔案後直接開始寫程式。

## Reply

（swe-ommd 填寫：做到哪一步、commit hash、cargo check 輸出）
