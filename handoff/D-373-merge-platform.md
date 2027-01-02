**Task ID:** D-373
**PR:** #1238 https://github.com/wusung/oh-my-moda/pull/1238
**分支：** D-373-swe-20263071
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-373-swe-20263071
**Head：** b3d1bcf622817151faa89207a1ab39f02e2c97ed
**標題：** D-373: /skill available 列出使用者與專案技能（修正 CI lint callsite 路徑）
**開立：** task_pr.py 2027-01-02 14:46:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-373
**分支：** D-373-swe-20263071
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-373-swe-20263071
**派交單：** handoff/D-373-swe-20263071.md
**本次修正與原因：** CI lint 失敗（run 53257118742，head 1bb9b7443d，job=lint）。前一輪只將 `agent.rs` 801→800 行（module_lint 已過），但 `callsite_lint` 仍 FAIL：分支將 `agent/slash_commands.rs` 重命名為 `agent/slash_commands/mod.rs`，`scripts/callsites.json` tool-invoke 清單未隨行更新，`mod.rs:569` 的 2 處 `tool.invoke` 未登記（VIOLATION），舊鍵降為 0 次（SHRINK）。本次修正：將清單鍵改為 `agent/slash_commands/mod.rs`，計數與理由不變；同時補寫 worktree 根目錄 `docs/notes/swe/D-373.md` swe-20263089 修正筆記。筆記與修正同一個 commit（b3d1bcf622）。/skill available 的 bare 行為不變，測試不變。
**git log --oneline main..HEAD（本任務的 commit）：**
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
**改了哪些檔與原因：** `oh-my-moda/scripts/callsites.json`（tool-invoke 清單鍵隨 slash_commands 重命名更新，不改行為）與 `oh-my-moda/docs/notes/swe/D-373.md`（補寫修正筆記）。
**驗收條件：**
- `python3 -I scripts/py/module_lint.py` → MODULE-LINT OK 1691（本 worktree 已驗證；含 --base main 同樣 OK）。
- `callsite_lint.py` → CALLSITE-LINT OK 59（本 worktree 已驗證）。
- `quick_test.py test oh-my-moda-agent d373_` → QUICK PASS，10 passed（run 53261572511）。
- `quick_test.py test oh-my-moda-agent --lib` → QUICK PASS，1759 passed（run 53261842752）。
- 不合併、不移除 worktree、不直接執行 gh；PR 保持開著，重推後同一張 PR 更新、重新 review。
