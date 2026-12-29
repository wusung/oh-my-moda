**Task ID:** SA-348
**PR:** #948 https://github.com/wusung/oh-my-moda/pull/948
**分支：** SA-348-swe-20262577
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262577
**Head：** eeef0cc703db36522c5984546efe9bab70b1f5b9
**標題：** SA-348: 執行外掛附的 hook（批次 1b）
**開立：** task_pr.py 2026-12-29 07:59:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-348
**分支：** SA-348-swe-20262577
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262577
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-swe-20262582.md
**本次修正：** `eeef0cc70`，`sa134_plugin_install_git::https_and_ssh_install_with_json` 的整段比對補上 `,"hooks":{}`（裁決 10 的 `install --json` 欄位）。產品碼未改。筆記寫於 `docs/notes/swe/SA-348.md`。

**前次 review FAIL（`handoff/SA-348-verify-fail.md` 第一段）的裁決**：退回理由不成立（輸入外層還有一層 `hooks`，事件名為 `hooks`），不改 `check.rs`。刪除 d201 端對端測試與加註解已在 `2e926f653`。

**`git log --oneline main..HEAD`**
```
eeef0cc70 SA-348: sa134 install --json 整段比對補 hooks 欄位；筆記
e393da919 SA-348: e9 停用指令使用登錄名稱（目錄名 e9-disable-plugin）
799a3a5cc SA-348: e9 診斷改為單行 assert_eq 訊息（CI 摘要才會保留）
... （共 29 個 commit）
```

**測試（GitHub quick_test，同一分支）**
- `cli sa134_`：6 passed（run 52409944366）
- `cli d201_`：9 passed（run 52410591698）
- `cli d177_`：12 passed（run 52410883238）
- `cli sa348_`：53 passed（run 52411672736）
- `agent --lib hooks::check`：22 passed（run 52411971551）
- `cli plugin`：134 passed、4 failed（run 52411212129），4 項見下節

**已知未通過項：`cli plugin` 4 項（quick runner 缺 socat）**
- `d263_plugin_placeholders::validate::manifest_from_plugin_init_passes`
- `d267_plugin_validate::root_manifest_is_checked_with_a_location_warning`
- `d267_plugin_validate::root_manifest_is_ignored_when_the_standard_one_exists`
- `d267_plugin_validate::valid_values_pass_silently`

原因：quick runner 沒有 socat，stderr 多出 `ommd: warning: sandbox unavailable … 找不到 socat` 一行，這 4 項斷言 stderr 為空。run 52411212129 的 stderr 只多出該警告行。同樣 4 項在 PR #948 前一版 `e393da919` 的完整 CI 全部 PASS（該環境有 socat）。`eeef0cc70` 只改 `sa134` 測試與筆記，不影響這 4 項。依 lead 裁決（`handoff/SA-348-swe-20262582.md` 最後一節）接受為 quick runner 環境問題，不修改 d263／d267；quick runner 補裝 socat 由 coordinator 的 `pr/quick-test-socat` 處理。以完整 CI 判定。

**驗收條件**：見 `handoff/SA-348-merge-platform.md`（E1～E13 對應的測試清單與裁決 1～14）。

**未做項目**（見上一版 PR 說明，未變）：批次 4（FR-311-14）、`/reload-plugins`、managed 強制啟用外掛；`if` 欄位忽略（警告）；外掛 hook 的 `Interrupt` 只驗證 SIGINT 管道。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
