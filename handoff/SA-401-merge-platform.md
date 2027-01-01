**Task ID:** SA-401
**PR:** #1212 https://github.com/wusung/oh-my-moda/pull/1212
**分支：** SA-401-swe-20262909
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-401-swe-20262909
**Head：** 66d1b17019edb5da7223a67cdee084d9e7bc715b
**標題：** 顯示、複製、通知偏好設定鍵的讀取與驗證（REQ-338）
**開立：** task_pr.py 2027-01-01 14:43:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-401
分支：SA-401-swe-20262909（已從 main 建立，worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-401-swe-20262909）
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-401-swe-20262909.md
git log --oneline main..HEAD：
66d1b17019 SA-401: 顯示、複製、通知偏好設定鍵的讀取與驗證（REQ-338）

改了哪些檔與原因：
- crates/oh-my-moda-config/src/settings/display_interaction.rs（新增）：17 個顯示／複製／通知偏好設定鍵的 NOT_APPLICABLE 清單與說明（REQ-338 FR-338-05）。
- crates/oh-my-moda-config/src/settings.rs：新增 17 個頂層設定鍵欄位（auto_scroll_enabled、max_prose_width、spellcheck 等）、Default 值、pub mod display_interaction（REQ-338 FR-338-01）。
- crates/oh-my-moda-config/src/settings/from_file.rs：鍵級降級解析，型別錯誤退回預設，不 fail-closed、不使整個設定檔失效（REQ-338 FR-338-02，依 REQ-011）。
- crates/oh-my-moda-cli/tests/it/sa401_display_settings.rs（新增）：AC-338-01、02、05、06 整合測試。
- crates/oh-my-moda-cli/tests/it/main.rs：依字母序登記 mod sa401_display_settings。
- docs/usage.md：增加顯示／複製／通知偏好設定鍵不適用清單（標「v0.12.0 起，尚未出版」）。
- docs/notes/swe/SA-401.md（新增）：SWE 筆記。

驗收條件（REQ-338 AC-338-01、02、05、06）：
- AC-338-01：全部鍵型別正確 → 載入成功，無「did not load」訊息。
- AC-338-02：autoScrollEnabled 型別錯誤 → 依 REQ-011 鍵級降級，整個設定檔仍生效（以權限規則 deny 為對照證據），不 fail-closed。
- AC-338-05：未實作鍵全部設為非預設值，載入成功且與未設定等價。
- AC-338-06：未實作鍵不出現在 /config（ommd 尚未實作 /config，全部 17 鍵列於 NOT_APPLICABLE）。

**純設定：** 是（僅新增設定鍵的讀取與驗證，不新增任何對應功能，不新增 UI/行為）

Co-Authored-By: Claude Code <noreply@anthropic.com>
