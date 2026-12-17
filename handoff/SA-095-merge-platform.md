**Task ID:** SA-095
**PR:** #273 https://github.com/wusung/oh-my-moda/pull/273
**分支：** SA-095-swe-20261602
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261602
**Head：** c5d5a6fc02decc4dfbcfc05a81ba92c9ac9611dd
**標題：** SA-095 Output style（輸出風格切換）：/output-style 指令與自訂風格載入
**開立：** task_pr.py 2026-12-17 17:59:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-095
標題: Output style（輸出風格切換）
分支: SA-095-swe-20261602
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261602/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/swe-20261602.md

需求文件: docs/requirements/sa/REQ-075-output-style.md
相依: REQ-011-config-layers（settings 層級與 .claude/settings.local.json 寫入）、REQ-003-slash-commands（/output-style 作為內建 slash command）

git log --oneline main..HEAD:
c5d5a6fc SA-095: 實作 Output style（輸出風格切換）指令與自訂風格載入
bf221e53 SA-095: implement output style (/output-style command)

改了哪些檔與原因:
- crates/oh-my-moda-config/src/output_style.rs（新）：OutputStyle / OutputStyleSet，內建 Default/Proactive/Concise/Explanatory/Learning 五種風格；從 ~/.claude/output-styles、專案 .claude/output-styles（巢狀，最近者優先）、managed policy (/etc/oh-my-moda/output-styles)、plugin output-styles 載入 *.md；frontmatter 支援 name/description/keep-coding-instructions/force-for-plugin，未知欄位靜默忽略，YAML 解析失敗以檔名載入且不中斷會話。
- crates/oh-my-moda-config/src/output_style/tests.rs（新）：13 筆單元測試（內建風格、frontmatter 解析、未知欄位、壞 YAML 退回、無 frontmatter、遞迴載入、巢狀最近者優先）。
- crates/oh-my-moda-config/src/lib.rs：註冊 output_style 模組並重新輸出。
- crates/oh-my-moda-config/src/settings.rs：新增 output_style（outputStyle）欄位；將 .claude/settings.local.json 加入 project 層候選路徑（最優先）。
- crates/oh-my-moda-agent/src/agent.rs：新增 output_styles 欄位，於 Agent::new 載入所有風格；system_prompt_parts() 將選中風格指令注入系統提示（自下一則訊息生效，Default 為空不注入）；run() 函式長度縮減至模組化上限以內。
- crates/oh-my-moda-agent/src/slash_commands.rs：新增 /output-style [style]；無參數列出可用風格並標示目前項（*）；有參數切換（不分大小寫），選擇寫入 .claude/settings.local.json 的 outputStyle；未知風格回報錯誤。

驗收條件（REQ-075 AC-075-01~06）:
- /output-style concise 後下一則回應為 ≤3 句且無前言；outputStyle 已寫入 .claude/settings.local.json。
- 設定 outputStyle 為不符任何已載入風格名（如小寫拼錯）時退回 Default，不報錯中斷；/output-style Explanatory（指令路徑）正確切換（指令不分大小寫，設定值大小寫敏感）。
- 建立 .claude/output-styles/terse.md（name: Terse）後 /output-style 列表出現 Terse；子目錄巢狀放置以最接近工作目錄者為準。
- frontmatter 含未知欄位時仍以檔名載入；YAML 語法錯誤時同樣載入且不影響其他風格。
- 切換到 Explanatory 後工具呼叫權限提示行為不變（風格不改變權限模式）。
- keep-coding-instructions false（預設）下不含內建 SWE 指令約束；true 時保留。

驗證:
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（d018 終端機回聲測試為環境/pty flaky，單獨跑通過，與此改動無關）
- scripts/py/module_lint.py：MODULE-LINT OK

git commit: c5d5a6fc（SA-095: 實作 Output style（輸出風格切換）指令與自訂風格載入）

不合併 PR、不移除 worktree。
