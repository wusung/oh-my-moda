**Task ID:** D-096
**PR:** #527 https://github.com/wusung/oh-my-moda/pull/527
**分支：** D-096-swe-20262049
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-096-swe-20262049
**Head：** 9476bd8a692218c4397c850caf255c04ca50f2f3
**標題：** D-096: settings 各層逐鍵深合併（user→project→local→CLI→managed）
**開立：** task_pr.py 2026-12-21 01:45:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-096
**分支：** D-096-swe-20262049
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-096-swe-20262049

## 本次修正（swe-20262070，2026-12-21）

- 退回原因：PR #527 review 判 FAIL；`OMMD_SETTINGS_FILE`（CLI／自訂設定層）只做「檔案不存在」警告，未被納入 `layer_merge::load_file_layers` 的逐層深合併；使用者指定的該設定檔不會生效，違背合併單所列「層級低→高 … → ./.claude/settings.local.json → OMMD_SETTINGS_FILE／--settings；managed 最高」的設計（改動摘要第 32 點）。
- 另發現交付 diff 檔結構瑕疵：`docs/notes/swe/D-096.md` 與 `oh-my-moda/docs/notes/swe/D-096.md` 作為新檔出現兩次（兩個不同 blob），以此 diff 打補丁會於第二次新增同一檔案時失敗。

處置：
- `crates/oh-my-moda-config/src/settings/layer_merge.rs`：`load_file_layers` 改為單純將所有非 managed 層（含 `custom`/`OMMD_SETTINGS_FILE`，經 `candidate_settings_paths` 併入）低→高深合併；`OMMD_SETTINGS_FILE`/`--settings` 壓在檔案層頂端（managed 仍由 `merge_and_validate` 最高處理）；移除僅發不存在警告的區塊。
- `git rm oh-my-moda/docs/notes/swe/D-096.md`：移除重複 blob。
- `docs/notes/swe/D-096.md`：追加 `## 2026-12-21 swe-20262070` 筆記（結果、根因、教訓）。
- `git merge main`（不 rebase）：解與 main 的衝突；main 現為 HEAD 祖先。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-096-swe-20262049 log --oneline main..HEAD`：

```
9476bd8a6 D-096: OMMD_SETTINGS_FILE 納入 layer_merge 逐層深合併；移除重複筆記檔
60d8140e2 Merge branch 'main' into D-096-swe-20262049
1004f6bc8 Merge origin/main into D-096-swe-20262049（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
782350a94 D-096: 合併 main 解 module-baseline.json 衝突（settings.rs 依合併後實測 1371 下修）
450267c0e D-096: settings 各層逐鍵深合併（user→project→local→CLI→managed）
```

本機驗證：
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 481`（baseline 無需下修；`git diff main -- scripts/module-baseline.json` 只動本任務項目）。
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：4 個 target 失敗，皆為環境/既有缺陷，與本任務 `settings/layer_merge` 無關（不讀檔案的 `Settings::default()` 測試、無分類器伺服器、無憑證、mock 伺服器），不在此單修改；已在 PR 說明說明。

驗收條件（D-096-merge-platform.md）：非 managed 層逐鍵深合併（user→project→local→CLI→managed）、managed 最高；各層分段解析並剔除壞欄位；整檔語法錯誤 fail-closed 僅略過該層；`fallbackModel` 整體取代；`settings.local.json` 標為 `local` 層、受 `OMMD_SETTING_SOURCES` 的 `local` 控制；`/permissions` 列出所有層；safe mode 不載入任何層；`scripts/module-baseline.json` 依合併後實測下修；新增 `settings/layer_merge/tests.rs` 9 項單元測試；未動 `mcpjson_choices.rs`；無 scripts／hooks／憑證／巢狀重複目錄／備份暫存檔問題。

範圍外事項（不實作，已在原 PR 說明逐條說明）：managed 層的一般純量（如 model.name）在 file 層存在時仍不覆蓋（沿用 `merge_and_validate` 現行行為）；SA-087/SA-088/SA-095/SA-153/SA-172/SA-204/SA-272 等未隔離 HOME 的驗收腳本，由 qa 評估是否改為暫存 HOME。

退回檔無「屬其他任務」條件，無未做項目。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #527 cd05351472b551abb9d730f1962306cfb17bd3e0（pr_merge.py）
