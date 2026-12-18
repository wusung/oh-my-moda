**Task ID:** D-026
**PR:** #305 https://github.com/wusung/oh-my-moda/pull/305
**分支：** D-026-swe-20261676
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-026-swe-20261676
**Head：** af2107eed9e11f0085a8746fc9f3575454530b99
**標題：** D-026: 修復 ommd session 與工作樹 task 對應邏輯
**開立：** task_pr.py 2026-12-18 09:09:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-026：修復 ommd session 與工作樹 task 對應邏輯

## 摘要
SA-204-swe-ommd session/task 不匹配：session 檔案未記錄 task，且恢復 session 時未與實際工作目錄對照，可能在錯誤的工作樹上復用舊 session，導致 ommd 行為異常。本次修復在建立 session 時記錄目前工作目錄的 task，並於 --session-id / --continue / --resume 續用時做 fail-closed 對應驗證，確保 session 檔案的 task 與實際工作目錄一致。

## Task ID
D-026

## 分支
D-026-swe-20261676

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/D-026-swe-20261676/oh-my-moda

## 派工單
/home/ubuntu/Workspace/oh-my-moda/handoff/D-026-swe-20261676.md

## 變更紀錄（git log --oneline main..HEAD）
af2107eed D-026: 修復 ommd session 與工作樹 task 對應邏輯

## 改了哪些檔與原因
- crates/oh-my-moda-agent/src/session_task.rs（新）：task_from_cwd / task_compatible / validate_task_correspondence，從工作目錄推導 task，並做 fail-closed 對應驗證。
- crates/oh-my-moda-agent/src/lib.rs：登記 pub mod session_task（依字母序）。
- crates/oh-my-moda-agent/src/cli_session_store.rs：SessionRecord 新增 task 欄位；建立 session 時寫入目前 task；--continue 僅選 task 相容的 session。
- crates/oh-my-moda-cli/src/session.rs：SessionRecord 新增 task 欄位；建立 session 時寫入目前 task。
- crates/oh-my-moda-cli/src/app.rs：--session-id / --resume 續用既有 session 時 task 不符則錯誤退出；--resume <name> 僅挑選 task 相容的命中；--fork-session 建立的新 session 寫入目前 task。
- crates/oh-my-moda-agent/tests/session_task.rs（新）：驗證 task 推導、對應驗證、SessionRecord 序列化與舊資料相容（測試不碰實作檔）。

## 驗收條件
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：通過（全 workspace 0 失敗，含新增 10 測試）
- commit 訊息含 Task ID D-026，並以 Co-Authored-By: Claude Code <noreply@anthropic.com> 結尾
- 以 task_pr.py 開立本 task PR，PR 紀錄寫 handoff/D-026-merge-platform.md

---

🤖 Generated with [Claude Code](https://claude.com/claude-code)
