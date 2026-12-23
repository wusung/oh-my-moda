# D-190 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-190（defect，Low，只影響測試）：`device_code_flow_end_to_end` 偶發失敗。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-190-swe-ommd`（分支 `D-190-swe-ommd`，從 main 1287e6ec1 開，已建好）。

## 原因（OMMD-WATCH 讀碼核對）
下列路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-190-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/` 之下。
- `device_code_flow/tests.rs` 的 `device_code_flow_end_to_end`（144 行）與 `device_code_flow_expired`（177 行）各自以 `set_var("HOME")` 改整個程序的環境變數，沒有共用鎖；`agent/tests.rs` 也會改 HOME。
- `end_to_end` 依 HOME 寫入憑證庫，之後再依 HOME 讀回。兩步之間 HOME 被別的測試換掉，就會讀到不存在的檔案。
- 做法：憑證庫路徑改由測試注入，這兩個測試不再碰 HOME。**正式流程的行為不變。**

## 修正範圍（3 個檔）
1. `auth/mod.rs`：在 `impl AuthManager` 的 `new()` 之後加：
   ```rust
   /// 開啟指定路徑的憑證庫，不遷移舊檔；供測試注入路徑，不必改 `HOME`（D-190）。
   #[cfg(test)]
   pub(crate) fn open_at(path: &Path) -> anyhow::Result<Self> {
       Ok(Self { store: JsonCredentialStore::open(path)? })
   }
   ```
   `Path` 已匯入，`new()` 不動。
2. `device_code_flow.rs`：
   - struct `DeviceCodeFlowHandler` 加欄位（放在 `http` 之後）：
     ```rust
     /// 測試注入的憑證庫路徑；正式流程一律用 `~/.ommd/.credentials.json`（D-190）。
     #[cfg(test)]
     store_path: Option<std::path::PathBuf>,
     ```
   - `new` 改成 `Self { settings, http: Client::new(), #[cfg(test)] store_path: None }`（可分行）。
   - `with_client` 只有測試使用：上方加 `#[cfg(test)]`，參數加第三個 `store_path: std::path::PathBuf`，內容改成 `Self { settings, http, store_path: Some(store_path) }`，並更新說明註解。
   - 新增私有方法，並讓 `store_credential` 用它：
     ```rust
     /// 開啟要寫入的憑證庫。
     fn open_store(&self) -> anyhow::Result<AuthManager> {
         #[cfg(test)]
         if let Some(path) = &self.store_path {
             return AuthManager::open_at(path);
         }
         AuthManager::new()
     }
     ```
     `store_credential` 只把 `AuthManager::new()` 換成 `self.open_store()`，後面的 `.map_err(…)?` 不動。
3. `device_code_flow/tests.rs`：
   - 刪掉兩行 `unsafe { std::env::set_var("HOME", tmp.path()) };`。
   - 三個測試的 `with_client(…)` 都補第三個參數。前兩個在 `let tmp = …` 之後加 `let store_file = tmp.path().join(".ommd").join(".credentials.json");`；第三個測試（`without_idp_uses_simulation`）也先建 `let tmp = tempfile::tempdir().unwrap();` 與同樣的 `store_file`。
   - `end_to_end` 傳 `store_file.clone()`，讀檔改成 `std::fs::read_to_string(&store_file).unwrap()`。其他斷言**都不變**。
   - `expired` 傳 `store_file.clone()`，並在最後加一個斷言：`assert!(!store_file.exists(), "裝置碼過期時不得寫入憑證庫");`。
   - 第 3 行改成 `use oh_my_moda_config::credentials::store_key_from_json;`，因為 `store_path` 不再使用。**其他 `use` 都不要動。**

## Steps
1. Read 上述各段。不需要用待辦清單工具。
2. 依修正範圍改檔，一律用 Edit，不要用 Write 重寫。每次 Edit 的 old_string 只放要改的那幾行，避免連帶刪到相鄰的行（上一個任務就因此多刪了一行 `use`）。
3. commit 前用 Bash 執行下列指令，**把原始輸出貼進 Reply**，不要改寫成結論：
   - `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-190-swe-ommd diff | grep '^[-+]'`（逐行看 `-` 開頭的行，每一行都必須是上面指定要刪或要換的）
   - `grep -rnE 'set_var|store_path|with_client|open_at|open_store' /home/ubuntu/Workspace/oh-my-moda-wt/D-190-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/device_code_flow.rs /home/ubuntu/Workspace/oh-my-moda-wt/D-190-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/device_code_flow/tests.rs`（不得有 `set_var`；`with_client` 在 tests.rs 有 3 處，每處 3 個參數）
   - `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-190-swe-ommd 2>&1 | tail -5`（末行必須是 OK；不要調高基準）
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-190-swe-ommd add oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-190-swe-ommd diff --cached --stat`，確認只有上述 3 個檔，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-190-swe-ommd commit -m "D-190: 裝置碼登入測試改為注入憑證庫路徑，不再改 HOME（試跑）"`。
5. **必做：** 用 Edit 把本檔最後一行的待填標記換成：commit hash、`--stat` 完整輸出、步驟 3 的原始輸出、交接單沒要求但有改的地方、未完成的步驟與原因。不論成功或中途停下都要填。

## 不要做
- 不跑任何 cargo 指令，也不執行 ommd：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不改 `agent/tests.rs` 與其他測試的 HOME 用法；不改正式登入流程的行為與訊息。
- 不 push、不 fetch、不 git stash、不 amend。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不讀不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

commit: 6d58de856 (branch D-190-swe-ommd, from main 1287e6ec1)

--stat:
 oh-my-moda/crates/oh-my-moda-agent/src/auth/mod.rs |  6 ++++++
 .../oh-my-moda-agent/src/device_code_flow.rs       | 23 +++++++++++++++++-----
 .../oh-my-moda-agent/src/device_code_flow/tests.rs | 17 +++++++++-------
 3 files changed, 34 insertions(+), 12 deletions(-)

Step 3 raw output:

1) `git diff | grep '^[-+]'`:

