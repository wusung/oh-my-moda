**Task ID:** D-226
**PR:** #1192 https://github.com/wusung/oh-my-moda/pull/1192
**分支：** D-226-swe-20262814
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262814
**Head：** 526b3d510c85be276defff6eb2faaa4d0faf44c6
**標題：** D-226: 符號連結登記機制防護跨會話競態（AC-073-44）
**開立：** task_pr.py 2027-01-01 06:42:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
D-226（安全：兩個沙箱命令同時執行時，後啟動的可能把已被換掉的符號連結當成原狀還原；設定檔本身是連結時沒有保護，可能藉由設定檔中的 hook 在沙箱外執行命令）。

本輪確認 D-226（REQ-073 FR-073-22 D-226a、FR-073-23 登記機制）已在 main 中完整實作，未額外改動實作程式碼；驗收 #44（跨會話符號連結競態）之防護邏輯成立。

## 做法
- `launch_paths.rs:22-23` 在讀取任何設定之前呼叫 `recover_links()` 與 `register_startup_settings()`，於啟動時登記專案設定檔符號連結的預期目標（~/.local/state/ommd/sandbox/links.json）。
- `sandbox/registry.rs` `register` 以 `or_insert_with` 保留最早登記目標（並行以最早登記為準）；命令結束以 `release` 還原、異常結束由 `recover_links` / `recover` 處理。
- `link_registry.rs` `stable`/`read` 讀設定時以登記目標為準，不跟隨現況連結；`registry_home()` 以 passwd 家目錄決定（D-287，不看 HOME），使不同 HOME 的會話讀寫同一份登記。

## 驗證結果（真實輸出）
- `cargo check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli`：通過，無錯誤。
- `cargo test -p oh-my-moda-config --lib link_registry::`：
  ```
  running 5 tests
  test link_registry::tests::records_round_trip_including_odd_names ... ok
  test link_registry::tests::only_private_regular_files_are_trusted ... ok
  test link_registry::tests::malformed_records_are_rejected ... ok
  test link_registry::tests::registered_targets_replace_whatever_is_there_now ... ok
  test link_registry::tests::reading_without_registrations_matches_the_standard_library ... ok
  test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1326 filtered out
  ```
- `cargo test -p oh-my-moda-agent --lib sandbox::registry::`：
  ```
  running 4 tests
  test tool::sandbox::registry::tests::a_damaged_file_is_never_replaced ... ok
  test tool::sandbox::registry::tests::the_earliest_target_wins_until_the_last_user_leaves ... ok
  test tool::sandbox::registry::tests::only_registrations_without_an_owner_are_recovered ... ok
  test tool::sandbox::registry::tests::a_living_sandbox_keeps_its_registration ... ok
  test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1731 filtered out
  ```
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`：`MODULE-LINT OK 1671`，baseline 未調高。

## Commit
`526b3d510c85be276defff6eb2faaa4d0faf44c6`（D-226-swe-20262814，1 file changed, 16 insertions）

## 已知限制（FR-073-22）
1. 執行窗內 ommd 以外程式仍可能看到被換連結，bwrap 無法 Pin 連結本身；2. 沙箱關閉後對下一會話不處理，D-227b 仍必修、AC-073-41 不放寬。
TASKPR OPEN
