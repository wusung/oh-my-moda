**Task ID:** SA-238
**PR:** #119 https://github.com/wusung/oh-my-moda/pull/119
**分支：** SA-238-swe-20261318
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-238-swe-20261318
**Head：** 5ae15d09e9588f89fc4dfeb323e253ee589d03d3
**標題：** SA-238 系統提示詞環境資訊注入 (REQ-238)
**開立：** task_pr.py 2026-12-14 06:24:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-238
分支: SA-238-swe-20261318
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-238-swe-20261318
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-238-swe-20261318.md

`git log --oneline main..HEAD`:
5ae15d09 SA-238: 實作系統提示詞環境資訊注入 (REQ-238)

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-agent/src/environment_injection.rs (新增): REQ-238 環境資訊擷取（cwd、platform、日期、git 分支/dirty）與 system prompt 區塊渲染；各欄位 best-effort，擷取失敗不中斷 run
- oh-my-moda/crates/oh-my-moda-agent/src/environment_injection/tests.rs (新增): 擷取與 render 單元測試；測試不放實作檔，依模組化規則放子模組檔
- oh-my-moda/crates/oh-my-moda-agent/src/lib.rs: 登記 environment_injection 模組（依字母序）
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs: Agent::run() 將環境區塊加入 system_parts（CLAUDE.md 階層之後、system_prompt_append 之前），每次 run 即時擷取，符合 NFR-238-01 即時性
- scripts/module-baseline.json: 下修基準（agent.rs::run 191→132，main.rs 257→256），與模組化規則一併 commit

驗收條件 (REQ-238 AC-01~04):
- `ommd --print` 送出的 system prompt 包含正確的當前工作目錄絕對路徑
- 包含平台資訊（作業系統、架構，例如 Linux x86_64）
- 包含當前日期（YYYY-MM-DD）
- git 狀態反映目前分支與是否有未提交變更

範圍註記:
- FR-238-05 的 --exclude-dynamic-system-prompt-sections / --n-system-prompt-sections 行為歸 REQ-144/SA-155；該旗標目前為 Pending、未經 PM 核准實作，故本 REQ 僅完成 system prompt 注入，旗標邏輯隨 REQ-144 實作時補足。
