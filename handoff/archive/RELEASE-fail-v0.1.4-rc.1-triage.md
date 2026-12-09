**Task ID:** RELEASE-v0.1.4-rc.1（卡出版）
**From:** release.sh（自動）
**To:** triage（出版阻斷優先，TRIAGE-procedure.md 步驟 0）
**Background:** 出版 v0.1.4-rc.1（main 4aa8dc5，release 分支 release/v0.1.4）失敗：cargo test 失敗（ac1_ac4_read_edit_then_final_answer ac3_edit_ambiguous_old_string_feeds_error_back ac3_edit_missing_old_string_feeds_error_back color_enabled_on_tty_by_default from_pr_number_query_matches_url_tag from_pr_url_query_matches_number_tag ）。部署未變動（仍為 0.1.3）。本版任務：D-005 D-023 SA-011 SA-016 SA-039 SA-049 SA-061 SA-062 SA-063 SA-153 SA-203 SA-204；排除：無。
**Scope:** 派 swe 從 main 開分支修正，經 platform 批次合入 main 後推進器自動重新出版；或請 PM 在 /home/ubuntu/Workspace/oh-my-moda/docs/releases/next.md 的「**排除：**」列出肇事任務，先出其餘部分。release 分支由 release.sh 管理，不要在上面改。
**Evidence（/home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last.log 最後 40 行）：**
```
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_config

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_hooks

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_model

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_skills

running 1 test
test crates/oh-my-moda-skills/src/lib.rs - (line 21) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

all doctests ran in 0.61s; merged doctests compilation took 0.55s
   Doc-tests oh_my_moda_ui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 3 targets failed:
    `-p oh-my-moda-cli --test boot2_tool_loop`
    `-p oh-my-moda-cli --test from_pr`
    `-p oh-my-moda-cli --test sa154_interactive_rendering`
```
**Notes:** 不要載入任何 skill；triage 不自己改程式碼。

## Reply
**AGENTS.md:** hash=83a06094f5672e2f9bd4511d621ca426a4736407, 行數=31
**不需修：** The three failing tests (boot2_tool_loop, from_pr, sa154_interactive_rendering) now pass on main branch (commit 504c034). The failures reported earlier have been resolved, likely by recent changes. No further action required.
