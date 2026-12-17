**Task ID:** SA-098
**PR:** #277 https://github.com/wusung/oh-my-moda/pull/277
**分支：** SA-098-swe-20261608
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
**Head：** 9ab9fdc76b28580a8e4fc6e61df22c8d482cbed0
**標題：** SA-098: 重驗 Keybindings PR 檢查（第二輪）
**開立：** task_pr.py 2026-12-17 21:34:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-098
**分支:** SA-098-swe-20261608
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-098-swe-20261623.md

## 本次修正與原因
本輪為 PR #277 第三輪重推（前輪 head 4d755d86 CI lint job=lint 失敗）。SA-098-verify-fail.md 列之四項實作缺陷（`modifier_flags` 的 `meta` 映錯修飾鍵；`KeybindingsIndex::build` 命中保留鍵無 `continue` 仍入索引；`ctrl+ k` 的 `has_plus_space` 警告因 `split_whitespace` 先 invalid_key 略過導致警告不可達；`commands/keybindings.rs` run() 解析失敗仍 `exit(1)`），以及 baseline 誤將未異動檔的 `interactive.rs::interactive_loop` 由 277 下修為 270，皆於先前 commits (599952e7/c7b2a84a/de6990bf) 已修正；本輪僅將 baseline 還原 `interactive_loop` 為主線值 277，settings.rs 維持工具實測值 1519，未調高任何基準，未引入新違規。補寫 `docs/notes/swe/SA-098.md` `## 2026-12-17 swe-20261628` 節（結果、根因、教訓），與修正同一 commit。

## git log --oneline main..HEAD
9ab9fdc7 SA-098: 重推 PR 檢查（baseline 僅下修 settings.rs，還原未異動檔的 interactive_loop）
4d755d86 SA-098: 重驗 PR 檢查並補寫 swe-20261623 筆記
de6990bf SA-098: 修正 PR 檢查失敗（settings.rs baseline 實測值、keybindings 解析失敗不 exit）
c7b2a84a SA-098: 修正 PR 檢查失敗（baseline 還原、meta 修飾鍵、保留鍵 continue、`+` 空白警告）
599952e7 SA-098: 實作 Keybindings（REQ-078）

## 驗收條件
- `cargo check --workspace --tests`：EXIT=0（本機通過）。
- `cargo test --workspace --no-fail-fast`：除預先環境失敗的 sa201 貼上測試外全部目標 green（該失敗與 main 相同，非本任務造成，不在修正範圍）。
- `python3 -I scripts/py/module_lint.py --base main`：exit 0，未引入新違規。
- commit 訊息含 SA-098。
