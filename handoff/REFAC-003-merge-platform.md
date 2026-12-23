**Task ID:** REFAC-003
**PR:** #753 https://github.com/wusung/oh-my-moda/pull/753
**分支：** REFAC-003-swe-20262363
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REFAC-003-swe-20262363
**Head：** 02b6abe5e53d01f58829ddf9296b9fd6804a9665
**標題：** REFAC-003: 拆分 settings.rs（純搬移）
**開立：** task_pr.py 2026-12-24 07:03:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 純搬移，`settings.rs` 拆到 `settings/` 下的新檔，沒有行為改動

- **Task ID：** REFAC-003
- **分支：** REFAC-003-swe-20262363
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/REFAC-003-swe-20262363
- **派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/REFAC-003-swe-20262363.md（L1～L6 完整結果在 Reply）

## 改了什麼
`oh-my-moda-config/src/settings.rs` 由 1,285 行降為 305 行，只留 `mod`／`use`、`Settings` 結構與 `load*`。其餘以腳本依行號切到 11 個新檔，最大 198 行。對外路徑以 `pub use` 維持不變，其他 crate 與測試檔都沒有修改。`scripts/module-baseline.json` 只有下修與刪除。

## 核對結果
- **L1 逐行核對：** 去掉 `mod`、`use` 與可見度修飾後比對非空白行，遺失 0 行、多出 15 行。多出的是 11 行檔頭說明，以及 `impl Settings` 拆檔必要的外殼 4 行。
- **L2 測試清單：** 切檔前後各 3,876 個，`diff` 無輸出。
- **L3 測試：** 3,867 passed、0 failed、9 ignored（併入 main 之前的樹；併入後只跑 `cargo check` 與 doctest，都通過）。
- **L4：** `MODULE-LINT OK 929`。
- **L5：** 沒有新增警告。

## Commit
```
02b6abe5e Merge branch 'main' into REFAC-003-swe-20262363
ceec3f7f6 REFAC-003: 拆分 settings.rs 到 settings/ 下的 11 個檔（純搬移）
```

**已合入：** PR #753 eba9116a6226bedff4ec348d8d76594c25a77b9d（pr_merge.py）
