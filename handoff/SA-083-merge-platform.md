**Task ID:** SA-083
**PR:** #249 https://github.com/wusung/oh-my-moda/pull/249
**分支：** SA-083-swe-20261557
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261557
**Head：** 574a5e12eb8e6b4a83bbf8272d122b75f02663ad
**標題：** SA-083: 實作 plugin 子命令群
**開立：** task_pr.py 2026-12-17 06:13:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-083
**分支：** SA-083-swe-20261557
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261557（Rust 碼於 oh-my-moda/ 子目錄）

## 本次修正（針對 PR #249 review agent FAIL）
PR #249 review agent FAIL（head d91bc776）：install.rs 以 `display_name`（本地路徑安裝時為目錄名）作為註冊去重鍵並寫入 `InstalledPlugin.name`，但 uninstall.rs/enable.rs/disable.rs 用使用者原始輸入 `p.name == plugin` 查詢。結果 `ommd plugin install ./foo-plugin` 後以 `./foo-plugin` 執行 uninstall/enable/disable 會 PLG_*_NOT_FOUND，外掛無法停用／啟用／移除，違反 FR-063-03／FR-063-05 與 PR 摘要宣稱的「與 enable/disable/uninstall 查詢鍵一致」。

修正：
- crates/oh-my-moda-cli/src/commands/plugin/state.rs：新增 `state::find_plugin(reg, plugin)`，本地路徑以目錄名、其餘以原始字串解析查詢鍵，與 install.rs 的註冊去重鍵（display_name）一致。
- crates/oh-my-moda-cli/src/commands/plugin/uninstall.rs / enable.rs / disable.rs：改用 `state::find_plugin` 共用查詢，移除各自 `p.name == plugin` 比對。
- docs/notes/swe/SA-083.md：追加 `## 2026-12-17 swe-20261560` 筆記（結果／根因／教訓，引用 handoff/SA-083-verify-fail.md 原文）。

僅修退回檔標註的三個檔；details.rs 等未被點名的檔不在此輪動。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261557 log --oneline main..HEAD`：
574a5e12 SA-083: 修正 plugin enable/disable/uninstall 與 install 註冊查詢鍵不一致（本地路徑查詢失敗）
d91bc776 SA-083: 實作 plugin 子命令群（獨立函式，避免擴大既有函式）

## 本機驗收（任務 worktree）
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（唯一失敗 commands::import::tests::build_plan_codex_extracts_model_from_toml 為預先存在 flaky 測試，隔離重跑 3/3 通過，與本次 plugin 改動無關）
- python3 -I scripts/py/module_lint.py：LINT_EXIT=0（MODULE-LINT OK 204，baseline 未變大）

## 驗收條件（REQ-063，維持 PR #249 原條件，本次修正不改變介面）
- AC-063-01：`ommd plugin list` 退出碼 0；空清單輸出 "No plugins installed"
- AC-063-02：install 後 list 顯示 enabled；disable 後變 disabled；enable 後恢復 enabled
- AC-063-03：含語法錯誤的 marketplace.json 執行 validate，輸出錯誤位置並非零退出
- AC-063-04：`ommd plugin init my-test-plugin` 建立 ~/.claude/skills/my-test-plugin/，含合法 manifest
- AC-063-05：uninstall 後 list 不再列出，技能不再載入

**已合入：** PR #249 ab79d432eab79b94eeb8d8eaee2870b1d02cd0f0（pr_merge.py）
