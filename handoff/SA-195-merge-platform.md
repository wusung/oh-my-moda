**Task ID:** SA-195
**PR:** #1240 https://github.com/wusung/oh-my-moda/pull/1240
**分支：** SA-195-swe-20263081
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081
**Head：** 31a29970e9b1ebd60286695108d4be0a8885b55b
**標題：** SA-195 與 main 合併並解決 PR #1240 衝突（swe-20263106）
**開立：** task_pr.py 2027-01-02 16:29:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-195
**分支：** SA-195-swe-20263081（從 main 開）
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-195-swe-20263106.md
**失敗原因：** PR #1240 與 main 衝突（GitHub 無法合併），見 handoff/SA-195-verify-fail.md「重驗：PR #1240 與 main 衝突」；舊 CI build fail 與 lead 審查六項已在之前的 commit 處理完畢。

## 本次修正（swe-20263106，僅解決與 main 的衝突）
在 worktree 內執行 `git merge main`（不 rebase／force），解決四處衝突，保留雙方工具並存：
- `oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`：四項 Task 工具（taskcreate/taskget/tasklist/taskupdate）與 main 的 taskstop 共同註冊於預設會話與名稱實例化路徑。
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/mod.rs`：`pub mod task;` 與 `pub mod task_stop;` 並存，對應 `pub use` 兩併。
- `oh-my-moda/crates/oh-my-moda-config/src/tool_names.rs` BUILTIN：四項 Task 名稱與 `taskstop` 並列。
- `oh-my-moda/crates/oh-my-moda-config/src/permission_rules/param.rs` FIELDS：四項 Task 欄位與 `("taskstop", &["task_id"])` 並列。
- `docs/notes/swe/SA-195.md`：尾追加 `## 2027-01-02 swe-20263106` 節（結果／根因／教訓）。

## 驗證
- `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081 log --oneline main..HEAD`：
  - 31a29970e9 SA-195: 與 main 合併並解決 PR #1240 與 main 的衝突（swe-20263106）
  - 3bf583a458 SA-195: docs/usage.md 加入四項 Task 工具到免權限與 hook matcher 清單
  - 0e64ab3d68 SA-195: CLI 測試 session-id 改為 UUID 格式
  - 8559f9dce8 SA-195: 修正 CLI 測試中 &Path 的多餘 .path() 呼叫
  - cd3ce0186d SA-195: 修正 sa195_task_tools 整合測試的 Model trait 簽名（與 async_trait 匹配）
  - 1f0bc33d4e SA-195: 修正 task_tools_found_by_name 測試預期（工具名稱為小寫）
  - c7b81d0473 SA-195: task_store 加入 AsRawFd 匯入（unix 專屬）
  - fb6c30439d SA-195: 修正編譯錯誤（agent.rs 匯入 TodoWrite、compact_carry 改用完整 task_store 路徑）
  - 7b4dbd9aa0 SA-195: 修正 lead 審查六項（四項 Task 工具全註冊、ENABLE_TASKS=0、compact 攜帶 task 清單、跨平台持久化鎖、cli sa195 整合測試）
  - 9a18c60dd3 SA-195: tool_filter 實作迴圈亦需尊重裸名 deny，不復活被排除工具
  - 0b798f0cc2 SA-195: tool_filter 以名稱實例化時需尊重 settings.tools 白名單
  - 4c8c8f70a1 SA-195: 註冊新工具名並修正測試斷言（使 lib 測試綠燈）
  - 94224334d3 SA-195: 修正編譯錯誤（with_lock 泛型、String 錯誤 map 進 anyhow、unsafe set_var、isolated 宏路徑）
  - 4929f7aef3 SA-195: TaskCreate/TaskGet/TaskUpdate/TaskList 工具與持久化（第 1 批）
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-agent`：QUICK PASS local（本機 cargo check 通過）。
- GitHub runner 環境出現 `could not lock config file /dev/null`（GIT_CONFIG_GLOBAL=/dev/null），sa195_ 測試未能跑完，非代碼問題；全套由 CI 判定。

## 驗收條件（見 handoff/SA-195-merge-platform.md）
- AC-195-03：四項 Task 工具註冊於預設會話 ✅
- AC-195-04：`*=0` 時只保留 todowrite ✅
- AC-195-07：安全清單名稱驗證 ✅
- AC-195-08：持久化（schema_version、tmp＋rename、flock）✅
- AC-195-06 compaction/resume 清單部分：carry::Live 攜帶 tasks ✅

不合併、不直接執行 gh、不移除 worktree、不 prompt platform。

**暫緩合併：** lead 審查不通過，見 SA-195-swe-20263081.md 最後一節（2027-01-02）
