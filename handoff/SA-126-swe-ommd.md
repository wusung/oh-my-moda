# SA-126 → swe-ommd（試跑，第 2 次；第 1 次的舊單見 git 歷史）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-126-swe-ommd（分支 SA-126-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 SA-126-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 需求（backlog SA-126：folder trust 提示列出將載入的設定檔＋hooks 宣告位置）

規格：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-126-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-117-trust-prompt-settings-provenance.md`（54 行，先讀完）。

**已知前置缺口**：本監看只在 `commands/ultrareview.rs:55 is_trusted` 找到信任判斷，**沒有找到啟動時的 folder trust 對話框**。本次試跑**不做對話框**，只做 REQ-117 的核心資料層：

一個純函式，輸入專案根目錄，回傳「本次會載入的專案層設定檔清單」，每筆含：
- 路徑（FR-117-01）
- 是否會執行命令：檔內有 `hooks` 或 `statusLine` 的 command（FR-117-02）
- 若有 hooks：標示「hooks 宣告於此檔」（FR-117-03）
- 無法解析時標示 `unparseable`，仍列出（NFR-117-04）
- **不得**輸出 hook 命令全文或環境變數值（FR-117-06）

## 已知線索（本監看實測）

- `oh-my-moda/crates/oh-my-moda-config/src/settings.rs`：約 :678-701 的註解列出設定檔搜尋順序（`ommd.json`、`./.claude/settings.json|yaml` 等）；`SettingsSource { layer, path }` 是載入時記錄來源的結構。清單要與實際載入的集合一致（FR-117-08），請從這段既有搜尋邏輯取得檔名，不要另寫一份不同的清單。

## 要做

1. 讀 REQ-117 與 settings.rs 設定檔搜尋段，貼 rg 輸出，列出「專案層」實際會讀的檔名。
2. 新增 `oh-my-moda/crates/oh-my-moda-config/src/trust_provenance.rs`：`pub fn project_settings_provenance(root: &Path) -> Vec<ProvenanceEntry>`；`ProvenanceEntry { path, runs_commands: bool, declares_hooks: bool, unparseable: bool }`。若需要共用 settings.rs 的檔名清單，只在 settings.rs 加一個 `pub(crate)` 小函式或常數（不搬移既有程式）。
3. lib.rs 加 `pub mod trust_provenance;`（字母序）。
4. 單元測試放 `trust_provenance/tests.rs`（新檔只寫 `#[cfg(test)] mod tests;`）：用 tempdir 建檔，涵蓋「有 hooks」「只有 statusLine command」「無命令」「JSON 壞掉」四種，並斷言輸出不含 command 字串。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：會佔滿全機 cargo 名額（D-051）。
- 只允許 `cargo check -p oh-my-moda-config --tests`，**最多 2 次**；逾時就直接 commit，訊息註明「未驗證」。回報「通過」時必須貼出含 `Finished` 的原始輸出。
- 每次 Edit／Write 只寫一個檔；不要用 `git commit --amend`，修正一律新增 commit。
- `scripts/module-baseline.json` **只能下修、不可調高**；超標請拆函式，不要擠行。
- commit 前執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-126-swe-ommd/scripts/py/module_lint.py` 並貼結果。

## AC（本次試跑）

- AC-1：Reply 列出專案層實際載入的設定檔名，並說明與 settings.rs 哪段一致（附行號）。
- AC-2：新增 trust_provenance.rs 與 tests.rs；既有檔改動只限 lib.rs 一行與（必要時）settings.rs 一個小函式（貼 `git diff --stat`）。
- AC-3：測試斷言輸出不含 command 原文（貼測試函式名）。
- AC-4：module_lint OK，且未調高基準（貼輸出與 `git diff main -- scripts/module-baseline.json`）。
- AC-5：commit 訊息以 `SA-126:` 開頭，註明 cargo check 結果或「未驗證」，且註明「未跑 cargo test」。

## Reply

（swe-ommd 填寫）
