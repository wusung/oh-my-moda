**Task ID:** SA-318
**PR:** #1080 https://github.com/wusung/oh-my-moda/pull/1080
**分支：** SA-318-swe-20262752
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-20262752
**Head：** e599f5ab8106f25b5bcc3dbdbf7d643c73d1040f
**標題：** SA-318：-p 展開技能與自訂命令（第 3 批，REQ-296 FR-296-04）
**開立：** task_pr.py 2026-12-31 14:57:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-318
分支：SA-318-swe-20262752
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-20262752/oh-my-moda
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-318-swe-20262752.md
REQ：REQ-296 FR-296-04、FR-296-06、AC-296-06、AC-296-10（第 3 批：-p 展開技能與自訂命令）

git log --oneline main..HEAD：
bd9b9edc4 SA-318：-p 展開技能與自訂命令（第 3 批，REQ-296 FR-296-04）
53a428b71 SA-318：修正第 3 批測試（--agents 用 initialPrompt 欄位；拒絕用 touch 命令）
ff6c64692 SA-318: 修正第 3 批測試的情境並移除無用函式

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/slash_commands/top_level_skill.rs：抽出 find / skill_refusal / skill_prompt / run_skill_shell 公開函式，SlashCommandHandler 5 個方法改為呼叫它們，簽章與行為不變，鎖不跨 await。
- crates/oh-my-moda-agent/src/slash_commands.rs：pub use 補上 run_skill_shell、skill_prompt、skill_refusal。
- crates/oh-my-moda-cli/src/commands/default/print_skill.rs（新）：-p /<技能> 展開，內嵌命令經 turn_interrupt 執行，沒獲准則中止（結束碼 1）。
- crates/oh-my-moda-cli/src/commands/default.rs：登記 mod print_skill；run_turns 傳 !args.disable_slash_commands && !args.safe_mode（同一行，不增加行數）。
- crates/oh-my-moda-cli/src/commands/default/structured_output.rs：run_turns 增 expand: bool 參數，開啟時展開每則 prompt。
- crates/oh-my-moda-cli/src/commands/default/print_stream.rs：run_turns 傳 !self.args.disable_slash_commands && !self.args.safe_mode（用 self.args）。
- crates/oh-my-moda-cli/src/commands/default/print_unavailable.rs：answer 末補 skill_refusal 分支，user-invocable: false 技能印說明、不送模型、結束碼 0。
- crates/oh-my-moda-cli/tests/it/main.rs：字母序登記 mod sa318_print_skills。
- crates/oh-my-moda-cli/tests/it/sa318_print_skills.rs（新）：7 個測試（各格式展開、原文不變、user-invocable: false 說明、hook 見原文、內嵌命令權限、disable/safe-mode 原文、stream-json 逐則展開、initialPrompt 展開）。
- crates/oh-my-moda-cli/tests/it/sa318_print_unavailable.rs：unsupported_names_yield_to_user_devinitions 改為斷言含 CMDBODY/SKILLBODY 且 1 次請求。
- docs/usage.md：-p 不可用斜線指令節加技能與自訂命令展開、不相容變更；initialPrompt 節改為展開。
- docs/notes/swe/SA-318.md：檔尾追記 2026-12-31 第 3 批。

驗收條件（已通過）：
- quick_test.py check oh-my-moda-agent / oh-my-moda-cli：QUICK PASS
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK
- quick_test.py test oh-my-moda-cli sa318_：全部通過（測試數 > 0）
- 本機 cargo check 與 cargo test 已由 lead-318c/run.sh 全過，工作樹乾淨。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
