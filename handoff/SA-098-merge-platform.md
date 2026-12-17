**Task ID:** SA-098
**PR:** #277 https://github.com/wusung/oh-my-moda/pull/277
**分支：** SA-098-swe-20261608
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
**Head：** 6b0cea7910c978b2f4720813c46ed03a5e2e39ef
**標題：** SA-098: 重驗 Keybindings PR 檢查（第二輪）
**開立：** task_pr.py 2026-12-17 22:42:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-098
**分支:** SA-098-swe-20261608
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-098-swe-20261636.md

## 本次修正與原因
本輪為 PR #277 第六輪重推（前輪 head 34472295，CI lint job=lint 失敗，run 50072932452）。本機完整重驗：
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 220，exit 0（未引入新違規）。
- `python3 -I scripts/py/module_lint.py --base main`：exit 0（baseline 僅下修，未調高任何基準）。
- `cargo check --workspace --tests`：EXIT=0。
- `cargo test --workspace --no-fail-fast`：全部 green，唯 sa201_paste_collapse 環境失敗（與 main 相同，非本任務，不在修正範圍）。

四項 REQ-078 實作缺陷（`modifier_flags` 的 `meta` 歸入 meta 旗標、`KeybindingsIndex::build` 命中保留鍵後 `continue`、`ctrl+ k` 的 `has_plus_space` 警告在解析成功前發出、`run()` 解析失敗僅 eprintln 不 exit(1)）已於先前 commits 修正並維持；baseline settings.rs 1519（等於實測、低於 main 1529）、interactive_loop 270（等於實測、低於 main 277）均未調高任何基準，未引入新違規。本輪無程式碼變更，僅補寫 docs/notes/swe/SA-098.md `## 2026-12-17 swe-20261636` 節（結果、根因、教訓）。

## git log --oneline main..HEAD
6b0cea79 SA-098: 本機驗證皆通過，補寫 swe-20261636 筆記（無程式碼變更）
34472295 SA-098: 修正 PR 檢查失敗（baseline 以 module_lint 實測為準，interactive.rs::interactive_loop 基準由 277 下修為實測值 270）
9ab9fdc7 SA-098: 重推 PR 檢查（baseline 僅下修 settings.rs，還原未異動檔的 interactive_loop）
4d755d86 SA-098: 重驗 PR 檢查並補寫 swe-20261623 筆記
de6990bf SA-098: 修正 PR 檢查失敗（settings.rs baseline 實測值、keybindings 解析失敗不 exit）
c7b2a84a SA-098: 修正 PR 檢查失敗（baseline 還原、meta 修飾鍵、保留鍵 continue、`+` 空白警告）
599952e7 SA-098: 實作 Keybindings（REQ-078）

## 驗收條件
- `cargo check --workspace --tests`：EXIT=0（本機通過）。
- `cargo test --workspace --no-fail-fast`：sa201_paste_collapse 環境失敗與 main 相同，非本任務造成，不在修正範圍；其餘全部 green。
- `python3 -I scripts/py/module_lint.py --base main`：exit 0，未引入新違規（本機 MODULE-LINT OK 220）。
- commit 訊息含 SA-098。
