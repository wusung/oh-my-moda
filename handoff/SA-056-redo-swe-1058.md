**Task ID:** SA-056
**From:** Lead（wD:pT）
**To:** swe-1058
**Assignee:** swe-1058

**Background:**
SA-056（`--name`）2026-12-05 驗收 FAIL（docs/acceptance/SA-056.md，commit f5eaa93）。本次 Redo 只修兩項確認的程式缺陷；其餘差距屬 REQ 規格問題，由 PM 修訂（handoff/SA-056-redo-pm.md），不在本任務範圍：

1. **NFR-056-02**：`ommd --name "" --session-id <uuid> --print x` exit 0、store 寫入 `"name": ""`；300 字元名稱原樣持久化，無任何驗證。
2. **FR-056-04／AC-056-04**：`--remote-control [NAME]` 分支（main.rs `async_main` 內 `if let Some(session_name) = args.remote_control.clone()`）完全未讀 `args.name`，雲端／遠端會話命名不受 `--name` 影響。

**Scope（只做這兩項 + 測試 + 報告；不得擴 scope）**

1. **NFR-056-02 驗證**：在程式啟動路徑（`async_main` 入口、任何 session store 讀寫之前）驗證 `args.name`：
   - 空字串或全空白（trim 後為空）→ stderr 印明確錯誤（如 `Error: --name must not be empty`），exit code 2，不寫 store。
   - 長度上限 128 字元（UTF-8 字元數）：超過 → stderr 印錯誤（含實際長度與上限），exit 2，不寫 store。
   - 拒絕，不靜默截斷；錯誤訊息不含任何敏感資訊。
2. **FR-056-04**：`--remote-control` 分支的最終 session 名稱解析改為：
   - `--remote-control` 明確給了 NAME（非 missing-value 預設）→ 用該 NAME（現行行為保留，優先級最高）；
   - 否則若 `args.name` 有值 → 用 `args.name`（**本次修復重點**）；
   - 否則沿用 `remote_control_session_name_prefix` 邏輯；
   - 否則 "default"。
   實作為可單元測試的純函式（例如 `resolve_remote_session_name(remote: Option<&str>, name: Option<&str>, prefix: Option<&str>) -> String`，或等價拆法；注意 `default_missing_value="default"` 目前無法區分「顯式給 default」與「未給」——以 `args.name` 是否存在為 tiebreak 即可，行為差異記錄在報告即可）。
   啟動訊息 `Remote control server listening on ... (session: <NAME>)` 應反映最終名稱。
3. **測試**（比照既有手寫 TcpListener / `env!("CARGO_BIN_EXE_ommd")` 模式，`crates/oh-my-moda-cli/tests/`）：
   - `--name ""` → exit 2、store 無空 name 寫入（用 `OMD_SESSIONS_DIR`+tempdir 隔離）；
   - `--name` 超長（129+ 字元）→ exit 2；128 字元邊界 → 成功；
   - `resolve_remote_session_name` 純函式單元測試（四種組合）；
   - 既有 200 passed/0 failed 不得退化。
4. **報告**：重寫 `docs/test-reports/SA-056.md` 與 `docs/qa/SA-056.md` 為本次實測（原檔為 AgentTool 舊文並已被 c83474a 覆寫；歷史版本在 git，不需還原）。報告如實列舉：已修兩項、REQ 待 PM 修訂項（AC-056-01 字面／AC-056-02 agents 列表／FR-056-03 /resume 依賴 REQ-010）**不在本次範圍**。

**非範圍**
- 不做 `ommd agents`／session 列表子命令；不做 /resume 選擇器；不改 REQ-056；不改 backlog；不碰 BOOT-1 範圍（settings/model/print 路徑）與 SA-047 程式碼。

**Acceptance Criteria**
1. 上述測試全綠，`cargo test --workspace` 全綠（貼真實輸出摘要）。
2. `--name ""` 與超長名稱 exit 2、無 store 寫入；128 字元邊界通過。
3. remote-control 啟動訊息在 `--name X --remote-control`（未給 NAME）時顯示 `session: X`（單元測試 ＋ 若環境允許則一段實測輸出）。
4. 兩份報告改寫完成，無佔位符、無虛構 PASS。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l`）。
2. `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-056-redo-swe-1058 /home/ubuntu/Workspace/oh-my-moda-wt/SA-056-redo-swe-1058 develop`；cd 進去。
3. Read `crates/oh-my-moda-cli/src/main.rs`（`--name` 定義 ~L223、`async_main` remote-control 分支 ~L601–650、`validate_worktree_name` 參考風格）、`crates/oh-my-moda-cli/tests/ide_flag.rs`（測試範式）。
4. 實作 Scope 1–2；新增測試（Scope 3）；`cargo test --workspace` 全綠。
5. 重寫兩份報告（Scope 4）；commit（訊息含 `SA-056`）→ `git rebase develop` → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only SA-056-redo-swe-1058` → `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-056-redo-swe-1058` 與 `develop branch -d SA-056-redo-swe-1058`。
6. 回覆 wD:pT，附 git log -1、測試摘要、兩個缺陷的修復 diff 摘要。不要 prompt 其他 pane；不要通知 coordinator。

**Notes:** 不載入任何 skill；不 prompt 自己；main tree 不提交（第 5 步 worktree 指令除外）；develop 只收 ff 合入；禁止 revert/reset。BOOT-1 由 swe-1056 進行中，互不干擾。
