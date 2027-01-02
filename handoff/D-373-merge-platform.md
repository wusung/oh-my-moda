**Task ID:** D-373
**PR:** #1238 https://github.com/wusung/oh-my-moda/pull/1238
**分支：** D-373-swe-20263071
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-373-swe-20263071
**Head：** d4450a9c06cb7c048207f45bc9161ff7706b7b6e
**標題：** D-373: /skill available 列出使用者與專案技能
**開立：** task_pr.py 2027-01-02 12:45:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-373
**分支：** D-373-swe-20263071
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-373-swe-20263071
**派工單：** handoff/D-373-swe-20263071.md
**git log --oneline main..HEAD（本任務的 commit）：**
- 127314d958 D-373: /skill available 列出使用者與專案技能
- af6dff7a7d D-373: 修正 /skill available 測試編譯錯誤
- 459082d430 D-373: 修正測試中 PathBuf 傳遞給 &Path 參數
- a4ef661e9e D-373: 讓 /skill available 尊重 bare 模式，並以直接呼叫測試
- da3d9a3516 D-373: 修正測試中 PathBuf 傳入 &Path 參數
- f6aec96bfe D-373: 以建構時設定修正測試，避免 Arc::get_mut 失敗
- e0f437cd59 D-373: 修正 rename 測試為以 frontmatter 名稱為準
- d4450a9c06 D-373: 修正 registry 測試對拆分後 slash_commands/mod.rs 的 include_str 路徑

**改了哪些檔與原因：**
- `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs` → `slash_commands/mod.rs`：純搬移，不改行為，讓 `slash_commands/` 成為子模組目錄（符合「一個功能一個檔」）。
- `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/available_skills.rs`（新）：`SkillManager::available_skills`，把 `~/.claude/skills`（使用者）與 `.claude/skills`（專案）的技能併入 `/skill available` `/skill installed` 清單；`discover=true`、`非 bare`、`skillOverrides` 非 `Off` 者才列；同名只列一次（使用者優先）；不碰 `search_paths()`，避免 `/skill <名稱>` 執行這兩個目錄的腳本。
- `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/mod.rs`：`/skill available` 分支呼叫 `available_skills`；`bare` 模式回空清單；新增 `pub mod available_skills`。
- `oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`：`Agent::handle_slash_command` 將 `self.bare` 寫入暫存 agent，使 `/skill available` 在 bare 模式不列使用者／專案技能。
- `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/registry/tests.rs`：`include_str` 路徑由 `../../slash_commands.rs` 改為 `../mod.rs`（因搬移）。
- `oh-my-moda/crates/oh-my-moda-agent/tests/it/d373_skill_available.rs`（新）：D-373 測試 10 案，涵蓋使用者／專案列出、同名列一次、frontmatter 名稱優先、discover=false、skillOverrides=off、skills.paths、bare、 end-to-end `/skill available`。
- `oh-my-moda/crates/oh-my-moda-agent/tests/it/main.rs`：依字母序加 `mod d373_skill_available;`。
- `docs/usage.md`：註記 `~/.claude/skills` 與 `.claude/skills` 僅出現在 `/skill available` 清單，不納入 `search_paths()`（D-373）。

**驗收條件：**
- `python3 -I scripts/py/module_lint.py` → MODULE-LINT OK 1690。
- `quick_test.py test oh-my-moda-agent d373_` → QUICK PASS，10 passed。
- `quick_test.py test oh-my-moda-agent --lib` → QUICK PASS，1759 passed。
- 不合併、不移除 worktree、不直接執行 gh。

**衝突注意：** #1097 改同檔 `slash_commands.rs` 且未合入；合後可能需衝突處理。SA-050 改 `sources.rs`（受限過濾自動套用，合後補斷言）。
