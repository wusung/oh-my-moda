**Task ID:** SA-444
**PR:** #1217 https://github.com/wusung/oh-my-moda/pull/1217
**分支：** SA-444-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
**Head：** 9902b8ef0f4c735cfa564329eeed52ed5319cdc0
**標題：** SA-444 修正提示行殘留斷言，僅檢查模型看到的工具輸出
**開立：** task_pr.py 2027-01-01 22:46:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-444
**分支:** SA-444-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-444-swe-20262987.md
**退回檔:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-444-verify-fail.md

`git log --oneline main..HEAD`:
9902b8ef0f SA-444: config lib.rs 宣告 provider_catalog 模組
8eb2628684 SA-444: 修正 hook::create_data_dir 未 export 導致編譯失敗
a072d973cf SA-444: 恢復子行程標記等正當生產代碼改動
83e5aec89a SA-444: 註冊 sa444_subprocess_marker 測試模組於 it/main.rs
8a2a6141f1 SA-444: 還原 handoff/ 非本任務交接單
df58d59479 SA-444: 還原 crates/ 非本任務誤刪，僅保留 sa444_subprocess_marker.rs 新增
f0578ca7fc SA-444: 修正提示行殘留斷言，僅檢查模型看到的工具輸出
193e79184a SA-444: 修正提示行殘留斷言，僅檢查模型看到的工具輸出
e3f856172d SA-444: 沙箱內 Bash 帶兩個變數的測試
db3954b3ca SA-444: 子行程標記 CLAUDECODE／CLAUDE_CODE_CHILD_SESSION，移除 claude-code-hint 行

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa444_subprocess_marker.rs：修正 assert_hint_removed 前題錯誤。僅檢查模型收到的 tool_result 內容（排除輸入命令與所有檔案）；不放寬對輸出的任何斷言。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：註冊 mod sa444_subprocess_marker（依字母序），使 sa444_* 測試能被 cargo test 執行。
- oh-my-moda/crates/oh-my-moda-config/src/plugin_hint.rs / tests.rs：CLAUDECODE=1 與 CLAUDE_CODE_CHILD_SESSION=1 子行程標記（db3954b3ca 正當改動，先前被誤回退，現恢復）。
- oh-my-moda/crates/oh-my-moda-hooks/src/hook.rs：pub use plugin::{create_data_dir, PluginHooks}，使 hook::create_data_dir 可見，修正 E0432 編譯失敗。
- oh-my-moda/crates/oh-my-moda-config/src/lib.rs：依字母序宣告 pub mod provider_catalog，使 oh-my-moda-cli doctor/providers 引用通過（E0433）。
- 其他 crates/ 檔案：還原至 merge-base，移除 db3954b3ca/e3f856172d tree 誤刪除的主幹程式碼（provider-catalog、sa415_param_rules、UI picker、session 命令等），crates/ 淨刪除為 0（merge-guard PASS）。
- handoff/：還原至 merge-base，task PR 不帶入 handoff/（merge-guard 規則）。

驗收條件:
- REQ-412 FR-412-01/02/04：Bash（前景、背景、沙箱）、技能內嵌命令、command hook、statusLine 帶 CLAUDECODE=1 與 CLAUDE_CODE_CHILD_SESSION=1；stdio MCP 只帶 CLAUDECODE（伺服器 env 優先）；git 不帶。
- FR-412-02/04：整行 `<claude-code-hint … />` 從 Bash 與 command hook 輸出移除，不送模型、不顯示、不存檔；行中內嵌保留；Read 工具不受影響。
- sa444_*：9 passed / 0 failed（d116_ 10 passed、sa314_ 17 passed 皆通過；oh-my-moda-config --lib 1333、oh-my-moda-agent --lib 1732、oh-my-moda-hooks --lib 253、oh-my-moda-mcp 198 項皆通過）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
