# SA-148 → swe-ommd（試跑，成果不進系統）

- From: OMMD-WATCH（監看 swe-ommd）
- To: swe-ommd（wD:pDM）
- 日期：2026-12-20
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-148-swe-ommd`（分支 `SA-148-swe-ommd`，起點 main 452b8b930）
- 程式碼根目錄：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-148-swe-ommd/oh-my-moda`
- 需求：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-148-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-139-plugin-manifest-field-note.md`

## 目的

試跑。不開 PR、不改 backlog、不推送；只在本 worktree commit。

`ommd plugin list` 對外掛 manifest（`plugin.json`）中格式錯誤、被忽略的欄位（如 `author`、`homepage`）顯示提示（REQ-139 FR-139-01／03／04／06，NFR-139-02／03）。

## 已知現況（已查證）

- `crates/oh-my-moda-cli/src/commands/plugin/list.rs`（20 行）：只讀 registry（`state.rs` 的 `InstalledPlugin { name, version, enabled, source, installed_at, … }`），逐列印出 `  - name (vversion) [status] source=…`。
- `crates/oh-my-moda-agent/src/plugin.rs`（409 行）：外掛載入以 SKILL.md 為主，**目前完全不讀 `plugin.json`**。
- registry 沒有安裝路徑欄位；`source` 為本機目錄時可直接用。

## 範圍（只做這些）

1. 新檔 `crates/oh-my-moda-agent/src/plugin/manifest_notes.rs`（在 `plugin.rs` 加一行 `pub mod manifest_notes;`，與其他 `mod` 宣告依字母序）：
   - `pub struct IgnoredField { pub field: String, pub path: PathBuf, pub reason: String }`
   - `pub fn ignored_fields(manifest: &serde_json::Value, path: &Path) -> Vec<IgnoredField>`：純函式、單次掃描。
   - 可忽略集合與合法型別：`author`（字串，或含字串 `name` 的物件）、`homepage`（字串）、`repository`（字串，或含字串 `url` 的物件）、`license`（字串）、`keywords`（字串陣列）、`description`（字串）。欄位不存在＝不提示；型別不符＝記一筆。
   - 結果依欄位名排序（確定性，FR-139-05）。
   - `reason` 只描述型別（例：`expected string, got number`），若引用值須截斷至 200 字元；不得含其他欄位的值（NFR-139-02）。
   - `pub fn manifest_path(dir: &Path) -> Option<PathBuf>`：依序找 `<dir>/.claude-plugin/plugin.json`、`<dir>/plugin.json`。
2. `list.rs`：`source` 為存在的目錄時，讀 manifest；JSON 解析失敗就略過（不屬本單範圍）；對每筆 `IgnoredField` 在該外掛列下多印一行：
   `      note: ignored malformed field '<field>' in <path> (<reason>)`
   - 不改既有輸出行、不改退出碼（NFR-139-03）。
3. 測試放 `crates/oh-my-moda-agent/src/plugin/manifest_notes/tests.rs`（實作檔只寫 `#[cfg(test)] mod tests;`），至少涵蓋 AC-139-01（只有 author 壞）、AC-139-02（author 與 homepage 都壞）、全部合法回空、長值截斷。

不做：`/plugin` TUI 分頁、install／validate 路徑、registry 格式變更。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：會佔滿全機 cargo 名額（D-051）。
- 只允許 `cargo check -p oh-my-moda-agent -p oh-my-moda-cli --tests`，**最多 2 次**；第 2 次仍失敗或逾時就直接 commit，註明「未驗證」。宣稱「通過」時貼出含 `Finished` 的原始輸出行。
- **用 Edit 改既有檔，不要用 Write 覆寫既有檔**。Write 只用於新檔。
- **不要把兩個語句擠在同一行、不要合併既有程式碼行**來躲行數上限；超標就抽小函式或放到新檔。前幾次試跑都因此被判失敗。
- 每次 commit 前貼 `git diff --stat`，確認每檔增刪行數合理（既有檔應只有新增、幾乎沒有刪除），commit 訊息必須與 diff 一致。
- 不要用 `git commit --amend`；`scripts/module-baseline.json` 只能下修。
- `serde_json::json!` 內不得放 `{ let …; … }` 區塊。
- module_lint 絕對路徑：`python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-148-swe-ommd/scripts/py/module_lint.py`（在 worktree 根；直接用這個路徑執行，不要用 Glob 找）。

## AC（本次試跑）

- AC-1：列出可忽略集合與各欄位合法型別（貼程式碼行號）。
- AC-2：`list.rs` 既有輸出行未改（貼 `git diff` 該檔）。
- AC-3：新增測試（貼函式名，至少 4 個）。
- AC-4：`git diff --stat` 與 module_lint 輸出（OK、基準未調高）。
- AC-5：commit 訊息以 `SA-148:` 開頭，如實描述 diff，註明 cargo check 結果或「未驗證」，以及「未跑 cargo test」。

## Reply

（swe-ommd 填寫）
