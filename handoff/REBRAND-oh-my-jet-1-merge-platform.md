**Task ID:** REBRAND-oh-my-jet-1
**PR:** #573 https://github.com/wusung/oh-my-moda/pull/573
**分支：** REBRAND-oh-my-jet-1-swe-20262146
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20262146
**Head：** b66f0c7f3e790c98f1db42ea9f060e5f6e01b57f
**標題：** Redo 商標重新命名（--version / --help / docs/usage.md）
**開立：** task_pr.py 2026-12-21 16:22:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** REBRAND-oh-my-jet-1
**分支:** REBRAND-oh-my-jet-1-swe-20262146
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20262146
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-swe-20262146.md
**git log --oneline main..HEAD:**
b66f0c7f3 REBRAND-oh-my-jet-1: Redo 商標重新命名（--version / --help / docs/usage.md）

## 改了哪些檔與原因

1. `oh-my-moda/crates/oh-my-moda-cli/src/main.rs`
   - `--version` 手動處理，輸出 `<版號> (oh my jet)`（對標 CC `<版號> (Claude Code)`），crate 名與執行檔名 `ommd` 不動（PM 裁決 #3）。
2. `oh-my-moda/crates/oh-my-moda-cli/src/args.rs`
   - `--version` 改為 `action = clap::ArgAction::SetTrue`（boolean flag 不需值），由 main.rs 手動輸出版本；
   - `about` 補 `oh my jet — an AI coding assistant`，`--help` 顯示產品名（PM 裁決 #4）。
3. `docs/usage.md`
   - 檔頂加 `# oh my jet 使用指南`，標題／開頭以 oh my jet 為產品名，註明執行檔維持 `ommd`（PM 裁決 #6；oh-my-moda/docs/usage.md 不列入）。
4. `oh-my-moda/crates/oh-my-moda-cli/tests/version.rs`
   - 更新 `expected_version_line()` 為 `0.1.0 (oh my jet)`，匹配新 `--version` 行為。
5. `docs/notes/swe/REBRAND-oh-my-jet-1.md`
   - 補 `## 2026-12-21 swe-20262146 Redo` 筆記（結果／根因／教訓）。

## 不做的條件（退回檔 / PM 裁決）

- #5 changelog 條目標題、GitHub Release 標題／tag 訊息：屬出版流程（PM 的 RELEASE-NOTES 程序、scripts/release.sh、deploy-ommd.sh），由 lead 轉 coordinator 處理；task PR 不碰 `docs/changelog.md`（已還原至 main 版，未動）。
- crate 名 `oh-my-moda-cli`、執行檔名 `ommd`、設定目錄、repo/worktree 路徑、herdr workspace、skill 名、scripts 內寫死的路徑：第一批不改（第二批由 lead 評估）。

## 驗收條件（PM 裁決 (a) 產品端）

- #3 `--version` 印 `<版號> (oh my jet)` ✅（`0.1.0 (oh my jet)`）
- #4 `--help` 含 oh my jet about 段 ✅
- #6 根目錄 docs/usage.md 標題／開頭以 oh my jet 為產品名 ✅
- #1、#2 歡迎框已由 SA-255 welcome.rs `PRODUCT_NAME = "oh my jet"` 完成，本任務不重複 ✅
- #7 執行檔名維持 `ommd` ✅（未動）
- #8 設定檔前後不變 ✅（未動）

## 測試結果

- `cargo check --workspace --tests`：Finished，0 error（僅既有 warnings）
- `cargo test --workspace --no-fail-fast`：全部目標通過，唯有 `oh-my-moda-agent --lib` 與 `--test auth_status` 的 6 個失敗為 pre-existing（`OMMD_AUTH_TOKEN` vs `OMMD_API_KEY` 環境變數名稱，與本 task 無關，未動）。

**已合入：** PR #573 234e97dddab9b18c9d1451c99cb9f23be965f97c（pr_merge.py）
