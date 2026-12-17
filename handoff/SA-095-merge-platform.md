**Task ID:** SA-095
**PR:** #273 https://github.com/wusung/oh-my-moda/pull/273
**分支：** SA-095-swe-20261602
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261602
**Head：** ed484243223ba4a1d2d7e31c738edd2f317cf065
**標題：** SA-095 Output style（輸出風格切換）：/output-style 指令與自訂風格載入
**開立：** task_pr.py 2026-12-17 19:04:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-095
標題: Output style（輸出風格切換）：修正 PR #273 review 退回三項
分支: SA-095-swe-20261602
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261602/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/swe-20261602.md

需求文件: docs/requirements/sa/REQ-075-output-style.md
相依: REQ-011-config-layers（settings 層級與 .claude/settings.local.json 寫入）、REQ-003-slash-commands（/output-style 作為內建 slash command）

git log --oneline main..HEAD:
ed484243 SA-095: 記錄 swe-20261611 修正結果與驗證（三項缺陷已於 175f4a8d 修正）
175f4a8d SA-095: 修正 Output style 三項缺陷
c5d5a6fc SA-095: 實作 Output style（輸出風格切換）指令與自訂風格載入
bf221e53 SA-095: implement output style (/output-style command)

本次修正與原因（回應 SA-095-verify-fail.md 三項失敗；需求釐清 2026-12-17：失敗分類為實作缺陷，依退回檔修正，依 REQ-075 commit f4459ac0 實作）：
1. OutputStyleSet.selected() 對 settings.outputStyle 改用 find_exact 大小寫敏感比對；拼錯（如 outputStyle: "explanatory"）退回 Default，不報錯（AC-075-02 / REQ-075 §5）。/output-style 指令路徑保持 find（不分大小寫，FR-075-02）。
2. Agent::new 建立 OutputStyleSet 後，從 settings.output_style 種子 selected，讓 .claude/settings.local.json 的 outputStyle 在新會話生效（FR-075-05 / AC-075-02）。
3. keep-coding-instructions：自訂風格 false（預設）時 system_prompt_parts 移除 core system prompt，true 時保留（AC-075-06）。

改了哪些檔與原因：
- crates/oh-my-moda-config/src/output_style.rs：selected() 使用 find_exact；find 保留不分大小寫供 /output-style 指令。
- crates/oh-my-moda-agent/src/agent.rs：Agent::new 呼叫 set_selected(settings.output_style)；system_prompt_parts 依 source 與 keep_coding_instructions 處理內建 SWE 指令。
- crates/oh-my-moda-config/src/output_style/tests.rs：新增 selected_is_case_sensitive。
- crates/oh-my-moda-agent/src/agent/tests.rs：新增 settings 種子、錯誤大小寫退回 Default、keep-coding-instructions false/true 行為測試。
- docs/notes/swe/SA-095.md：本輪（swe-20261611）結果／根因／教訓。

驗收條件（REQ-075 AC-075-01~06）：三項缺陷現已修正。
驗證：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（d018 終端機回聲測試為環境/pty flaky，與此改動無關）
- scripts/py/module_lint.py：MODULE-LINT OK

不合併 PR、不移除 worktree。
