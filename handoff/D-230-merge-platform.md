**Task ID:** D-230
**PR:** #1133 https://github.com/wusung/oh-my-moda/pull/1133
**分支：** D-230-swe-20262800
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
**Head：** 9d9f719e56f054317a2268138cf5f91d5f824a18
**標題：** D-230: /permissions 寫入本機層，不寫版控 ommd.json（補 lead 重審剩餘 2 項缺項）
**開立：** task_pr.py 2027-01-02 13:22:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-230 PR #1133 重推，修正 CI 與 review 退回缺項（2027-01-02）。

Task ID：D-230
分支：D-230-swe-20262800
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-230-swe-20263077.md
驗收條件：PR #1133 CI 綠燈、review agent 通過，合入 main 前不再擋下。

## 本次修正與原因

修正 head 057c703291 的兩項退回缺項（見 handoff/D-230-verify-fail.md）：

1. CI lint FAIL（run 53243724351，job=lint）：
   `oh-my-moda/crates/oh-my-moda-config/src/permission_rules.rs::add_rule_to_file`
   103 行超過 100 行上限。抽出 `reject_links` helper，把 add_rule_to_file 與
   remove_rule_from_file 中重複的符號連結／`.claude/` 目錄符號連結檢查
   合併呼叫；add_rule_to_file 由 103 行縮至 89 行，module-lint 回復 OK，
   baseline 未調高。
2. review agent FAIL：`oh-my-moda/crates/oh-my-moda-config/src/permission_rules/destination.rs`
   呼叫 `dirs::home_dir()` 但未匯入 `dirs`，config crate lib 與 CLI 整合測試
   皆無法編譯。補上 `use dirs;`。

此外以 `git merge main` 同步主幹（merge-tree 確認無衝突）；PR diff 不變，
`main..HEAD` 僅含本任務 14 筆 commit。

## git log --oneline main..HEAD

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

- module_lint.py：MODULE-LINT OK（baseline 未調高）
- quick_test check oh-my-moda-config：QUICK PASS local（cargo check --tests 編譯通過）
- quick_test test oh-my-moda-config --lib d230：7 passed, 0 failed
- quick_test test oh-my-moda-cli d230_sandbox_placeholder：12 passed, 0 failed

只修本任務問題；未動 sa027／sa318／registry 三項不可用指令斷言（/permissions
現為 Unavailable，三處斷言已同步，無需改動）。

**暫緩合併：** lead 審查不通過，見 D-230-swe-20262800.md 最後一節（2027-01-01）
