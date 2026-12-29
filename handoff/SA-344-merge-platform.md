**Task ID:** SA-344
**PR:** #994 https://github.com/wusung/oh-my-moda/pull/994
**分支：** SA-344-swe-20262641
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-20262641
**Head：** 39b93e25ba3bf90f5fcba98186b503b37e5bded6
**標題：** ommd purge 刪除已結束的背景工作階段
**開立：** task_pr.py 2026-12-30 01:26:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-344 第 1 批，REQ-069 FR-069-15）

`ommd purge` 也會刪除屬於該專案、已經結束的背景工作階段。以前這些紀錄（含啟動時的 prompt）與輸出會留下。

- 範圍含子目錄；`--all` 刪除全部已結束的背景工作階段。
- 執行中的會保留，列出短 ID 並提示先執行 `ommd stop`。刪除前再檢查一次是否執行中。
- 無法判斷專案的會保留並列出數量，只有 `--all` 會刪除。
- 只刪除背景工作階段目錄內的檔案。紀錄中的輸出檔在別處時，只列出路徑。
- 使用說明更新在 `docs/usage.md`。

## 尚未包含（第 2 批）

`~/.ommd.json` 的專案條目、`trusted-folders`、`tool-results`。

## 測試（GitHub Actions，commit `39b93e25b`）

- cli：`sa344_` 4、`sa089_` 11、`purge` 44、`d155_` 27、`background_mode` 15、`d114_` 63、`d248_` 20 passed
- `src/commands/purge/background/tests.rs` 的 2 項屬 bin 單元測試，由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #994 8572ebe731888ec77348e7cbcdad148a8f224091（pr_merge.py）
