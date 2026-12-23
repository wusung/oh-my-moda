# D-097 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-097（defect，Low）：MCP 事件的開關改用環境變數 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1`，舊設定鍵 `mcpEventSubscriptions` 降為棄用別名（REQ-261 FR-261-02；驗收 AC-261-01）。
**不在本單：** `McpEvents` 工具、取消自動訂閱、`-p` 不提供工具（屬 D-098）。開啟後的行為維持現狀。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-097-swe-ommd`（分支 `D-097-swe-ommd`，從 main b9fd33bb0 開，已建好）。

## 需求
依下列順序決定是否開啟，前一項有設定就不看後面：
1. 行程環境變數 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS`。
2. settings 檔 `env` 區塊的同名變數，只看 managed、custom、user 三層（managed 最優先，其餘依既有順序取第一個有設定的）。**project 與 local 層一律忽略。**
3. 舊鍵 `mcpEventSubscriptions`：層級規則沿用現有的 `enabled_from_layers`。結果為 `true` 時開啟，並在 stderr 印一次棄用警告。

第 1、2 項的值：空字串或只有空白視為未設定；去除前後空白後等於 `1` 才開啟；其他值（例 `0`、`true`）視為有設定但關閉，**不再讀舊鍵**。`env` 內的值不是字串時視為未設定。

## 背景（OMMD-WATCH 以 main b9fd33bb0 讀碼核對）
- `oh-my-moda/crates/oh-my-moda-config/src/mcp_events.rs`：`SETTING_KEY`、純函式 `enabled_from_layers(&[(String, Value)])`、`enabled()`（自己讀各層檔案，managed 放在清單最後）。
- 唯一呼叫端是 `oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp_events.rs` 的 `session_sink()`，不用改它的程式碼，只改註解。
- 層級過濾的先例：`oh-my-moda/crates/oh-my-moda-config/src/settings/classifier_model.rs`（同樣只採 managed／custom／user 的 `env`）。照它的寫法，但不要改它。
- 一次性警告的先例：`oh-my-moda/crates/oh-my-moda-config/src/managed_path.rs` 的 `IGNORED_ENV_WARNED`（`AtomicBool` 加 `swap`）。

## 修正範圍（5 個檔）
1. `oh-my-moda/crates/oh-my-moda-config/src/mcp_events.rs`：
   - 加常數 `ENABLE_ENV`（值為 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS`）。
   - 加純函式，輸入為行程環境值 `Option<&str>` 與 layers，輸出能分辨三種結果：關閉、由變數開啟、由舊鍵開啟（用一個小 enum）。內部第 3 步呼叫既有的 `enabled_from_layers`；該函式本身不改。
   - `enabled()` 改為讀 `std::env::var(ENABLE_ENV).ok()` 後呼叫上述純函式；結果為「由舊鍵開啟」時，以 `AtomicBool` 保證整個行程只印一次：`warning: settings key "mcpEventSubscriptions" is deprecated and will be removed in v0.11.0; set CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1 instead`。字串中的兩個名稱用常數帶入。
   - 改寫檔頭註解，說明新的順序與「專案層忽略」。
2. `oh-my-moda/crates/oh-my-moda-config/src/mcp_events/tests.rs`：既有三個測試不動；新增測試都呼叫純函式，**不得用 `std::env::set_var`**。至少涵蓋：
   - 行程環境 `1` 開啟；`0`、`true` 關閉，即使舊鍵為 `true`；空字串時改看後面的設定。
   - `env` 只寫在 `project` 或 `local` 層：關閉；寫在 `user`、`custom`、`managed` 層：開啟。
   - managed 的 `env` 為 `0`、user 的 `env` 為 `1`：關閉。
   - project 層 `env` 為 `0`、user 層舊鍵為 `true`：由舊鍵開啟（專案層的變數不算有設定）。
   - 只有舊鍵 `true`：由舊鍵開啟；全部未設：關閉。
3. `oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp_events.rs`：檔頭註解中的 `mcpEventSubscriptions` 改為新的環境變數名。
4. `oh-my-moda/crates/oh-my-moda-cli/src/args.rs:251`：`--mcp-config` 說明中「enable with …」改為 `enable with CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1`，不再提舊鍵。該行其他文字不動。
5. `docs/usage.md`（worktree 根目錄下）約 2048～2057 行「MCP 事件訂閱」一節：開啟方式改寫為環境變數，並說明可寫在使用者層或 managed 層 settings 的 `env`、專案層與本機層會被忽略、舊鍵已棄用並於 v0.11.0 移除、同時存在時以變數為準。同節其他條目不動。

## Steps
1. Read 上述 5 個檔的相關段落與兩個先例檔。
2. 依修正範圍改檔。
3. commit 前逐項自查，每項寫出檔名與行號：每個用到的名稱都已 import；enum 的每個分支都有處理；`&str`／`String`／`Option` 的轉換正確；沒有未使用的函式或 import；對照純函式逐一手算每個新測試的預期值。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-097-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-097-swe-ommd add oh-my-moda/crates docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-097-swe-ommd commit -m "D-097: MCP 事件開關改用環境變數（試跑）"`，再用 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-097-swe-ommd show --stat HEAD` 確認只有上述 5 個檔。
6. 用 Edit 把本檔最後一行的待填標記換成：commit hash、lint 末行、Step 3 自查與手算結果、未完成的步驟與原因。**不論成功或中途停下都要填。**

## 不要做
- 不跑任何 cargo 指令：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不改 `tests/acceptance/`、`docs/acceptance/`、REQ 文件。
- 不 push、不 fetch、不 git stash、不 amend、不搬移既有檔案。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

REPLY-DONE-D097：commit 325c9245203ce5e3464f755441e7927c15e010a3；lint 末行 "MODULE-LINT OK 664"；Step 3 自查：各檔名稱皆已 import、EnabledSource 三分支（Off/Env/LegacyKey）皆有對應分支、&str/String/Option 轉換正確（env.as_deref() 傳入 enabled_source、ENABLE_ENV const 與 String 層比對）、無未使用函式或 import；手算結果：8 個新測試皆符合預期（env 1→Env；0/true→Off；空白→落入 layers；project/local env 忽略；managed env 0 優先 user env 1→Off；project 0 與 user legacy true→LegacyKey；only legacy true→LegacyKey；全部未設→Off）。未完成步驟：無（試跑，故不 push、不開 PR、不改 backlog/changelog、不通知 lead/platform）。
