**Task ID:** SA-098
**PR:** #277 https://github.com/wusung/oh-my-moda/pull/277
**分支：** SA-098-swe-20261608
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
**Head：** 344722954ad6c07c13356b9eddb58cf820508bb1
**標題：** SA-098: 重驗 Keybindings PR 檢查（第二輪）
**開立：** task_pr.py 2026-12-17 22:13:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-098
**分支:** SA-098-swe-20261608
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-098-swe-20261632.md

## 本次修正與原因
本輪為 PR #277 第四輪重推（前輪 head 9ab9fdc7，CI lint job=lint 失敗，run 50065067947）。CI lint 步驟 `python3 -I scripts/py/module_lint.py --base <merge-base>` 在 `baseline_growth` 階段失敗：`scripts/module-baseline.json` 將 `interactive.rs::interactive_loop` 基準寫為 277，而該函式在本 branch 與 main 上的 module_lint 實測值為 270；當 main 同項基準為 270（或更低）時，新 baseline 高於 main 基準，違反「基準僅能下修」規則，判 FAIL。

本次修正：`scripts/module-baseline.json` `interactive.rs::interactive_loop` 基準由 277 下修為實測值 270；`settings.rs` 維持 1519（等於實測、低於 main 1529）。未調高任何基準，未引入新違規；`python3 -I scripts/py/module_lint.py` 及 `--base main` 均 MODULE-LINT OK 220、exit 0。補寫 `docs/notes/swe/SA-098.md` `## 2026-12-17 swe-20261632` 節（結果、根因、教訓）。四項 REQ-078 實作缺陷（`modifier_flags` 的 `meta` 歸入 meta 旗標、`KeybindingsIndex::build` 命中保留鍵後 `continue`、`ctrl+ k` 的 `has_plus_space` 警告在解析成功前發出、`run()` 解析失敗僅 `eprintln` 不 `exit(1)`）已於先前 commits 修正並維持不變；本輪不再動工。

## git log --oneline main..HEAD
34472295 SA-098: 修正 PR 檢查失敗（baseline 以 module_lint 實測為準，interactive.rs::interactive_loop 基準由 277 下修為實測值 270）
9ab9fdc7 SA-098: 重推 PR 檢查（baseline 僅下修 settings.rs，還原未異動檔的 interactive_loop）
4d755d86 SA-098: 重驗 PR 檢查並補寫 swe-20261623 筆記
de6990bf SA-098: 修正 PR 檢查失敗（settings.rs baseline 實測值、keybindings 解析失敗不 exit）
c7b2a84a SA-098: 修正 PR 檢查失敗（baseline 還原、meta 修飾鍵、保留鍵 continue、`+` 空白警告）
599952e7 SA-098: 實作 Keybindings（REQ-078）

## 驗收條件
- `cargo check --workspace --tests`：EXIT=0（本機通過）。
- `cargo test --workspace --no-fail-fast`：EXIT=0（本機全部 green；sa201 貼上測試環境失敗與 main 相同，非本任務造成，不在修正範圍）。
- `python3 -I scripts/py/module_lint.py --base main`：exit 0，未引入新違規（本機 MODULE-LINT OK 220）。
- commit 訊息含 SA-098。
