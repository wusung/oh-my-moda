**Task ID:** SA-187
**PR:** #1106 https://github.com/wusung/oh-my-moda/pull/1106
**分支：** SA-187-swe-20262780
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-187-swe-20262780
**Head：** f193b418d27b1747db7df5cf03a64848235c3446
**標題：** SA-187: 新增 AskUserQuestion 工具（提問卡、參數檢查、畫面、端到端測試與文件）
**開立：** task_pr.py 2026-12-31 21:16:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-187
分支: SA-187-swe-20262780
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-187-swe-20262780
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-187-swe-20262780.md

git log --oneline main..HEAD：
f193b418d Merge branch 'main' into SA-187-swe-20262780
883079a52 SA-187: AskUserQuestion 的結果以純文字送給模型，不多包 JSON 引號
5a71ffa1d Merge branch 'main' into SA-187-swe-20262780
30fda689b SA-187: AskUserQuestion 的端到端測試與文件
2a5df3c5b SA-187: 新增 AskUserQuestion 工具
1aac5a925 SA-187: 提問的畫面
af641cff6 SA-187: 放寬空白說明的檢查
fa0af36d1 SA-187: 提問的參數檢查與結果文字
e4e6ddd80 SA-187: 提問卡改用 Prompt 讀鍵，修正重畫、貼上、中文與審閱頁
20b7efc8c SA-187: 修正提問卡按鍵邏輯（Space toggle、單選自填列、多題審閱頁）
7b5c4c9a3 SA-187: 提問卡的狀態與按鍵

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-ui/src/lib.rs：加入 `pub mod question_card;`（依字母序）。
- oh-my-moda/crates/oh-my-moda-ui/src/question_card.rs：`ask()` 主迴圈，raw mode 讀鍵、重畫、還原。
- oh-my-moda/crates/oh-my-moda-ui/src/question_card/state.rs：Card/Question/Entry/Outcome/Chosen 定義與 `press` 純函式。
- oh-my-moda/crates/oh-my-moda-ui/src/question_card/state/tests.rs：state 單元測試。
- oh-my-moda/crates/oh-my-moda-ui/src/question_card/keys.rs：`read()` 讀鍵（ESC、CSI、貼上、UTF-8）。
- oh-my-moda/crates/oh-my-moda-ui/src/question_card/keys/tests.rs：keys 單元測試。
- oh-my-moda/crates/oh-my-moda-ui/src/question_card/tests.rs：question_card 單元測試。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/ask_user_question.rs：模組入口（mod answer/input/view）。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/ask_user_question/input.rs：參數解析與檢查。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/ask_user_question/input/tests.rs：input 單元測試。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/ask_user_question/answer.rs：結果文字。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/ask_user_question/answer/tests.rs：answer 單元測試。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/ask_user_question/view.rs：畫面排版。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/ask_user_question/view/tests.rs：view 單元測試。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/ask_user_question/definition.json：工具定義（照 cc-2.1.357-schema.json，去掉 $schema）。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/ask_user_question/tests.rs：端到端/整合測試。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/mod.rs：依字母序加 `pub mod ask_user_question;`。
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs：get_ommd_default_tools / get_tools_by_names 登記 AskUserQuestion（非互動時隱藏）。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/agent/parent_mode.rs：PLAN_MODE_TOOLS 改名 MAIN_SESSION_TOOLS，加入 AskUserQuestion。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/agent/parent_mode/tests.rs：parent_mode 測試。
- oh-my-moda/crates/oh-my-moda-config/src/tool_names.rs：askuserquestion 從 CLAUDE_CODE_ONLY 移到 BUILTIN。
- oh-my-moda/crates/oh-my-moda-config/src/settings/tool_matcher.rs：TOOLS 加 "AskUserQuestion"。
- oh-my-moda/crates/oh-my-moda-cli/tests/fixtures/sa017_default_tools_interactive.txt：Agent 之後加 AskUserQuestion。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：依字母序登記 sa187_ask_user_question。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa187_ask_user_question.rs：端到端測試（單選、兩題、自填、中斷、連續三次、參數錯誤、免核准與 deny、hook、-p）。
- docs/notes/swe/SA-187.md：設計、檔案位置、還沒做的項目。
- docs/usage.md：新增「模型提問」一小節，標「v0.12.0 起，尚未出版」。
- DEPLOYMENTS.md、oh-my-moda/docs/bootstrap/regress-418e683be.md、oh-my-moda/docs/requirements/backlog.md：合入 main 時同步帶入的相關檔。
- handoff/*.md：合入 main 時同步帶入的交接單/合併單。

驗收條件：
- Commit 1：oh-my-moda-ui --lib QUICK PASS（115 項，run 52961168886）。
- Commit 2a：oh-my-moda-agent --lib QUICK PASS，module_lint OK。
- Commit 2b：view 畫面模組，lead 已修正兩項測試失敗並 commit。
- Commit 2c：invoke 與五項登記，oh-my-moda-agent --lib 與 oh-my-moda-config --lib QUICK PASS。
- Commit 3：端到端測試 sa187_ 與 sa017_、d084_、d095_、d176_、d313_ QUICK PASS；文件。
- module_lint：MODULE-LINT OK（未超標）。
- 本機不跑 cargo test，全套由 GitHub CI 跑；check 在工作區乾淨時才會改到 GitHub 執行。
