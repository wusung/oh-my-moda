**Task ID:** D-254
**PR:** #1119 https://github.com/wusung/oh-my-moda/pull/1119
**分支：** D-254-swe-20262791
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-254-swe-20262791
**Head：** 9a22b800809a74d375988b63d294e96d594ffa9f
**標題：** 同時執行的沙箱不再留下空的 .claude 目錄
**開立：** task_pr.py 2026-12-31 23:22:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-254
**分支:** D-254-swe-20262791

多個沙箱命令同時執行時，專案內不再留下空的 `.claude` 目錄。

- 原因：建立 `.claude` 的沙箱先結束時，目錄內還有其他沙箱的佔位檔而刪不掉；後結束的沙箱又不刪別人建立的目錄。
- ommd 建立的目錄加上標記（檔案系統的擴充屬性），最後一個離開的沙箱依標記刪除。
- 使用者原有的空 `.claude` 沒有標記，不會被刪除。目錄內出現使用者的檔案時，目錄保留並移除標記。
- 限制：檔案系統不支援擴充屬性時，維持原來的行為。

## 測試

Commit `9a22b8008`：

- oh-my-moda-agent `--lib`：1677 項通過（run 52986996762）
- oh-my-moda-cli `d226_`：29 項通過（run 52987549004）
- oh-my-moda-cli `sa353_`：18 項通過（run 52988985716）
- oh-my-moda-cli `sa093_`：25 項通過（run 52989384273）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1119 362070d36d17d530e4f3aaa0e65f58b735ac2392（pr_merge.py）
