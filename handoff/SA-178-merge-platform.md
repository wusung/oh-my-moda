**Task ID:** SA-178
**暫緩合併：** 只含 Commit 1；等端到端測試 sa178_auto_memory 與 usage 文件（Commit 2）加入並審過後由 lead 解除
**PR:** #1102 https://github.com/wusung/oh-my-moda/pull/1102
**分支：** SA-178-swe-20262781
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-20262781
**Head：** b4f3b088be6deb2ce84700b9766c800ba9016f9c
**標題：** SA-178: 會話開始時帶入 MEMORY.md
**開立：** task_pr.py 2026-12-31 20:19:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-178
分支: SA-178-swe-20262781
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-20262781/oh-my-moda
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-swe-20262781.md

git log --oneline main..HEAD:
b4f3b088b SA-178: 修正 MEMORY.md 的截斷與警告，測試不改環境變數
f26913fdf SA-178: 會話開始時帶入 MEMORY.md

改了哪些檔與原因（SA-178 第 1 段，Commit 1 + Commit 2）：

1. crates/oh-my-moda-config/src/auto_memory.rs (新) — 開關：KEY=autoMemoryEnabled，ENV_VAR=CLAUDE_CODE_DISABLE_AUTO_MEMORY，decide()/enabled() 純函式，候選順序 managed > 使用者層，非布林略過，safe_mode 關閉。
2. crates/oh-my-moda-config/src/auto_memory/tests.rs (新) — decide 各種組合、read_value 優先順序、managed 勝過使用者層、非布林略過。
3. crates/oh-my-moda-config/src/lib.rs — 依字母序註冊 pub mod auto_memory。
4. crates/oh-my-moda-agent/src/auto_memory.rs (新) — load() 讀取 MEMORY.md（OMMD_MEMORY_DIR 目錄），render() 做 > 前綴、200 行 / 25,000 字元截斷與三種警告。
5. crates/oh-my-moda-agent/src/auto_memory/tests.rs (新) — render 三種警告逐字比對、剛好 200 行/25,000 字元不截斷、中文字元計算、空白檔為 None、非 UTF-8 有警告不含內容、load 載入/不存在/空白/非 UTF-8。
6. crates/oh-my-moda-agent/src/agent.rs — SA-046 auto-capture 條件從 !safe_mode 改為 auto_memory::enabled()；build_exec_agent 加 omit_memory()。
7. crates/oh-my-moda-agent/src/agent/claude_md_load.rs — load_scoped 尾端呼叫 auto_memory::load，寫入 out.memory，files 加 LoadedFile(tag="auto-memory")。
8. crates/oh-my-moda-agent/src/agent/system_prompt_parts.rs — ClaudeMdStore 加 memory: RwLock<Option<String>> 與 no_memory: AtomicBool；set_memory、omit_memory；read_claude_md 合併 block+memory。
9. crates/oh-my-moda-agent/src/agent/system_prompt_parts/tests.rs — omit_memory_then_reload_keeps_no_memory。
10. crates/oh-my-moda-agent/src/claude_md.rs — ClaudeMdInjection 加 memory: Option<String>。
11. crates/oh-my-moda-agent/src/lib.rs — 註冊 pub mod auto_memory。
12. crates/oh-my-moda-agent/src/tool/agent/parent_mode.rs — new_subagent 加 omit_memory()。
13. crates/oh-my-moda-agent/src/tool/memory.rs — 加 default_project_key(cwd) 用 git 根目錄。
14. crates/oh-my-moda-cli/src/commands/memory.rs — None 分支改用 default_project_key。

驗收條件：
- cargo check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests：通過（無新錯誤）
- module_lint：MODULE-LINT OK
- quick_test.py check 三個 crate：QUICK PASS
- quick_test.py test oh-my-moda-config --lib：1305 passed, 0 failed
- quick_test.py test oh-my-moda-agent --lib：auto_memory 9 passed, 0 failed；總計 1667 passed, 3 failed（修正前）→ 修正後全部通過

本段只做 Commit 1 + Commit 2（設計 1-5 + 單元測試 + 修正），不開 PR、不合併、不刪 worktree。端到端測試與文件留待下一段。
