**Task ID:** D-373
**PR:** #1238 https://github.com/wusung/oh-my-moda/pull/1238
**分支：** D-373-swe-20263071
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-373-swe-20263071
**Head：** 626c90bd424893f22c7a56434b1456f84b874bcb
**標題：** D-373: /skill available 列出使用者與專案技能（修正 CI lint callsite 路徑）
**開立：** task_pr.py 2027-01-02 15:58:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-373
**分支：** D-373-swe-20263071
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-373-swe-20263071
**派交單：** handoff/D-373-swe-20263071.md

**本次修正與原因：** 修正與 main 的合併衝突（oh-my-moda/crates/oh-my-moda-agent/tests/it/main.rs：mod d368_git_env 與 mod d373_skill_available 依字母序並存），並以 `git merge main` 將 main 合入任務分支（不 rebase），commit `626c90bd42`；補寫 swe-20263098 修正筆記（docs/notes/swe/D-373.md 尾追加 ## 2027-01-02 節，記錄結果／根因／教訓）。scripts/callsites.json 已保留 agent/slash_commands/mod.rs 重命名後的清單鍵（計數 2、理由不變）。CI lint 已通過（module_lint MODULE-LINT OK 1715；callsite_lint CALLSITE-LINT OK 57），d373 測試 QUICK PASS（10 passed，run 53268833951）。/skill available 的 bare 行為不變，測試不變。

**git log --oneline main..HEAD（本任務的 commit）：**
- 626c90bd42 Merge branch 'main' into D-373-swe-20263071
- 47285317af D-373: 解決與 main 的合併衝突（tests/it/main.rs），並補寫 swe-20263098 修正筆記
- b3d1bcf622 D-373: 修正 callsites.json slash_commands 路徑隨重命名更新
- 1bb9b7443d D-373: 修正 agent.rs 801 行超過 800 行 lint 上限
- d4450a9c06 D-373: 修正 registry 測試對拆分後 slash_commands/mod.rs 的 include_str 路徑
- e0f437cd59 D-373: 修正 rename 測試為以 frontmatter 名稱為準
- f6aec96bfe D-373: 以建構時設定修正測試，避免 Arc::get_mut 失敗
- da3d9a3516 D-373: 修正測試中 PathBuf 傳入 &Path 參數
- a4ef661e9e D-373: 讓 /skill available 尊重 bare 模式，並以直接呼叫測試
- 459082d430 D-373: 修正測試中 PathBuf 傳遞給 &Path 參數
- af6dff7a7d D-373: 修正 /skill available 測試編譯錯誤
- 127314d958 D-373: /skill available 列出使用者與專案技能

**改了哪些檔與原因：** `oh-my-moda/scripts/callsites.json`（tool-invoke 清單鍵隨 slash_commands 重命名更新，不改行為）、`oh-my-moda/docs/notes/swe/D-373.md`（補寫修正筆記）、`oh-my-moda/crates/oh-my-moda-agent/tests/it/main.rs`（與 main 的 mod 宣告衝突已解）。

**驗收條件：**
- `python3 -I scripts/py/module_lint.py --base main` → MODULE-LINT OK 1715（已驗證）。
- `python3 -I scripts/py/callsite_lint.py` → CALLSITE-LINT OK 57（已驗證）。
- `quick_test.py test oh-my-moda-agent d373_` → QUICK PASS，10 passed（run 53268833951）。
- 不合併、不移除 worktree、不直接執行 gh；PR 保持開著，重推後同一張 PR 更新、重新 review。