--- a/oh-my-moda/crates/oh-my-moda-agent/src/auth/mod.rs
+++ b/oh-my-moda/crates/oh-my-moda-agent/src/auth/mod.rs
+    /// 開啟指定路徑的憑證庫，不遷移舊檔；供測試注入路徑，不必改 `HOME`（D-190）。
+    #[cfg(test)]
+    pub(crate) fn open_at(path: &Path) -> anyhow::Result<Self> {
+        Ok(Self { store: JsonCredentialStore::open(path)? })
+    }
+
--- a/oh-my-moda/crates/oh-my-moda-agent/src/device_code_flow.rs
+++ b/oh-my-moda/crates/oh-my-moda-agent/src/device_code_flow.rs
+    /// 測試注入的憑證庫路徑；正式流程一律用 `~/.ommd/.credentials.json`（D-190）。
+    #[cfg(test)]
+    store_path: Option<std::path::PathBuf>,
-        Self { settings, http: Client::new() }
+        Self { settings, http: Client::new(), #[cfg(test)] store_path: None }
-    /// 供測試注入 `http` client。
-    pub(crate) fn with_client(settings: Arc<Settings>, http: Client) -> Self {
-        Self { settings, http }
+    /// 供測試注入 `http` client 與憑證庫路徑（D-190）。
+    #[cfg(test)]
+    pub(crate) fn with_client(settings: Arc<Settings>, http: Client, store_path: std::path::PathBuf) -> Self {
+        Self { settings, http, store_path: Some(store_path) }
+    /// 開啟要寫入的憑證庫。
+    fn open_store(&self) -> anyhow::Result<AuthManager> {
+        #[cfg(test)]
+        if let Some(path) = &self.store_path {
+            return AuthManager::open_at(path);
+        }
+        AuthManager::new()
+    }
+
-        let mut mgr = AuthManager::new()
+        let mut mgr = self.open_store()
--- a/oh-my-moda/crates/oh-my-moda-agent/src/device_code_flow/tests.rs
+++ b/oh-my-moda/crates/oh-my-moda-agent/src/device_code_flow/tests.rs
-use oh_my_moda_config::credentials::{store_key_from_json, store_path};
+use oh_my_moda_config::credentials::store_key_from_json;
-    unsafe { std::env::set_var("HOME", tmp.path()) };
+    let store_file = tmp.path().join(".ommd").join(".credentials.json");
-    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new());
+    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new(), store_file.clone());
-    let store = std::fs::read_to_string(store_path().unwrap()).unwrap();
+    let store = std::fs::read_to_string(&store_file).unwrap();
-    unsafe { std::env::set_var("HOME", tmp.path()) };
+    let store_file = tmp.path().join(".ommd").join(".credentials.json");
-    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new());
+    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new(), store_file.clone());
+    assert!(!store_file.exists(), "裝置碼過期時不得寫入憑證庫");
+    let tmp = tempfile::tempdir().unwrap();
+    let store_file = tmp.path().join(".ommd").join(".credentials.json");
-    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new());
+    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new(), store_file.clone());

2) `grep -rnE 'set_var|store_path|with_client|open_at|open_store'` on the two files:

/home/ubuntu/.../device_code_flow.rs:89:    store_path: Option<std::path::PathBuf>,
/home/ubuntu/.../device_code_flow.rs:94:        Self { settings, http: Client::new(), #[cfg(test)] store_path: None }
/home/ubuntu/.../device_code_flow.rs:99:    pub(crate) fn with_client(settings: Arc<Settings>, http: Client, store_path: std::path::PathBuf) -> Self {
/home/ubuntu/.../device_code_flow.rs:100:        Self { settings, http, store_path: Some(store_path) }
/home/ubuntu/.../device_code_flow.rs:221:    fn open_store(&self) -> anyhow::Result<AuthManager> {
/home/ubuntu/.../device_code_flow.rs:223:        if let Some(path) = &self.store_path {
/home/ubuntu/.../device_code_flow.rs:224:            return AuthManager::open_at(path);
/home/ubuntu/.../device_code_flow.rs:234:        let mut mgr = self.open_store()
/home/ubuntu/.../device_code_flow/tests.rs:148:    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new(), store_file.clone());
/home/ubuntu/.../device_code_flow/tests.rs:181:    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new(), store_file.clone());
/home/ubuntu/.../device_code_flow/tests.rs:195:    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new(), store_file.clone());

無 `set_var`；tests.rs 中 `with_client` 有 3 處，每處 3 個參數。

3) `python3 -I .../module_lint.py --repo .../D-190-swe-ommd 2>&1 | tail -5`:

MODULE-LINT OK 784

交接單沒要求但有改的地方：無。
未完成的步驟與原因：無，全部 5 個步驟均已完成。未 push、未 fetch、未 stash、未 amend，依「不要做」區塊保留；編譯檢查留給 OMMD-WATCH 代跑。
