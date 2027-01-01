**Task ID:** SA-401
**PR:** #1212 https://github.com/wusung/oh-my-moda/pull/1212
**分支：** SA-401-swe-20262909
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-401-swe-20262909
**Head：** 3deda286f7f7ee6d2b2416bbd062ae9a0d0f582a
**標題：** 顯示、複製、通知偏好設定鍵的讀取與驗證（REQ-338）
**開立：** task_pr.py 2027-01-01 18:22:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-401
分支：SA-401-swe-20262909（worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-401-swe-20262909）
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-401-swe-20262909.md

本次修正與原因：
- PR #1212 CI lint 失敗（run 53102243159，job=lint）：module_lint 規則「單一函式 ≤ 100 行」，本輪新增的 17 個 REQ-338 鍵解析寫在 settings/from_file.rs::from_obj 內，使函式長 102 行，超出 100 行上限（新違規）。修正：將 17 個鍵的解析抽出為獨立輔助函式 `parse_display_interaction`，`from_obj` 縮至 ≤ 100 行；不改動 Settings 結構體。本機 cargo check 通過，module_lint MODULE-LINT OK。
- PR 與 main 衝突（退回原因：衝突）：已在 worktree 內 `git merge main` 解決 tests/it/main.rs 衝突（保留 mod sa401_display_settings，字母序置於 sa396 之後、sa403 之前），並提交合併。
- 僅修本任務問題；未碰其他任務。

git log --oneline main..HEAD：
3deda286f7 SA-401: 修 CI lint 失敗（from_obj 超過 100 行上限）
03053436af SA-401: 合入 main 解決 PR #1212 分支衝突（tests/it/main.rs）
66d1b17019 SA-401: 顯示、複製、通知偏好設定鍵的讀取與驗證（REQ-338）

驗收條件（REQ-338 AC-338-01、02、05、06）：
- AC-338-01：全部鍵型別正確 → 載入成功，無「did not load」訊息。
- AC-338-02：autoScrollEnabled 型別錯誤 → 依 REQ-011 鍵級降級，整個設定檔仍生效，不 fail-closed。
- AC-338-05：未實作鍵全部設為非預設值，載入成功且與未設定等價。
- AC-338-06：未實作鍵不出現在 /config（ommd 尚未實作 /config，全部 17 鍵列於 NOT_APPLICABLE）。

相關測試（GitHub quick_test QUICK PASS）：
- oh-my-moda-config lib from_file：9 passed
- oh-my-moda-cli it sa401_display_settings（AC-338-01、02、05、06）：6 passed

純設定：是（僅新增設定鍵的讀取與驗證，不新增任何對應功能，不新增 UI/行為）

Co-Authored-By: Claude Code <noreply@anthropic.com>
