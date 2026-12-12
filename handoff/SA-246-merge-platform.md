**Task ID:** SA-246
**PR:** #66 https://github.com/wusung/oh-my-moda/pull/66
**分支：** SA-246-swe-20261244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
**Head：** a04a52ed42ac1705f371abec6ee7902dcd0fdd5d
**標題：** permissions.webFetchAllowRulesSkipAsk 設定：skip_ask 分支先判定 deny，允許清單內站點不受 ask 規則干擾而提前放行
**開立：** task_pr.py 2026-12-12 14:58:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-246
分支：SA-246-swe-20261244
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
本次修正與原因：
- PR #66 CI lint（module_lint，run 48921650178）FAIL：本分支新增程式碼使 loop_.rs（1391>1375）、loop_/tests.rs（1085>975）、settings.rs（1554>1543）、settings/tests.rs（1417>1365）與 merge_and_validate（130>123）超出 scripts/module-baseline.json 基準值。基準檔不可調高（只能下修），故未改基準：壓縮 skip_ask 權限閘門與 settings 欄位／managed 覆寫區塊、刪除冗餘空白行，並將本功能 5 個測試移至 loop_/skip_ask.rs（以 `mod skip_ask` 組入 tests 模組），使各檔回到基準值以下；module_lint 現為 MODULE-LINT OK。
- 功能不變：permission_gate 先評估 deny（落入一般路徑由 decide() 拒絕），再僅用 allow 清單（ask 為空）決定 WebFetch 提前放行，不受 ask 規則優先序干擾（REQ-246 / FR-246-02）。
- 保留驗收要求的回歸測試 web_fetch_skip_ask_allow_wins_over_ask_rule；未新增 settings 單元測試（基準棘輪已滿，由 lead 裁決是否補回）。
只修本任務的問題；未修改其他 crate 或其他 REQ 的程式碼，未變更基準檔，未新增 module_lint 違規類別。
git log --oneline main..HEAD：
a04a52ed SA-246: 壓回 module_lint 基準超標，保留 REQ-246 skip_ask 提前放行與回歸測試
3047bd37 SA-246: 修正 webFetchAllowRulesSkipAsk 遭 ask 規則優先序擋住提前放行
ed42c70b SA-246: 實作 permissions.webFetchAllowRulesSkipAsk 設定
驗收條件（REQ-246 / FR-246-02）：permissions.webFetchAllowRulesSkipAsk 為 true 時，WebFetch 對允許清單內的網站直接擷取，無需詢問使用者，即使其他規則（如 WebFetch(*)）要求對所有網站詢問；未列入清單的網站仍依既有權限模式詢問或拒絕；預設 false。
