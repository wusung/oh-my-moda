**Task ID:** SA-197
**PR:** #188 https://github.com/wusung/oh-my-moda/pull/188
**分支：** SA-197-swe-20261446
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-20261446
**Head：** 05ca56947c6f3c7f50ae6c41db3b04c756eb3a12
**標題：** Redo session scratchpad 在 session 啟動時建立
**開立：** task_pr.py 2026-12-15 19:10:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-197
**分支:** SA-197-swe-20261446
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-20261446
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-197-swe-20261446.md
**git log --oneline main..HEAD:**
05ca5694 SA-197: Redo session scratchpad 在 session 啟動時建立

## 修正說明（逐條對應退回原因）

驗收檔：oh-my-moda/docs/acceptance/SA-197.md；REQ：oh-my-moda/docs/requirements/sa/REQ-197-scratchpad.md

- AC-197-01（scratchpad 未建立 / 權限非 700）：session 啟動時呼叫 Agent::init_scratchpad() 建立 `<root>/ommd-<uid>/<slug>/<session-id>/scratchpad/`，`ommd-<uid>` 與 scratchpad 目錄皆以 0700 建立，session-id 與 `~/.moda/sessions/<id>` 一致。
- AC-197-02（連續兩 session 相同 / 未分別建立）：每個 session 啟動均以該 session 的 store session-id 建立獨立 scratchpad 目錄，互不覆蓋。
- AC-197-03（OMMD_TMPDIR 自定義未建立；不可寫未降級）：Scratchpad::new 尊重 OMMD_TMPDIR 根目錄；不可寫時列單一 stderr 警告、不 panic、session 照常進行（FR-197-08）。
- AC-197-06（session 退出後 scratchpad 不存在）：scratchpad 在 session 啟動時建立，與 session transcript 同壽命，/exit 後不刪除。
- AC-197-07（symlink ommd-<uid> 未拒絕）：check_uid_root 與建立後 symlink_metadata 驗證，偵測到 symlink 或非本人屬主時拒用並列單一警告，session 繼續。
- AC-197-08（OMMD_DEBUG 未含路徑；system prompt 未注入）：init_scratchpad 在 OMMD_DEBUG=1 時傾印 `ommd: scratchpad: <絕對路徑> (session <id>)`；非 bare 模式透過 scratchpad.prompt_section() 注入含路徑與「勿放交付物」的說明段。
- AC-197-09（--help 無說明）：--help 已列出 SESSION SCRATCHPAD (REQ-197) 與 OMMD_TMPDIR、生命週期說明（無變更）。
- AC-197-11（--bare 旗標不存在 / bare 系統 prompt 注入）：--bare 旗標已存在；bare 模式建立 scratchpad、注入 OMMD_SCRATCHPAD_DIR 與 hook scratchpad_dir，但不注入系統 prompt 說明段（OQ-3：bare＝零額外注入）。

## 腳本修正
- tests/acceptance/SA-197.sh：修正 drive_pty 未匯出 ENV_PY 的缺陷（os.environ["ENV_PY"] 會 KeyError，導致 ommd 根本未被執行、全部 pty 條件誤判為實作缺陷）。

## 驗收條件
AC-197-01/02/03/06/07/08 以 ommd 驗收腳本 SA-197.sh 驗證；AC-197-09 已由 --help 文字滿足；AC-197-04/05 需模型端點與既有 fake model／假 hook 基建（⏭，非本回退阻塞）；AC-197-10 無 Windows CI（⏭，改以單元測試驗證 hash16 穩定性，已在 scratchpad/tests.rs）；AC-197-11 以 --bare 旗標存在且機制照常（不注入 prompt section）驗證。

## 本機驗證
- cargo check --workspace --tests：通過（無錯誤）。
- cargo test --workspace --no-fail-fast：61 個測試區塊全通過，0 失敗。
- scripts/py/module_lint.py：MODULE-LINT OK（agent.rs::run 164->163，已以 --write-baseline 下修基準）。
- 注意：本機受 cargo-gate 限制無法 cargo build 產出執行檔，接受驗收以 CI 所建置的執行檔與 QA 實測為最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #188 9952f051973a0211debaf8a6bb88c801556cc1b2（pr_merge.py）
