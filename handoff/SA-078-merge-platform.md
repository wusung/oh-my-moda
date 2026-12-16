**Task ID:** SA-078
**PR:** #245 https://github.com/wusung/oh-my-moda/pull/245
**分支：** SA-078-swe-20261549
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261549
**Head：** 4985c66a5db96764270bef78ed5eba1e77451b6b
**標題：** SA-078: 實作 --startup-download 啟動檔案下載
**開立：** task_pr.py 2026-12-17 04:52:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-078
**Branch:** SA-078-swe-20261549
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261549/oh-my-moda
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-swe-20261554.md

## 改動摘要
SA-078 `--startup-download`：首次執行自動下載必要啟動檔案（REQ-021）。

本次修正（PR #245 重推）：
- 根因：commit 5f54fd5e 相對父 cd3f28bc 為空提交；`--startup-download` 程式碼（`startup.rs` 322 行、`default.rs:62-63`、`args.rs:164-166`、`lib.rs:8`、`main.rs:50-51`）與 main `9b50a147` 位元組相同，已進本線；本分支本身無 crates/ 淨增量，故 merge-guard 規則 2 判「crates/ 沒有任何改動（程式碼任務沒有程式碼）」。
- 修正：補寫 `docs/notes/swe/SA-078.md` swe 筆記（新節 `## 2026-12-17 swe-20261554`：結果／根因／教訓），並 commit 產生新 head `4985c66a`；筆記與修正同一個 commit。

## git log --oneline main..HEAD
4985c66a SA-078: 補寫 swe 筆記並修正 PR #245 merge-guard 退回（純文件；--startup-download 實作已佇 main）
5f54fd5e SA-078: 實作 --startup-download 啟動檔案下載（獨立函式，勿擴大 default.rs::run）

## 驗收條件（REQ-021）
- AC-021-01：`ommd --startup-download --print "test"` 資源不存在時下載並顯示 `Startup files downloaded`，返回碼 0。
- AC-021-02：下載失敗回報 `Error: failed to download startup files`，返回碼非 0。
- AC-021-03：模擬網路下載失敗時，重試 3 次後回報錯誤並以非零退出碼結束。
- AC-021-04：下載後 SHA256 與預期值相符；不相符時報錯並不使用該檔案。

## 本機驗證（2026-12-17）
- `cargo check --workspace --tests`：通過（僅 warnings，無錯誤）
- `cargo test --workspace --no-fail-fast`：`startup::tests` 全通過；唯一失敗為 pre-existing 的 `commands::import::tests::build_plan_codex_extracts_model_from_toml`，與 SA-078 無關（Rust 原始碼與 main 位元組相同）
- `python3 -I scripts/py/module_lint.py`：未重跑（本次僅增改非 Rust 筆記檔，crates/ 無變更）

**純文件：** 是（本次 PR 增量僅補寫 docs/notes/swe/SA-078.md，crates/ 無程式碼變更；--startup-download 實作已佇 main 9b50a147）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #245 61294fc3325d46fe3147efcf91b920782ddaef32（pr_merge.py）
