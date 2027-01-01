**Task ID:** D-226
**PR:** #1192 https://github.com/wusung/oh-my-moda/pull/1192
**分支：** D-226-swe-20262814
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262814
**Head：** 28a793e722ffbec36492d357313a45b385b2d80e
**標題：** D-226: 符號連結登記防護跨會話競態（AC-073-44）純文件確認重推
**開立：** task_pr.py 2027-01-01 08:10:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-226 符號連結登記防護跨會話競態（AC-073-44）——PR #1192 重推（修正輪 swe-20262831）

## 摘要
D-226（REQ-073 FR-073-22 D-226a 必修、D-226b；FR-073-23 登記機制）：兩個沙箱命令同時執行時，後啟動的命令不得把已被換掉的符號連結當成原狀還原；專案設定檔（ommd.json、.claude/settings.json、.claude）本身是符號連結時必須受保護，避免藉由連結中的 hook 在沙箱外執行命令。

本輪確認 D-226 登記機制已在主幹完整實作，與此分支內容相同：
- `crates/oh-my-moda-config/src/link_registry.rs`：登記目錄以 passwd 家目錄決定（`getpwuid_r(geteuid())`，不看 `$HOME`），同一 OS 使用者的所有會話讀寫同一份登記；`stable`/`read` 讀設定時以登記目標為準，不跟隨現況連結。
- `crates/oh-my-moda-agent/src/tool/sandbox/registry.rs`：`register` 以 `or_insert_with` 保留最早登記目標（並行以最早為準）；命令結束以 `release` 還原、異常結束由 `recover_links`/`recover` 處理；登記目錄 0700、登記檔 0600、沙箱內登記目錄唯讀並被遮蔽。
- `crates/oh-my-moda-cli/src/args/launch_paths.rs`：啟動時在讀取任何設定之前呼叫 `recover_links()` 與 `register_startup_settings()`，鎖定專案設定檔符號連結的預期目標。

## 分支／worktree
分支：D-226-swe-20262814；Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262814；Head：28a793e722（本輪補交 `docs/notes/swe/D-226.md` 筆記）。

## 派工單與驗收條件
- `/home/ubuntu/Workspace/oh-my-moda/handoff/D-226-verify-fail.md`：失敗項目與修正方向（項 1～5 為實作缺陷；項 6 為本輪 merge-guard FAIL）。
- `/home/ubuntu/Workspace/oh-my-moda/handoff/D-226-merge-platform.md`：PR 紀錄，驗收條件為 FR-073-22（D-226a、D-226b）、FR-073-23、AC-073-43、AC-073-44。

## 本次修正
- `docs/notes/swe/D-226.md` 補寫 `## 2027-01-01 swe-20262831` 筆記：退回項目、根因、教訓。
- crates/ 無程式碼改動：前述實作與測試（`tests/it/d226_sandbox_links.rs`、`tests/it/d226_mount_race.rs`，`sandbox::registry`／`link_registry` 單元測試）皆在主幹；`git diff 4e3ec8cdb49 28a793e722 -- crates/` 空。
- AC-073-44 HOME 分離情境：`a_session_with_another_home_ignores_the_swap`；掛載前競態：`a_directory_replaced_just_before_mounting_stops_the_command`（d226_mount_race.rs）。

## 驗證結果（與此分支 tree 相同，已在主幹驗證）
- `cargo check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli`：通過，無錯誤。
- `cargo test -p oh-my-moda-config --lib link_registry::`：5 passed；`cargo test -p oh-my-moda-agent --lib sandbox::registry::`：4 passed。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK，baseline 未調高。
- 本輪未改動實作程式碼，故未額外跑 cargo；全套由 CI 判定。

## 已知限制（FR-073-22）
執行窗內 ommd 以外程式仍可能看到被換連結；沙箱關閉後對下一會話不處理（D-227b 仍必修、AC-073-41 不放寬）。

**純文件：** 是（crates/ 無程式碼改動，僅補交交接筆記）

`git log --oneline main..HEAD`：
28a793e722 D-226: 補寫 2027-01-01 swe-20262831 修正輪筆記，PR #1192 改為純文件確認重推
526b3d510c D-226: 確認符號連結登記機制（FR-073-23）防護跨會話競態 AC-073-44

**已合入：** PR #1192 1797ba6247c0ea6af8656e0460043e5a431690ff（pr_merge.py）
