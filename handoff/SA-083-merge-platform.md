**Task ID:** SA-083
**PR:** #249 https://github.com/wusung/oh-my-moda/pull/249
**分支：** SA-083-swe-20261557
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261557
**Head：** d91bc776cc08122bbc32a2269fad6cb971585064
**標題：** SA-083: 實作 plugin 子命令群
**開立：** task_pr.py 2026-12-17 05:43:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-083
**分支：** SA-083-swe-20261557
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261557/oh-my-moda
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-083-swe-20261557.md

## 摘要
實作 `ommd plugin` 子命令群（install/list/enable/disable/update/prune/uninstall/validate/details/init，uninstall 另設 `remove` 別名），完整外掛生命週期管理；安裝／移除／驗證等邏輯抽為獨立函式，不擴大既有函式；安裝以 `display_name` 作為註冊去重鍵（與 enable/disable/uninstall 查詢鍵一致，避免重複條目）；註冊採原子式寫入，失敗不遺留半完成狀態；所有錯誤輸出為 `Error: <code> <message>` 機器可解析格式，並以非零退出碼結束。

## 變更檔案
- crates/oh-my-moda-cli/src/args.rs：uninstall 註冊 `#[command(alias = "remove")]`
- crates/oh-my-moda-cli/src/commands/plugin/install.rs：以 display_name 做註冊去重鍵；錯誤碼 PLG_INSTALL_*
- crates/oh-my-moda-cli/src/commands/plugin/uninstall.rs：錯誤碼 PLG_UNINSTALL_*
- crates/oh-my-moda-cli/src/commands/plugin/enable.rs：錯誤碼 PLG_ENABLE_*
- crates/oh-my-moda-cli/src/commands/plugin/disable.rs：錯誤碼 PLG_DISABLE_*
- crates/oh-my-moda-cli/src/commands/plugin/validate.rs：驗證失敗輸出 Error: PLG_VALIDATE，並非零退出
- crates/oh-my-moda-cli/src/commands/plugin/init.rs：建立失敗輸出 Error: PLG_INIT_*，並非零退出

## 驗收條件（REQ-063）
- AC-063-01：`ommd plugin list` 退出碼 0；空清單輸出 "No plugins installed"
- AC-063-02：install 後 list 顯示 enabled；disable 後變 disabled；enable 後恢復 enabled
- AC-063-03：含語法錯誤的 marketplace.json 執行 validate，輸出錯誤位置並非零退出
- AC-063-04：`ommd plugin init my-test-plugin` 建立 ~/.claude/skills/my-test-plugin/，含合法 manifest
- AC-063-05：uninstall 後 list 不再列出，技能不再載入

## 驗證（執行於任務 worktree）
- `cargo check --workspace --tests`：EXIT=0
- `cargo test --workspace --no-fail-fast`：TEST_EXIT=0
- `python3 -I scripts/py/module_lint.py`：LINT_EXIT=0；baseline 內項目未變大

## 提交
d91bc776 SA-083: 實作 plugin 子命令群（獨立函式，避免擴大既有函式）

`git log --oneline main..HEAD`：d91bc776 SA-083: 實作 plugin 子命令群（獨立函式，避免擴大既有函式）
