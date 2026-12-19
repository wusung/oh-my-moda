**Task ID:** SA-095
**PR:** #416 https://github.com/wusung/oh-my-moda/pull/416
**分支：** SA-095-swe-20261878
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261878
**Head：** 3a6e746bf8125b740614292e98698527f7e42650
**標題：** SA-095: /copy slash command and write-file logic
**開立：** task_pr.py 2026-12-20 02:38:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-095：/copy 補齊 REQ-095（Redo）

**背景**：驗收 FAIL（docs/acceptance/SA-095.md：AC-095-01/02/04 ❌、03/05 ⏭）。查證：`/copy` 已於 d31b15be2 進 main 並分派於 `slash_commands.rs`，QA 腳本以 `-p` 自然語言提示驅動模型，無法觸發 slash 指令；但既有實作與 REQ-095 有實際缺口，本 PR 修正。

**缺口與修正**（crates/oh-my-moda-agent/src/copy_command*）
| REQ | 既有行為 | 本 PR |
|---|---|---|
| FR-095-02 | 有程式碼圍欄時忽略引用；只認 ```；只取第一段引用 | 圍欄（```／~~~，同字元結束、長度 ≥ 開頭）與所有引用段依文件順序列入；Esc／空行／q 取消 |
| FR-095-03 | `w` 只能寫整則 | `w [編號] [路徑]` 寫目前選取；無路徑時詢問，Enter 採 `<cwd>/ommd-copy-<N>.md`（不覆蓋既有檔）；回報絕對路徑 |
| FR-095-04 | 剪貼簿失敗時自動落檔（未提示 w） | 提示「輸入 w [路徑] 改寫入檔案」，拒絕則回報未複製、剪貼簿未變更 |
| 剪貼簿 | xclip／pbcopy／clip | pbcopy、wl-copy、xclip、xsel、clip.exe、clip |

**模組化**：copy_command.rs 只留流程；新增 `copy_command/blocks.rs`、`clipboard.rs`、`picker.rs`（皆 < 200 行，函式 < 100 行）；未動其他實作檔。

**測試**
- `copy_command/tests.rs` 17 項：記憶體 stdin/stdout＋假剪貼簿驗 AC-095-01（原文 Markdown）、AC-095-03（三選項、選區塊 1 不含外層圍欄）、AC-095-04（無剪貼簿→提示 w→輸入路徑→檔案內容正確）、取消路徑、w 寫選取區塊。
- `tests/copy_command_test.rs` 3 項：經 `Agent::handle_slash_command` 驗 AC-095-02（`/copy 99` 回報可用則數、transcript 不變）、無回應、`/copy 0`、`/help` 列出。
- AC-095-05：REPL 逐行處理輸入，回應中輸入的 `/copy` 於回合結束後讀取執行（既有行為，無改動）。

**本機結果**
- `cargo check --workspace --tests`：EXIT 0
- `cargo test --workspace --no-fail-fast`：首跑 `oh-my-moda-cli` 的 `commands::plugin::install::tests::run_install_commands_aggregates_any_failure` 1 次失敗（`assertion failed: !printed`，並行下不穩定，與本 PR 無關）；單獨重跑 3 次、整個 ommd bin 重跑 2 次皆 228/228 通過。
- `module_lint.py`：唯一違規 `tool_render.rs` inline 124 > 30，為 main 既有，本 PR 未觸及。

**給 QA**：`tests/acceptance/SA-095.sh` 以 `-p` 自然語言提示判定，無法觸發 `/copy`；建議改以互動模式（`script -qec` 送 `/copy` 行）或採本 PR 單元測試為證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #416 1c31ca6521d073e35fd5cc65a52e6a19e2387e39（pr_merge.py）
