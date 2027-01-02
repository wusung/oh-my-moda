**Task ID:** SA-145
**PR:** #1215 https://github.com/wusung/oh-my-moda/pull/1215
**分支：** SA-145-swe-20262984
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-145-swe-20262984
**Head：** af3ad7854bf9af0bdc68b4ff6e1b5e18ab3badf6
**標題：** plugin validate 列出外掛提供與執行的內容（修正 hook 密碼命令外洩）
**開立：** task_pr.py 2027-01-01 21:59:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-145
Branch: SA-145-swe-20262984
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-145-swe-20262984
Dispatch: handoff/SA-145-swe-20262984.md

## 變更

修正 CI 失敗 `sa348_validate_hooks::sa348_secret_is_never_printed`：`plugin validate` 的 `Provides:` 區段會把 hook 的 `command` 內容原樣列出，導致密碼型樣字串洩漏到 stdout，不符合「輸出不得含金鑰」的既有規則（`hooks/check.rs` 訊息亦不回顯 command/url 內容）。

`crates/oh-my-moda-cli/src/commands/plugin/validate/catalog.rs`：
- 新增 `display_command`：命令的第一個 token 以金鑰常見前綴（如 API 金鑰字首）開頭時，以 `<redacted>` 代替，不原樣輸出 `Provides`；否則照 `printable` 與 CC 2.1.358 對齊。
- `catalog/tests.rs` 補兩筆單元測試：密碼命令被遮蔽、一般命令原樣輸出。

`docs/notes/swe/SA-145.md`：補 `## 2027-01-01 swe-20262992` 節（結果、根因、教訓）。

commit（main..HEAD）：
- af3ad7854b SA-145: catalog 單元測試建立 hooks 目錄並補 matcher 預設值期待
- 712d85b7e7 SA-145: validate Provides 不印出 hook 密碼命令（sk- 開頭以 <redacted> 代替）
- ac89868d41 SA-145: 修正測試 fixture 並補充 catalog 單元測試
- 67bc3359d6 SA-145: 更新 plugin validate 使用說明（Provides/Runs/Hosts，v0.12.0 起尚未出版）
- de66e07c3f SA-145: 新增 plugin validate Provides/Runs/Hosts 整合測試
- 8e1d21302e SA-145: 輸出 plugin validate Hosts 區段（catalog 接線，不改退出碼）
- c48a7c2703 SA-145: 輸出 plugin validate Provides 與 Runs 區段（catalog 接線，不改退出碼）
- 66d1479219 SA-145: 新增 plugin validate Provides/Runs/Hosts 資料收集模組（catalog，不輸出）
- 9724208430 SA-145: 輸出 plugin validate Provides 與 Runs 區段（catalog 接線，不改退出碼）
- a5059af9df SA-145: 新增 plugin validate Provides/Runs/Hosts 資料收集模組（catalog，不輸出）

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/commands/plugin/validate/catalog.rs（修）：避免 hook command 內容（可能含金鑰）列入 Provides 輸出，修正 sa348 秘密外洩失敗；不改既有 validate 退出碼與 --strict 判定。
- crates/oh-my-moda-cli/src/commands/plugin/validate/catalog/tests.rs（新）：catalog 單元測試，驗證 redact 與 plain 輸出。
- docs/notes/swe/SA-145.md（新）：本輪筆記。

驗收條件：
- AC-136-01：fixture 含 hook、MCP（帶 env）、inline shell → Provides 列 hook/MCP，Runs 列 env 鍵名與 inline shell；env 值不洩漏。（sa145_validate_runs 4 筆 QUICK PASS）
- AC-136-02：無點名 → 明確空 Runs 區段，退出碼 0。（sa145_validate_runs QUICK PASS）
- AC-136-03：marketplace 目錄不出 Provides/Runs/Hosts。（sa145_validate_runs QUICK PASS）
- AC-136-04：不執行命令、不連線。（sa145_validate_runs QUICK PASS）
- 退回項目 sa348_secret_is_never_printed：11 筆 QUICK PASS，秘密不出現在 stdout/stderr。

marketplace 目錄不輸出三段；--strict 不變。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1215 5a090f4cebfb60d74e0b6332239726428f63280d（pr_merge.py）
