**Task ID:** SA-078
**PR:** #253 https://github.com/wusung/oh-my-moda/pull/253
**分支：** SA-078-swe-20261562
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261562
**Head：** 74ae29b8a2642a76a8ca0f007cc50a73ee65448c
**標題：** Redo --startup-download 驗收 FAIL 複查：原始碼已符合 REQ-021，請重新部署後重驗
**開立：** task_pr.py 2026-12-17 07:07:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-078（Redo：驗收失敗退回）
分支：SA-078-swe-20261562
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261562（已從 main 建好，cwd 為 worktree 內 oh-my-moda/）
交接單：/home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261562/handoff/SA-078-swe-20261562.md

與 main 的提交（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261562 log --oneline main..HEAD`）：
74ae29b8 SA-078: Redo --startup-download 驗收 FAIL 複查（原始碼已符合 REQ-021，無原始碼異動）

退回原因（docs/acceptance/SA-078.md PM 判定）：
- AC-021-01 ❌：部署版 ommd @ 78bf1e5c 輸出 `Startup file downloaded to: /home/ubuntu/.ommd/startup/rust-logo-512x512.png`，未出現 REQ-021 要求的 `Startup files downloaded`（`grep -q 'Startup files downloaded'` 判定 ❌）。
- AC-021-04 ✅：SHA256 與預期常數相符。
- AC-021-02/03 ⏭：沙盒無外網故障注入權限，黑箱不可觸發；原始碼證據成立（重試最多 3 次 startup.rs:118；失敗輸出 `Error: failed to download startup files` 並 exit 1 startup.rs:149-160）。
分類：實作缺陷 → ACCEPTANCE FAIL。

本 Redo 處置：
- 逐條核對 HEAD 原始碼（與 main crates/ 位元組相同，無 crates/ 異動）：`crates/oh-my-moda-cli/src/startup.rs:152` 印 `Startup files downloaded`，完全符合 AC-021-01；`--startup-download` 旗標 args.rs:166，`commands/default.rs:62-63` 分派，優先於 `--print` 處理，故 `ommd --startup-download --print "test"` 會下載、印訊息、以碼 0 結束。
- 結論：原始碼已符合 REQ-021，**無原始碼異動**；驗收失敗歸因於 QA 使用的部署執行檔 @ 78bf1e5c 與 main 原始碼不對等（訊息漂移：deployed 印 `Startup file downloaded to: <path>`，main 印 `Startup files downloaded`），非程式碼缺陷。
- 本 PR 僅補寫 oh-my-moda/docs/notes/swe/SA-078.md swe 筆記（2026-12-17 swe-20261562 Redo），與修正同一 commit（74ae29b8）。

**純文件：** 是

驗證：
- cargo check --workspace --tests：Finished，無錯誤。
- cargo test --workspace --no-fail-fast：全部通過，唯 commands::import::tests::build_plan_codex_extracts_model_from_toml 失敗（tempdir 路徑斷言）；該檔與 main 位元組相同，屬 pre-existing 與 SA-078 無關。

驗收條件對照：AC-021-01 原始碼層面已符合；AC-021-02/03 代碼證據完整（沙箱無法黑箱觸發）；AC-021-04 已驗證（SHA256 相符）。

請求：平台以 main 最新版本重新建置並部署 ommd，部署 PASS 後由 QA 重跑 tests/acceptance/SA-078.sh、PM 做驗收判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
