**Task ID:** SA-246
**PR:** #66 https://github.com/wusung/oh-my-moda/pull/66
**分支：** SA-246-swe-20261244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
**Head：** 1e92598c7fd80d9202b8674e08fb5458c2184446
**標題：** permissions.webFetchAllowRulesSkipAsk 設定：skip_ask 分支先判定 deny，允許清單內站點不受 ask 規則干擾而提前放行
**開立：** task_pr.py 2026-12-13 04:15:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-246
分支：SA-246-swe-20261244
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
派工單：handoff/SA-246-swe-20261275.md
退回檔：handoff/SA-246-verify-fail.md

本次修正與原因：
- 修正 loop_/skip_ask.rs 編譯錯誤：MockModel 定義於同層的 loop_/tests.rs 且預設私有，skip_ask.rs（同層子模組，super 指向 loop_）看不見，導致 5 筆 skip_ask 測試無法編譯。改 loop_/tests.rs 的 MockModel 為 pub(super)，並在 loop_/skip_ask.rs 匯入 super::tests::MockModel。
- 與原分支既有修正一致：skip_ask 分支先判定 deny、再由 allow（ask 為空）直接決定 WebFetch 提前放行，不受 ask 規則優先序干擾（FR-246-02）；allow 規則採可命中規則 WebFetch(*)，使非互動環境下 skip_ask 提前放行能正確驗證。
- 只修本任務的問題（見 handoff/SA-246-verify-fail 所列三項：deny＞ask＞allow 優先序先判 deny、skip_ask mod 宣告路徑、glob_match 改用可命中規則 WebFetch(*)）。

git log --oneline main..HEAD：
1e92598c SA-246: 修正 skip_ask 測試模組可見性，使 loop_/skip_ask.rs 編譯通過
334eedee SA-246: 修正 skip_ask mod 宣告錯位，確保 allow 比對可命中驗證 FR-246-02
28644e83 SA-246: 修正 skip_ask 測試允許清單比對，使 WebFetch 提前放行能正確驗證（allow 勝過 ask，FR-246-02）
a04a52ed SA-246: 壓回 module_lint 基準超標，保留 REQ-246 skip_ask 提前放行與回歸測試
3047bd37 SA-246: 修正 webFetchAllowRulesSkipAsk 遭 ask 規則優先序擋住提前放行
ed42c70b SA-246: 實作 permissions.webFetchAllowRulesSkipAsk 設定

驗收條件（REQ-246 / FR-246-02）：permissions.webFetchAllowRulesSkipAsk 為 true 時，WebFetch 對允許清單內的網站直接擷取，無需詢問使用者，即使其他規則（如 WebFetch(*)）要求對所有網站詢問；未列入清單的網站仍依既有權限模式詢問或拒絕；預設 false。
