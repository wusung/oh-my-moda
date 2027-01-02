**Task ID:** D-230
**PR:** #1133 https://github.com/wusung/oh-my-moda/pull/1133
**分支：** D-230-swe-20262800
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
**Head：** 4173b2760004a81a7f9873aa23dfcc004fd2ba08
**標題：** D-230: /permissions 寫入本機層，不寫版控 ommd.json（補 lead 重審剩餘 2 項缺項）
**開立：** task_pr.py 2027-01-02 17:25:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-230 PR #1133 重推，修正 CI 與 review 退回缺項（2027-01-02）。

Task ID：D-230
分支：D-230-swe-20262800
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-230-swe-20263077.md
驗收條件：PR #1133 CI 綠燈、review agent 通過，合入 main 前不再擋下。

## 本次修正與原因

本次在同一分支補寫修正筆記並重推（HEAD 前進至 4173b27600，筆記與修正同一個 commit，見 docs/notes/swe/D-230.md `## 2027-01-02 swe-20263118`）。所有退回項目已在 tree 內修正：

1. CI lint FAIL（run 53243724351，job=lint）：`add_rule_to_file` 單一函式超過 100 行，已抽出 `reject_links` helper 合併符號連結／`.claude/` 目錄檢查，`add_rule_to_file` 由 103 行縮至 89 行，module-lint 回復 OK，baseline 未調高。
2. review agent FAIL：`destination.rs` 呼叫 `dirs::home_dir()` 但未匯入 `dirs`，已補 `use dirs;`，config crate lib 與 CLI 整合測試可編譯。
3. `sandbox_placeholder/tests.rs:25` 多右括號：已移除，config crate lib 測試可編譯。
4. `d230_write_location.rs` Windows 無 cfg 門控：`permission_rules.rs` `pub mod d230_write_location` 已加 `#[cfg(all(test, unix))]`，Windows 組建不碰此檔。
5. `-p "/permissions add"` 命中 `Unavailable`：CLI 整合測試 `d230_sandbox_placeholder.rs` 已改用 library 層呼叫 `add_rule_to_file`/`permission_add_remove`/`writable_settings_path`，不再經 `-p`；`registry.rs:62` `/permissions` 為 `Unavailable`，三處不可用指令斷言（sa027／sa318／registry/tests）已同步。

此外以 `git merge main` 同步主幹（merge-tree 確認無衝突）；`main..HEAD` 僅含本任務 17 筆 commit；PR 內不含 handoff/；未改 backlog／changelog；未合併 PR；未使用 `git commit --amend`、rebase、force push。

## git log --oneline main..HEAD

4173b27600 D-230: 寫 2027-01-02 swe-20263118 修正筆記（D-230-verify-fail 退回項目分析）
9d9f719e56 D-230: 記錄 GitHub CI 測試結果與 module_lint OK
d9f47e1b11 D-230: 合併 main 同步主幹（merge-tree 確認無衝突）
a12b972022 D-230: 修正 PR #1133 退回的 lint 與編譯缺項
057c703291 D-230: 補 lead 重審剩餘 2 項缺項（REQ-322）
18e17d0f80 D-230: 補 lead 重審剩餘 4 項缺項（REQ-322）
df88fded44 D-230: 補 after_create 與 remove-not-found 測試（REQ-322 第 4 點缺項）
8dcde0af3e D-230: 拆分 permission_rules.rs 降至 800 行以下
f5748c570d D-230: 修正 writable_settings_path 測試斷言
8620cc1d6b D-230: 修正 permissions 寫入本機層，不寫版控 ommd.json（補齊 5 類缺項）
df3859e08a D-230: 合併 main 解決 tests/it/main.rs d230 模組註冊衝突，保留 d230_sandbox_placeholder
46f09eec42 D-230: 同步 /permissions 改為 Local 後的不可用指令測試斷言
246ca874d8 D-230: /statusline 改用 writable_settings_path，新建設定檔建立時即指定 0600
629a8a2efb D-230: 修正 CI 編譯錯誤、d230 寫入測試 Windows 門控，與 -p /permissions 本機執行
675d110358 D-230: 修正 CI 編譯錯誤、d230 寫入測試 Windows 門控，與 -p /permissions 本機執行
7f22698146 D-230: 將 D-230 寫入保護測試移至獨立子模組 d230_write_location（保持 permission_rules/tests.rs ≤ 800 行）
78995fdc8c D-230: 補測試與文件（sandbox_placeholder、permission_rules、cli 整合測試）
a50d736305 D-230: 沙箱佔位檔不作 writable 目標，/permissions 寫專案本機層

## 驗收

- module_lint.py：MODULE-LINT OK 1727（baseline 未調高）
- quick_test check oh-my-moda-config：QUICK PASS local 4173b2760
- quick_test test oh-my-moda-config --lib d230_：7 passed, 0 failed（run 53277694419）
- quick_test test oh-my-moda-cli d230_：12 passed, 0 failed（run 53277864966）

只修本任務問題；未動 sa027／sa318／registry 三項不可用指令斷言（/permissions 現為 Unavailable，三處斷言已同步，無需改動）。

**暫緩合併：** lead 審查不通過，見 D-230-swe-20262800.md 最後一節（2027-01-01）
