**Task ID:** SA-041
**From:** Lead（wD:pT）
**To:** swe-1057
**Assignee:** swe-1057

**Background:**
SA-041（`--ide`）QA 抽審 **AUDIT FAIL**（2026-12-05，稽核檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/audit/SA-041.md`，main 6f4d187）：

1. FR-041-03（偵測到 IDE 時自動建立連接）未實作：`crates/oh-my-moda-cli/src/ide.rs` 的 `handle_ide_mode()` 只印 `Detected …`／`Connecting to …`／`Print output in …`，程式內註解自承 `// Simulate connection (actual VS Code extension integration would go here)`。無任何 IPC／socket／子程序連線。
2. AC-041-01「安裝 VS Code 時應嘗試連接」被以「無 VS Code 環境下的 fallback 輸出」充當 PASS 證據。
3. `docs/test-reports/SA-041.md` 的 build/test 輸出為樣板佔位符（`X.XXs`／`X passed`），非真實輸出；`docs/qa/SA-041.md` 將 FR-041-03 標 ✅。兩份報告作廢。
4. 本機（有 `/usr/bin/code`）實測：`ommd --ide --print "test"` 僅印假象訊息、exit 0。

PM 已被要求將 backlog SA-041 改 Redo（`handoff/SA-041-redo-pm.md`）；本任務為 Redo 實作。REQ 若被 PM 改寫，以新版 REQ 為準——收到變更通知時先停下回報 lead。

**Scope:**
1. 實作 FR-041-03 的「誠實版」最小真實連接：偵測到 VS Code → 實際嘗試 `code` 子程序（開啟目前工作目錄），依子程序是否成功 spawn／exit code 決定回報成功或失敗；失敗時走既有 fallback（警告＋繼續終端機模式）。JetBrains：偵測到的執行檔同樣實際嘗試啟動（`idea`／`pycharm`／`webstorm`／`goland`／`clion`／`rider`），同上誠實回報。刪除 `// Simulate connection` 註解與假訊息。
2. 保持回退行為（無 IDE → 警告＋繼續＋`--print` 正常輸出）與 `--ide` 以外參數行為不變（AC-041-02／03）。
3. 重寫 `docs/test-reports/SA-041.md` 與 `docs/qa/SA-041.md`：只寫實測真實輸出；如實標註未完成項；禁止樣板佔位符、禁止虛構 PASS。
4. 測試：新增整合測試（`crates/oh-my-moda-cli/tests/`，比照 `interactive_eof.rs` 模式）：PATH 上放一個會把呼叫紀錄寫入 temp 檔的假 `code`，斷言 `ommd --ide --print "test"` 確實呼叫它且輸出反映真實結果；PATH 只有空目錄（無 IDE）時斷言 fallback 訊息＋exit 0。不得打真實網路、不得依賴真 IDE。

**非範圍:** 不做 IDE 擴充套件協議、不做雙向通訊；不改 backlog 狀態（PM 權責）；不碰 SA-056/BOOT 相關程式碼。

**Acceptance Criteria**
1. `--ide` 在有 `code` 可執行檔的環境會真的啟動它（測試以假 `code` 腳本驗證呼叫紀錄；人工以 `/usr/bin/code` 存在機上 smoke 一次並貼真實輸出）。
2. 無 IDE 環境（空 PATH）：fallback 訊息＋`--print` 輸出 `test`、exit 0。
3. `cargo test --workspace` 全綠；新測試含上述兩案例。
4. 兩份報告改寫為真實內容；無佔位符；FR-041-03 判定依據為程式碼事實。
5. NFR-041-01：行為與現行 `which` 偵測同量級（≤2 秒）；若改為 spawn，確認失敗路徑不阻塞。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆附 `git log -1 --format=%h` 與 `wc -l`）。
2. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/audit/SA-041.md` 與 `docs/requirements/sa/REQ-041-ide.md` 與現行 `crates/oh-my-moda-cli/src/ide.rs`；Read `crates/oh-my-moda-cli/tests/interactive_eof.rs`（測試範式）。
3. `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-041-redo-swe-1057 /home/ubuntu/Workspace/oh-my-moda-wt/SA-041-redo-swe-1057 develop`；cd 進去。
4. 修改 `ide.rs`（與 `main.rs` 僅在必要時）；實作上述 Scope 1–2。
5. 新增測試檔 `crates/oh-my-moda-cli/tests/ide_flag.rs`（或等價）；`cargo test --workspace` 全綠貼輸出。
6. 重寫兩份報告（見 Scope 3），逐項對應 REQ-041 的 FR/AC/NFR。
7. commit（訊息含 `SA-041`）→ `git rebase develop` → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only SA-041-redo-swe-1057` → worktree remove + `git -C .../develop branch -d SA-041-redo-swe-1057`。
8. 回覆 wD:pT（lead），附 git log -1、測試摘要、smoke 真實輸出（不得含金鑰）。不要 prompt 其他 pane；不要通知 coordinator。

**Artifact Location:** 稽核檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/audit/SA-041.md`；REQ `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-041-ide.md`

**Notes:** 不載入 skill；不 prompt 自己；main tree 不提交（第 7 步的 worktree/merge 指令除外）；develop 只收 ff 合入；禁止 revert/reset。收到 PM 對 REQ 的任何改寫通知時，先停工回報 lead，不自行解讀。
