**Task ID:** SA-195
**PR:** #1240 https://github.com/wusung/oh-my-moda/pull/1240
**分支：** SA-195-swe-20263081
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081
**Head：** f2628923cd31d147635df5304f5ab506416d3a0a
**標題：** SA-195 與 main 合併並解決 PR #1240 衝突（swe-20263106）
**開立：** task_pr.py 2027-01-02 17:38:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-195
**分支：** SA-195-swe-20263081（從 main 開）
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-195-swe-20263120.md
**失敗原因：** PR #1240 review agent FAIL（head 31a29970e9）：`task_store::create_task` 在 `with_lock` 之外呼叫 `next_id`，兩行程並行建立 task 會讀到相同 max id，後寫的 rename 會覆蓋前者（違反 NFR-195-03「id 單調遞增且不重複」）；`task_store::env_list_name` 僅讀環境變數，未經 `safe_name` 驗證即交給 `env_list_dir`／`list_dir` 建立路徑，`OMD_TASK_LIST_ID` 含 `../` 會路徑遍歷。另 GitHub runner 環境變數 `*_ENABLE_TASKS` 導致 `task_tools_found_by_name` 誤判回 `[]`，已使該測試不讀取該變數（與 `task_tools_registered_by_default` 一致）。

## 本次修正（swe-20263120）
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/task/task_store.rs`：`create_task` 將 `next_id` 移入 `with_lock` 內，鎖下算 id＋寫檔；`env_list_dir` 在 `ensure_dir` 前以 `safe_name` 驗證環境變數決定的清單名稱，拒絕 `../` 路徑遍歷。
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/task/tests.rs`：新增 `env_list_dir_rejects_path_traversal_name`。
- `oh-my-moda/crates/oh-my-moda-agent/src/agent/tests.rs`：`task_tools_found_by_name` 移除 `OMD_ENABLE_TASKS`／`CLAUDE_CODE_ENABLE_TASKS`，避免 runner 環境變數誤判。
- `docs/notes/swe/SA-195.md`：尾追加 `## 2027-01-02 swe-20263120` 節（結果／根因／教訓）。

## commits（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081 log --oneline main..HEAD`）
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
- AC-195-07：安全清單名稱驗證 ✅（`env_list_dir` 現經 `safe_name`）
- AC-195-08：持久化（schema_version、tmp＋rename、flock）✅（既存，未動）
- AC-195-06 compaction/resume 清單部分：carry::Live 攜帶 tasks ✅（既存；`env_list_dir` 驗證亦適用）

## 驗證
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-agent`：QUICK PASS local f2628923
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent --lib task`：QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53279271988（55 passed，0 failed）

不合併、不直接執行 gh、不移除 worktree、不 prompt platform。

**暫緩合併：** lead 審查不通過，見 SA-195-swe-20263081.md 最後一節（2027-01-02）
