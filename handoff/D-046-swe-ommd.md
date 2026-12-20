# D-046 → swe-ommd（試跑第 2 次，成果不進系統）

- From: OMMD-WATCH（監看 swe-ommd）
- To: swe-ommd（wD:pDM）
- 日期：2026-12-20（第 1 次試跑在 rc.8：app.rs 807 行超過 800、async_main 594 行超過基準 485，lint FAIL。舊版交接單見 git 3e850edac。本次在 rc.12 重跑）
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-ommd`（分支 `D-046-swe-ommd`，起點 main 45c9f6fa6）
- 程式碼根目錄：`/home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-ommd/oh-my-moda`

## 目的

試跑。不開 PR、不改 backlog、不推送；只在本 worktree commit。

`--session-id` 指向 task 不符的既有會話時，ommd 會以 exit 2 拒絕；但拒絕**之前** `load_or_create` 已把會話檔的 `runs` 加 1、`last_used_unix` 更新並寫回磁碟。被拒絕的會話因此被當成「最近使用過」，影響 `--continue` 的挑選。要改成：既有會話 task 不符時，**不寫入任何東西**就拒絕。

## 已知現況（已查證）

- `crates/oh-my-moda-cli/src/app.rs`（698 行）：
  - `:129-138` `require_task_match(record)`：task 與 cwd 推導的 task 不符時 `eprintln!` 後 `std::process::exit(2)`。
  - `:214` `async_main` 開始；**`async_main` 列在 `scripts/module-baseline.json` 的函式基準 485 行，一行都不能多**（上次試跑就是加行導致 FAIL）。
  - `:370` `let store = SessionStore::with_default_dir();`
  - `:371` `match store.load_or_create(id)`，`:377` 才呼叫 `require_task_match(&record)`。
- `crates/oh-my-moda-agent/src/cli_session_store.rs`（287 行）：
  - `:87` `SessionStore::new(dir: PathBuf)`、`:91` `with_default_dir()`。
  - `:124` `load_existing(&self, id) -> Result<Option<SessionRecord>, SessionError>`——**只讀不寫**。
  - `:145-159` `load_or_create`：檔案存在時 runs+1、last_used 更新、`atomic_write` 寫回。
- 驗證函式：`validate_task_correspondence(&record.task, &task_from_cwd(cwd))`（見 `require_task_match` 內的用法，先 rg 確認它的 import 路徑）。

## 範圍（只做這些）

1. 在 `app.rs` 的 `require_task_match` 附近新增兩個函式（不在 `async_main` 內）：
   - `fn existing_task_mismatch(store: &SessionStore, id: &Uuid, cwd: &Path) -> Option<String>`：純判斷、不結束程序、不寫檔。用 `store.load_existing(id)`；若有既有紀錄且 `validate_task_correspondence(&record.task, &task_from_cwd(cwd))` 回 `Err(msg)`，回 `Some(msg)`；其餘（無紀錄、讀取錯誤、相符）回 `None`。
   - `fn task_checked_store(id: &Uuid) -> SessionStore`：建 `SessionStore::with_default_dir()`，以目前工作目錄呼叫 `existing_task_mismatch`，`Some(msg)` 時 `eprintln!("Error: {msg}")` 並 `std::process::exit(2)`；否則回傳 store。
2. `async_main` 只改**一行**：`:370` 的 `let store = SessionStore::with_default_dir();` 換成 `let store = task_checked_store(&id);`。`:377` 原本的 `require_task_match(&record);` **保留不動**（新建會話仍靠它檢查）。`async_main` 行數必須不變。
3. 測試：`app.rs` 末尾加 `#[cfg(test)] mod tests;`，新檔 `crates/oh-my-moda-cli/src/app/tests.rs`，用 `tempfile::tempdir()` 與 `SessionStore::new(dir)`：
   - 無既有紀錄 → `existing_task_mismatch` 回 `None`，且目錄下沒有產生任何檔案。
   - 既有紀錄 task 與 cwd task 不符 → 回 `Some(_)`，且紀錄檔內容（runs、last_used_unix）呼叫前後**完全相同**（讀檔比對字串）。
   - 既有紀錄 task 相符 → 回 `None`。
   - 建立「既有紀錄」的方法：先讀 `cli_session_store.rs` 看 `SessionRecord` 欄位與存檔方式（`record_path`、序列化格式），在測試中直接寫 JSON 檔；cwd 用測試自己給的路徑（例如 `/x/oh-my-moda-wt/D-999-swe-1/oh-my-moda` 與 `/x/oh-my-moda-wt/D-998-swe-1/oh-my-moda`），先讀 `task_from_cwd` 確認它從路徑推導 task 的規則，不要猜。

不做：`session_helpers.rs` 的其他 `load_or_create` 路徑、`--resume`／`--continue` 路徑。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）。
- 只允許 `cargo check -p oh-my-moda-cli --tests`，**最多 2 次**，每次等它跑完；逾時就直接 commit，註明「未驗證」。宣稱「通過」時貼出含 `Finished` 的原始輸出行。
- `async_main` 行數不得增加；`app.rs` 不得超過 800 行（貼 module_lint 輸出證明）。
- **呼叫的每個函式都必須已定義**（自己寫的用 rg 確認有 `fn <名稱>`；別處的先 rg 確認簽章與 import 路徑）。
- crate 內單元測試引用本 crate 項目用 `super::`／`crate::`。
- 不要從暫時值借用；先 `let` 存起來。
- **不要刪除或改寫既有測試**；只新增。
- **用 Edit 改既有檔，不要用 Write 覆寫既有檔**。Write 只用於新檔。
- **不要把兩個語句擠在同一行、不要合併既有程式碼行**。
- 每次 commit 前貼 `git diff --stat`；commit 訊息必須與 diff 一致。
- 不要用 `git commit --amend`；`scripts/module-baseline.json` 不得修改。
- module_lint 絕對路徑：`python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-ommd/scripts/py/module_lint.py`（直接執行，不要用 Glob 找）。
- 讀完檔案後**直接開始寫程式**，不要只說「讓我規劃」就結束回合。

## AC（本次試跑）

- AC-1：`git diff` 中 `async_main` 範圍內只有 1 行改動（貼該段 diff）。
- AC-2：貼出 `task_from_cwd` 推導規則（程式碼行號）與測試用的兩個 cwd 各推導出什麼 task。
- AC-3：新增測試函式名（至少 3 個），逐一說明每個斷言為何成立。
- AC-4：`git diff --stat` 與 module_lint 輸出（OK、基準檔未改）。
- AC-5：commit 訊息以 `D-046:` 開頭，如實描述 diff，註明 cargo check 結果或「未驗證」，以及「未跑 cargo test」。

## Reply

（swe-ommd 填寫）
