**Task ID:** D-067
**PR:** #585 https://github.com/wusung/oh-my-moda/pull/585
**分支：** D-067-swe-20262168
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262168
**Head：** 402edb20dd13ca4b9c62667ea8ddd776180792ef
**標題：** D-067: read／glob／grep 免權限屬性不再繞過工作目錄範圍檢查
**開立：** task_pr.py 2026-12-22 06:33:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-067
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-067-swe-20262168.md

## 問題
PR #572 已合入，但缺陷仍在：default／acceptEdits／plan 下，read／glob／grep 讀工作目錄外仍直接放行。

根因：三個工具的 `requires_permission()` 為 false，`classify_tool` 的 D-095 提早返回先回 `ReadOnly`，D-067 的路徑檢查執行不到。原測試沒抓到，因為單元測試都傳 `requires_permission=true`，而 `loop_with_mode` 沒有登記工具（未登記時預設 true）。

## 修正
- `classify_tool`：read／glob／grep 先做路徑檢查（移到 `scope::classify_read`），再套用免權限規則；其他免權限工具維持 `ReadOnly`。
- Manual／acceptEdits 的提示文字改為 `requested permissions to read from …`（對標 CC）。
- auto、bypassPermissions、allow／deny 規則行為不變。

## 測試
- 新增 `oh-my-moda-config/tests/d067_read_scope_exempt.rs`（5 支）：修正前 2 支 FAIL，修正後全過。
- `loop_with_mode` 登記真的 `ReadTool`：`test_permission_checking` 修正前 FAIL，修正後通過。
- `cargo check --workspace --tests` 通過；`module_lint --base` OK。
- 全量測試（cli 與其餘 crate 分兩組跑）並非全綠，共 8 支失敗：
  - `sa043_permission_prompts` 7 支：還原本次實作檔後同樣失敗，也與 PR #572 CI 的 BASEFAIL 清單相同。
  - `code_review_command_test::d088_code_review_returns_immediately_in_interactive` 1 支：全量並行時失敗一次；單獨重跑該測試檔，修正版 6/6、還原後 3/3 通過，判定為偶發。

## 行為影響
修正生效後，`-p` 未設 prompt handler 時讀工作目錄外會被拒；需要讀取者請設 `permissions.additionalDirectories` 或 allow 規則（`--add-dir` 屬 SA-015）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #585 b804960ecdb63d2e42d695ef4c8a4a134031ab0c（pr_merge.py）
