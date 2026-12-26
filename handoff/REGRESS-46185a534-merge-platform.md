**Task ID:** REGRESS-46185a534
**PR:** #851 https://github.com/wusung/oh-my-moda/pull/851
**分支：** REGRESS-46185a534-rel-swe-20262471
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-46185a534-rel-swe-20262471
**Head：** 34e9ae678fad335db8a63a275c78f00f45c3e15a
**標題：** REGRESS-46185a534: 登記目錄結束時刪除本行程建立的空目錄
**開立：** task_pr.py 2026-12-26 15:20:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
REGRESS-46185a534：SA-088 的 `import codex --dry-run` 在假 HOME 留下 `.local/state/oh-my-moda/active` 空目錄（登記檔已刪，目錄殘留）。

- `active_registry::enroll()` 建立的目錄，結束時只刪除本行程建立且仍為空的目錄（`missing_dirs`／`remove_created_dirs`）。
- 寫入前目錄若被刪除，`register_in` 重試（最多 3 次）。
- 測試：單元測試（`active_registry/tests.rs`）、`d187_registry_dirs` 新增 dry-run 不留 `.local` 的整合測試、`sa104_background_flow` 斷言改為目錄不存在或為空。

本地完整 workspace 測試觀察到 d149 flake：`d149_prompt_typeahead::typed_ahead_yes_never_answers_permission_prompt` 兩次完整執行失敗（等不到第 2 個請求）、單獨 3/3 PASS；依 rel-triage 裁決（handoff/REGRESS-46185a534-rel-swe-20262471-decision.md）交 CI 判定。本 PR 不改該測試。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #851 ac1edac92e3f8255dacb5dbb59b2e44e71267164（pr_merge.py）
