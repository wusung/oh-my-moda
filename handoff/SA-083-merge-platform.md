**Task ID:** SA-083
**PR:** #255 https://github.com/wusung/oh-my-moda/pull/255
**分支：** SA-083-swe-20261564
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564
**Head：** 65e9d7529c9336bf768b64320e67adea4091ab8f
**標題：** 修正 plugin validate/init/uninstall 達標 REQ-063 驗收條件
**開立：** task_pr.py 2026-12-17 09:24:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-083
分支：SA-083-swe-20261564
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-083-swe-20261572.md

git log --oneline main..HEAD：
65e9d752 SA-083: 本地以 CI 參數重驗 head 142de772，並補 swe-20261572 筆記
142de772 SA-083: 解決與 main 的合併衝突並重新驗證（修正 PR #255 退回）
7e76fbc4 SA-083: 修正 plugin validate/init/uninstall 使其達標 REQ-063 驗收條件

改了哪些檔與原因：
- docs/notes/swe/SA-083.md：補 `## 2026-12-17 swe-20261572` 節（結果／根因／教訓；見 handoff/SA-083-verify-fail.md「重驗：PR #255 CI FAIL」原文）。
- 無代碼行為變更：code 與上一輪相同（install.rs 註冊去重與 entry.name 均以 display_name；uninstall/enable/disable 共用 state::find_plugin；查詢鍵與註冊鍵一致）。

本次修正與原因：
- PR #255 CI lint run 49945195548（job=lint）擋下 head 142de772，合入 main 前擋下。
- 本地以 CI 相同參數 `python3 -I scripts/py/module_lint.py --base $(git merge-base HEAD main)` 複現：MODULE-LINT OK 204，僅輸出 SHRINK（baseline 數值高於目前實測，非違規）。
- cargo clippy --workspace：0 error；cargo check --workspace --tests：通過。
- cargo test --workspace --no-fail-fast：僅 3 個與本任務無關的既存失敗（d018 PTY、sa201 PTY、import tempdir 路徑比較；來源檔與 main 相同），不在「只修本任務的問題」範圍，不修。

驗收條件（REQ-063，隔離沙盒以 target/debug/ommd 實測）：
- AC-063-01：`ommd plugin list` 退碼 0，空清單正常輸出「No plugins installed」。✅
- AC-063-02：install 後 list 顯示 enabled；disable 後狀態變 disabled；enable 後復原 enabled（同名狀態機）。✅
- AC-063-03：含語法錯誤的 marketplace.json 執行 `validate <path>`，輸出語法錯誤位置並以非零退出碼結束。✅
- AC-063-04：`ommd plugin init my-test-plugin` 後 `~/.claude/skills/my-test-plugin/` 存在且含合法 manifest。✅
- AC-063-05：`ommd plugin uninstall <name>` 後 list 不再列出，且技能目錄已移除。✅

注意：上述 3 個測試失敗為既存環境失敗，與本改動無關；CI 仍為最終判定。
