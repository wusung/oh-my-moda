**Task ID:** SA-081
**PR:** #208 https://github.com/wusung/oh-my-moda/pull/208
**分支：** SA-081-swe-20261486
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-081-swe-20261486
**Head：** 13b266a8558593fd894d4a919846039a6a5d2588
**標題：** SA-081 Fork session
**開立：** task_pr.py 2026-12-16 17:24:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-081 Fork session

Task ID: SA-081
分支：SA-081-swe-20261486
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-081-swe-20261486/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-081-swe-20261489.md
需求：REQ-061-fork-session.md（AC-061-01 / AC-061-02 / AC-061-03）

git log --oneline main..HEAD:
13b266a8 SA-081: 實作 --fork-session（分叉會話），修復 --resume <name> 不分叉與歷史未持久化缺失

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/app.rs：--fork-session 與 --resume <id|name> / --continue 併用時建立新 session ID，完整複製原會話對話歷史，原會話維持不變；未搭配 --resume/--continue 時印出 Warning 並不分叉。補齊 --resume <name> 唯一命中分支的分叉邏輯（FR-061-01）；將分叉歷史持久化到新會話 .messages.jsonl（原先僅寫記憶體緩衝，attach_history 讀不到，違反 FR-061-03）；四處重複分叉區塊合併為 fork_session / fork_copy_history 輔助函式（app.rs 862→710 行，async_main 756→585 行，消除 module-lint 新違規）。
- oh-my-moda/crates/oh-my-moda-cli/tests/fork_session.rs：新增，驗證 AC-061-01（原 id 與新 id 並存，新會話含 A、B 兩則）、AC-061-02（原會話歷史不含分叉內容）、AC-061-03（未搭配 --resume/--continue 印出 Warning，不分叉）。
- docs/notes/swe/SA-081.md：新增 swe 筆記（結果、根因、教訓）。
- scripts/module-baseline.json：下修 app.rs::async_main 與相關基準值。

驗收：
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：通過（exit=0，無失敗；fork_session 3 測試皆 pass）
- scripts/py/module_lint.py：MODULE-LINT OK

純文件：否
