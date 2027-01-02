**Task ID:** SA-195
**PR:** #1240 https://github.com/wusung/oh-my-moda/pull/1240
**分支：** SA-195-swe-20263081
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081
**Head：** 3bf583a458d15ab227873d5628e9448846110450
**標題：** SA-195: Task 工具與持久化（第 1 批）
**開立：** task_pr.py 2027-01-02 15:26:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-195 Task 工具與持久化（第 1 批）— 修正 lead 審查六項缺陷後重推

## 分支與 Worktree
- Task ID：SA-195（swe-20263090）
- 分支：`SA-195-swe-20263081`（從 `main` 開）
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081`
- PR：#1240（重推，不新開）

## 修正內容（逐項回應 lead 審查 `9a18c60dd3`）

1. **四項 Task 工具全註冊**：`agent.rs` `get_ommd_default_tools` 現在註冊 `taskcreate`、`taskget`、`taskupdate`、`tasklist` 四項；`get_tools_by_names` 名稱實例化路徑也認得四項。測試從真實 Agent 工具清單斷言（非直接 `new()`）。
2. **`ENABLE_TASKS=0` 開關**：`OMD_ENABLE_TASKS=0` 或 `CLAUDE_CODE_ENABLE_TASKS=0` 時只保留 `todowrite`，不註冊四項 Task 工具。`taskstore.rs`、`tool/mod.rs`、`agent.rs` 均有實作，並加單元測試與整合測試。
3. **Compact/resume 攜帶 task 清單**：`carry::Live` 新增 `tasks: Vec<Task>` 欄位；`collect_live()` 從 `task_store::env_list_dir()` 讀取清單；壓縮後附回文字新增「Current task list」段落。`tests.rs` 字面補上 `tasks: vec![]` / `Vec::new()`。
4. **跨平台持久化鎖**：`task_store.rs` `with_lock` 用 `#[cfg(unix)]` libc::flock / `#[cfg(not(unix))]` create_new 自旋等待 30 秒，CI windows-build 不再失敗。
5. **CLI sa195_ 整合測試**：`crates/oh-my-moda-cli/tests/it/sa195_task_tools.rs` 新建，本機 stub Messages API，隔離 HOME/sessions/cwd，預設模式寫入 `~/.ommd/tasks/default/1.json`；`OMD_ENABLE_TASKS=0` 不建立任務目錄。`tests/it/main.rs` 字母序登記。
6. **Reply 逐項列「做了／沒做」**：見本 PR 說明與交接單 `## Reply` 區。
7. **文件**：`docs/usage.md` 免權限工具區段以 `taskcreate`/`taskget`/`taskupdate`/`tasklist` 取代 `todowrite`（=0 時回復只保留 `todowrite`）；hook matcher 名稱清單補充四項 Task 工具。

## 驗收條件
- AC-195-03：四項 Task 工具註冊於預設會話 ✅
- AC-195-04：`*=0` 時只保留 todowrite ✅
- AC-195-07：安全清單名稱驗證 ✅
- AC-195-08：持久化（schema_version、tmp＋rename、flock）✅
- AC-195-06 compaction/resume 清單部分：已做（carry::Live 攜帶 tasks）

## 驗證
- `git log --oneline main..HEAD`：
  - `c7b81d0473` SA-195: task_store 加入 AsRawFd 匯入（unix 專屬）
  - `fb6c30439d` SA-195: 修正編譯錯誤（agent.rs 匯入 TodoWrite、compact_carry 改用完整 task_store 路徑）
  - `1f0bc33d4e` SA-195: 修正 task_tools_found_by_name 測試預期（工具名稱為小寫）
  - `cd3ce0186d` SA-195: 修正 sa195_task_tools 整合測試的 Model trait 簽名（與 async_trait 匹配）
  - `8559f9dce8` SA-195: 修正 CLI 測試中 &Path 的多餘 .path() 呼叫
  - `0e64ab3d68` SA-195: CLI 測試 session-id 改為 UUID 格式
  - `3bf583a458` SA-195: docs/usage.md 加入四項 Task 工具到免權限與 hook matcher 清單
  - `7b4dbd9aa0` SA-195: 修正 lead 審查六項（四項 Task 工具全註冊、ENABLE_TASKS=0、compact 攜帶 task 清單、跨平台持久化鎖、cli sa195 整合測試）
- `cargo test -p oh-my-moda-agent --lib`：1767 passed, 0 failed
- `cargo test -p oh-my-moda-agent --test it sa195_`：4 passed, 0 failed
- `cargo test -p oh-my-moda-cli --test it sa195_`：2 passed, 0 failed
- `python3 -I ... module_lint.py`：MODULE-LINT OK 1714

## 沒做項目
- AC-195-06 compaction 與 resume 清單部分：task list 已整合進 `carry::Live` / `collect_live()`，壓縮後附回文字包含「Current task list」段落。此項現已完成。

不合併、不直接 gh、不移除 worktree、不 prompt platform。

**暫緩合併：** lead 審查不通過，見 SA-195-swe-20263081.md 最後一節（2027-01-02）
