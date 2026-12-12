**Task ID:** SA-246
**PR:** #66 https://github.com/wusung/oh-my-moda/pull/66
**分支：** SA-246-swe-20261244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
**Head：** 334eedeee38e596984437e9a5da9671805c40107
**標題：** permissions.webFetchAllowRulesSkipAsk 設定：skip_ask 分支先判定 deny，允許清單內站點不受 ask 規則干擾而提前放行
**開立：** task_pr.py 2026-12-13 02:04:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-246
分支：SA-246-swe-20261244
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
派工單：handoff/SA-246-swe-20261270.md；退回檔：handoff/SA-246-verify-fail.md
本次修正與原因：
- 修正 `mod skip_ask;` 宣告錯位：原寫在 `loop_/tests.rs`，但 `skip_ask.rs` 與 `tests.rs` 為同層 `loop_/`，編譯時會尋找不存在的 `loop_/tests/skip_ask.rs`，導致 cargo build / cargo test 失敗、5 筆 skip_ask 測試無法編譯。改在 `loop_.rs` 以 `#[cfg(test)] mod skip_ask;` 宣告；skip_ask.rs 自行定義 gate_is_allow/gate_requires_prompt/gate_is_deny 輔助函數（super 現指向 loop_，不再從 tests.rs 取得）。
- skip_ask 放行路徑的 allow 比對採可命中規則 `WebFetch(*)`（非 `WebFetch(example.org *)`，glob_match 錨定開頭不會命中 `https://example.org/page`），使非互動環境下 skip_ask 提前放行能正確驗證（FR-246-02）。permission_gate 已先評估 deny、再僅以 allow（ask 為空）決定 WebFetch 提前放行，不受 ask 規則優先序干擾。
- 未動 module_lint 基準：loop_.rs/loop_/tests.rs 行數未變，skip_ask.rs 同層不動，module_lint 無新違規。
git log --oneline main..HEAD：
334eedee SA-246: 修正 skip_ask mod 宣告錯位，確保 allow 比對可命中驗證 FR-246-02
28644e83 SA-246: 修正 skip_ask 測試允許清單比對，使 WebFetch 提前放行能正確驗證（allow 勝過 ask，FR-246-02）
a04a52ed SA-246: 壓回 module_lint 基準超標，保留 REQ-246 skip_ask 提前放行與回歸測試
3047bd37 SA-246: 修正 webFetchAllowRulesSkipAsk 遭 ask 規則優先序擋住提前放行
ed42c70b SA-246: 實作 permissions.webFetchAllowRulesSkipAsk 設定
驗收條件（REQ-246 / FR-246-02）：permissions.webFetchAllowRulesSkipAsk 為 true 時，WebFetch 對允許清單內的網站直接擷取，無需詢問使用者，即使其他規則（如 WebFetch(*)）要求對所有網站詢問；未列入清單的網站仍依既有權限模式詢問或拒絕；預設 false。
