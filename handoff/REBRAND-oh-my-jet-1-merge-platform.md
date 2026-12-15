**Task ID:** REBRAND-oh-my-jet-1
**PR:** #155 https://github.com/wusung/oh-my-moda/pull/155
**分支：** REBRAND-oh-my-jet-1-swe-20261384
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384
**Head：** fdce6fcb56c7b6be9228931720cefc0b16f4b609
**標題：** 商標重新命名第一批 oh my moda → oh my jet
**開立：** task_pr.py 2026-12-15 09:18:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** REBRAND-oh-my-jet-1
**Branch:** REBRAND-oh-my-jet-1-swe-20261384
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-swe-20261384.md

## 修正摘要
商標重新命名第一批（oh my moda → oh my jet），歸屬 v0.7.0，與 SA-255 啟動畫面同批；僅改使用者可見商標文字。

## 已變更的檔案
1. `oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`
   - 歡迎框標題 `Welcome to Claude Code!` → `Welcome to oh my jet!`（REQ-249 FR-249-02，不得顯示 Claude Code）
2. `docs/changelog.md`
   - 新增 v0.7.0 重新命名條目

## 不改（第二批，由 lead 評估相容與遷移；舊名稱保留相容期）
crate 名、執行檔名（ommd）、設定目錄、repo 與 worktree 路徑、herdr workspace、skill 名、scripts 內寫死的路徑。

## 驗收
- 產品顯示名稱、歡迎框標題已改為 oh my jet／ommd 相關名稱；不再顯示「Welcome to Claude Code!」。
- `--version` 輸出 `oh-my-moda-cli <version>`（crate 名，第二批不變）；GitHub Release 標題已為 `ommd $TAG`（release.yml），無需改。
- `docs/usage.md` 已全用 `ommd`，無 `oh my moda` / `Welcome to Claude Code` 品牌字串，無需改。
- 不本地編譯、不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree（build／test 由 GitHub Actions 判定）。
- task PR 已開，PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-merge-platform.md 已寫入。
