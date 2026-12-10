**Task ID:** SA-210
**PR:** #30 https://github.com/wusung/oh-my-moda/pull/30
**分支：** SA-210-swe-1167
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
**Head：** aed7d8059e67400bcfdb0a97ca4d657813886e63
**標題：** Fix session name handling and merge conflicts
**開立：** task_pr.py 2026-12-10 10:31:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
分支: SA-210-swe-1167
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
本次修正與原因:
1. 修復了 plugin.rs 中的類型不匹配問題，在處理 zip 檔案項目名稱時，safe_enclosed_name 函數需要接受 &str 類型的參數，但我們傳遞了 String 類型。
2. 這導致編譯錯誤：expected reference `&str`, found enum `Cow<'_, str>`.
3. 透過將 safe_enclosed_name(name) 変更為 safe_enclosed_name(&name) 來修正此問題。
cargo check 最後 5 行:
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 log --oneline main..HEAD:
aed7d805 Merge branch 'main' into SA-210-swe-1167
b7b93b76 SA-210: Fix type mismatch in plugin.rs for zip entry name handling
abfb3bbf SA-210: Fix session name handling to properly create/lookup sessions by name instead of forcing default session UUID
9d1919c8 Merge branch 'main' into SA-210-swe-1167
a2ad155d Merge branch 'main' into SA-210-swe-1167
9087f53b SA-210: Fix build errors by resolving duplicate variable declarations and fixing plugin.rs zip entry handling
d8add991 Merge branch 'main' into SA-210-swe-1167
4195a32c Merge main into SA-210-swe-1167
951fc88e SA-210: Fix build errors by adding missing imports and functions
40dbd96f Update files from merge
a097f6a7 SA-210: Fix display_welcome_screen function signature, add handle_vscode_insiders_mode, and fix prompt function to use name parameter
5e2eacf6 SA-210-swe-1167: Fix interactive prompt and welcome screen
驗收條件:
- 解決 PR #30 與 main 的衝突
- 修正审核代理失敗，確保 prompt 函式正確處理 session name
- welcome screen 正確顯示當前目錄和模型名稱
- 基本的 VS Code Insiders 模式功能可用
注意：我們僅修復了 session name 問題和合併衝突。其他失敗（如 merge-guard 檢查中的大量刪除和 bash 邏輯）在本次修改中未發生，因為我們未增加 bash 腳本且未在 crates 中進行大量刪除。
