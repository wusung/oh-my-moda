**Task ID:** SA-246
**PR:** #66 https://github.com/wusung/oh-my-moda/pull/66
**分支：** SA-246-swe-20261244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
**Head：** 3047bd37da58bfb3f3b44c8cfdda0372eef34201
**標題：** permissions.webFetchAllowRulesSkipAsk 設定：skip_ask 分支先判定 deny，允許清單內站點不受 ask 規則干擾而提前放行
**開立：** task_pr.py 2026-12-12 10:51:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-246
分支：SA-246-swe-20261244
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
本次修正與原因：
- 修正 crates/oh-my-moda-agent/src/loop_.rs permission_gate 的 webFetchAllowRulesSkipAsk 分支：原先對 allow/ask/deny 三份規則一起評估（deny＞ask＞allow），ask 規則命中時回傳 Ask 而不提前放行，導致允許清單內的站點仍彈出權限提示，違反 REQ-246 / FR-246-02 與 loop_.rs 內「即使 ask 規則要求詢問亦跳過」的註解。改為先保留 deny 優先（落入一般路徑由 decide() 拒絕），再僅用 allow 清單（ask 為空）決定提前放行，不受 ask 規則優先序干擾。
- 補回歸測試 web_fetch_skip_ask_allow_wins_over_ask_rule：skip_ask=true 且 URL 同時命中 ask（WebFetch(*)）與 allow（WebFetch(example.org *)）時，permission_gate 必須回傳 Allow。
只修本任務的問題；未碰 crates/oh-my-moda-config，未變更基準檔，未新增 module_lint 違規類別（loop_.rs 1393→1391 行，tests.rs 1064→1085 行皆已列於基準，違規集合不變）。
git log --oneline main..HEAD：
3047bd37 SA-246: 修正 webFetchAllowRulesSkipAsk 遭 ask 規則優先序擋住提前放行
ed42c70b SA-246: 實作 permissions.webFetchAllowRulesSkipAsk 設定
驗收條件（REQ-246 / FR-246-02）：permissions.webFetchAllowRulesSkipAsk 為 true 時，WebFetch 對允許清單內的網站直接擷取，無需詢問使用者，即使其他規則（如 WebFetch(*)）要求對所有網站詢問；未列入清單的網站仍依既有權限模式詢問或拒絕；預設 false。
