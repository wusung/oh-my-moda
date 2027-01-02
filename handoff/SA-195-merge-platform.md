**Task ID:** SA-195
**PR:** #1240 https://github.com/wusung/oh-my-moda/pull/1240
**分支：** SA-195-swe-20263081
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081
**Head：** 7950fda5f5c0c06bec85748fd46954f1605f06f2
**標題：** SA-195: 修正預設工具清單斷言，重推 PR #1240（swe-20263132）
**開立：** task_pr.py 2027-01-02 19:22:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-195
**分支：** SA-195-swe-20263081（從 main 開；已 `git merge main`，head cee2fefe9b）
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-195-swe-20263132.md
**失敗原因：** PR #1240 CI NEWFAIL（run 53279557462，head f2628923cd）：預設工具清單以四項 Task 工具取代 `todowrite` 後，`d063_session_binding`、`d084_subagent_tools`、`tool_names::tests::hook_matchers_know_every_builtin_tool`、`sa017_tools::l8_no_flags_*` 五個既有測試斷言失敗；hook matcher `TOOLS` 漏登記四項新工具名稱。

## 本次修正（swe-20263132）

- `oh-my-moda/crates/oh-my-moda-config/src/settings/tool_matcher.rs`：TOOLS 登記 TaskCreate/TaskGet/TaskList/TaskUpdate，避免 hook matcher 對四項新內建工具誤報 unknown（修正 `hook_matchers_know_every_builtin_tool`）。
- `oh-my-moda/crates/oh-my-moda-agent/tests/it/d063_session_binding.rs`：`agent_bind_session_rebinds_todowrite_and_bash` 指定含 todowrite 與 bash 的工具清單（預設不再註冊 todowrite）。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/d084_subagent_tools.rs`：ALL_TOOLS 以 taskcreate/taskget/tasklist/taskupdate 取代 todowrite（19→22 項）。
- `oh-my-moda/crates/oh-my-moda-cli/tests/fixtures/sa017_default_tools_print.txt`、`sa017_default_tools_interactive.txt`：golden 清單同步替換。
- `docs/notes/swe/SA-195.md`：追加 2027-01-02 swe-20263132 筆記節。

## commits（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081 log --oneline main..HEAD`）

cee2fefe9b SA-195: 與 main 合併（swe-20263132）
79e563604e SA-195: 修正預設工具清單以四項 Task 工具取代 todowrite 後的既有測試斷言
f2628923cd SA-195: task_tools_found_by_name 測試移除 *._ENABLE_TASKS 環境變數干擾
f08b846ef7 SA-195: task_store 併鎖 next_id 與 env_list_dir safe_name 驗證（修正 review agent 兩項缺陷）
31a29970e9 SA-195: 與 main 合併並解決 PR #1240 與 main 的衝突（swe-20263106）
3bf583a458 SA-195: docs/usage.md 加入四項 Task 工具到免權限與 hook matcher 清單
0e64ab3d68 SA-195: CLI 測試 session-id 改為 UUID 格式
8559f9dce8 SA-195: 修正 CLI 測試中 &Path 的多餘 .path() 呼叫
cd3ce0186d SA-195: 修正 sa195_task_tools 整合測試的 Model trait 簽名（與 async_trait 匹配）
1f0bc33d4e SA-195: 修正 task_tools_found_by_name 測試預期（工具名稱為小寫）
c7b81d0473 SA-195: task_store 加入 AsRawFd 匯入（unix 專屬）
fb6c30439d SA-195: 修正編譯錯誤（agent.rs 匯入 TodoWrite、compact_carry 改用完整 task_store 路徑）
7b4dbd9aa0 SA-195: 修正 lead 審查六項（四項 Task 工具全註冊、ENABLE_TASKS=0、compact 攜帶 task 清單、跨平台持久化鎖、cli sa195 整合測試）
9a18c60dd3 SA-195: tool_filter 實作迴圈亦需尊重裸名 deny，不復活被排除工具
0b798f0cc2 SA-195: tool_filter 以名稱實例化時需尊重 settings.tools 白名單
4c8c8f70a1 SA-195: 註冊新工具名並修正測試斷言（使 lib 測試綠燈）
94224334d3 SA-195: 修正編譯錯誤（with_lock 泛型、String 錯誤 map 進 anyhow、unsafe set_var、isolated 宏路徑）
4929f7aef3 SA-195: TaskCreate/TaskGet/TaskUpdate/TaskList 工具與持久化（第 1 批）

## 驗收條件（見 handoff/SA-195-merge-platform.md）
- AC-195-03：四項 Task 工具註冊於預設會話 ✅（既存，未動）
- AC-195-04：`*=0` 時只保留 todowrite ✅（既存，未動）
- AC-195-07：安全清單名稱驗證 ✅（env_list_dir 現經 safe_name）
- AC-195-08：持久化（schema_version、tmp＋rename、flock）✅（既存，未動）
- AC-195-06 compaction/resume 清單部分：carry::Live 攜帶 tasks ✅（collect_live 從任務存取處讀取）

## 驗證
- `check oh-my-moda-agent`：QUICK PASS local cee2fefe9b
- `test oh-my-moda-agent --lib task`：QUICK PASS 55 passed，0 failed（run 53288376601）
- `test oh-my-moda-agent d063_session_binding`：QUICK PASS 5 passed，0 failed（run 53288627986）
- `test oh-my-moda-config --lib hook_matchers_know_every_builtin_tool`：QUICK PASS 1 passed，0 failed（run 53289202435）
- `test oh-my-moda-cli d084_subagent_tools`：QUICK PASS 11 passed，0 failed（run 53289372024）
- `test oh-my-moda-cli sa017_tools::l8_no_flags`：QUICK PASS 2 passed，0 failed（run 53289677658）
- `test oh-my-moda-cli sa195_`：QUICK PASS 2 passed，0 failed（run 53289921822）

不合併、不直接執行 gh（經 task_pr.py）、不移除 worktree、不 prompt platform。

**暫緩合併：** lead 審查不通過，見 SA-195-swe-20263081.md 最後一節（2027-01-02）
