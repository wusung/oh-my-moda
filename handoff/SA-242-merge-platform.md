**Task ID:** SA-242
**PR:** #120 https://github.com/wusung/oh-my-moda/pull/120
**分支：** SA-242-swe-20261319
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-242-swe-20261319
**Head：** 33fe9c3b483e3a53fe2988d5aaa645f9edce4005
**標題：** SA-242 工具使用政策 (REQ-240)
**開立：** task_pr.py 2026-12-14 07:02:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-242
分支: SA-242-swe-20261319
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-242-swe-20261319/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-242-swe-20261319.md

git log --oneline main..HEAD:
33fe9c3b SA-242: 實作工具使用政策 (REQ-240)

改了哪些檔與原因:
- crates/oh-my-moda-agent/src/tool_usage_policy.rs (新): REQ-240 工具使用政策系統提示詞區塊，定義 tool_usage_policy() 回傳政策文本，引導模型優先使用專用工具而非 bash。
- crates/oh-my-moda-agent/src/tool_usage_policy/tests.rs (新): tool_usage_policy 單元測試（非空、含 read/grep/glob/write/edit/webfetch 引導、允許 bash 的建置/測試/git/套件管理）。
- crates/oh-my-moda-agent/src/lib.rs (改): 註冊 pub mod tool_usage_policy（字母序插入）。
- crates/oh-my-moda-agent/src/agent.rs (改): 在 run() 系統提示詞組裝中加入 tool_usage_policy 區塊，適用於互動與 --print 模式。

驗收條件 (REQ-240 AC):
- AC-240-01: 讀取檔案 → Read tool（非 bash cat）
- AC-240-02: 搜尋內容 → Grep tool（非 bash grep）
- AC-240-03: 列出檔名 → Glob tool（非 bash find）
- AC-240-04: 寫入檔案 → Write tool（非 bash 重導向）
- AC-240-05: git init → bash 允許（建置操作，無等效專用工具）

NFR:
- NFR-240-01: 引導不導致模型無法生成回應（系統提示詞僅提供指引，不攔截工具呼叫）。
- NFR-240-02: 適用於所有互動與非互動模式（系統提示詞隨每個 session 套用）。
- NFR-240-03: 現有 cargo test --workspace 不受影響（僅新增模組與系統提示詞區塊，未改既有行為；module_lint OK）。

本機不編譯、不跑 cargo test（無 cargo），由 GitHub Actions cargo test --workspace 判定。
