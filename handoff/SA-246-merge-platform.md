**Task ID:** SA-246
**PR:** #66 https://github.com/wusung/oh-my-moda/pull/66
**分支：** SA-246-swe-20261244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
**Head：** 28644e837b4ebf7412c06b08343d4ddf4183f243
**標題：** permissions.webFetchAllowRulesSkipAsk 設定：skip_ask 分支先判定 deny，允許清單內站點不受 ask 規則干擾而提前放行
**開立：** task_pr.py 2026-12-12 16:38:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-246
分支：SA-246-swe-20261244
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
派工單：handoff/SA-246-swe-20261260.md；退回檔：handoff/SA-246-verify-fail.md
本次修正與原因：
- PR #66 review agent FAIL（head a04a52ed）：skip_ask 測試的 allow 規則 `WebFetch(example.org *)` 採 glob_match（錨定開頭、空白為字面）不會命中 `https://example.org/page`；非互動環境下測試取得 Prompt/Deny 而非 Allow，skip_ask 提前放行未被實際驗證，未滿足 REQ-246／FR-246-02。將測試規則改為可命中之 `WebFetch(*)`（測試 1、5）；未列入允許清單的情況改為空 allow 清單，Manual 模式下仍回 NeedsPrompt，與 stdin 是否為終端機無關（測試 2）。保留回歸測試 `web_fetch_skip_ask_allow_wins_over_ask_rule`（測試 5）。
- permission_gate 已先評估 deny、再僅以 allow（ask 為空）決定 WebFetch 提前放行，不受 ask 規則優先序干擾（FR-246-02），無需改動。
- 未動 baseline：loop_.rs/loop_/tests.rs 行數未變，skip_ask.rs 同層不動，module_lint 無新違規。
git log --oneline main..HEAD：
28644e83 SA-246: 修正 skip_ask 測試允許清單比對，使 WebFetch 提前放行能正確驗證（allow 勝過 ask，FR-246-02）
a04a52ed SA-246: 壓回 module_lint 基準超標，保留 REQ-246 skip_ask 提前放行與回歸測試
3047bd37 SA-246: 修正 webFetchAllowRulesSkipAsk 遭 ask 規則優先序擋住提前放行
ed42c70b SA-246: 實作 permissions.webFetchAllowRulesSkipAsk 設定
驗收條件（REQ-246 / FR-246-02）：permissions.webFetchAllowRulesSkipAsk 為 true 時，WebFetch 對允許清單內的網站直接擷取，無需詢問使用者，即使其他規則（如 WebFetch(*)）要求對所有網站詢問；未列入清單的網站仍依既有權限模式詢問或拒絕；預設 false。
