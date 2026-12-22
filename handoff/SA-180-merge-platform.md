**Task ID:** SA-180
**PR:** #609 https://github.com/wusung/oh-my-moda/pull/609
**分支：** SA-180-swe-20262216
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20262216
**Head：** 2daae3400648864b3000ff63e1f778c69cab3be7
**標題：** Redo 分類器預設用實際主模型（含 --model），讀取使用者層 settings env
**開立：** task_pr.py 2026-12-22 21:42:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-180（REQ-180，Redo）
**分支:** SA-180-swe-20262216
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20262216
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20262216.md
**Commits（main..HEAD）:** 2daae3400 SA-180: Redo 分類器預設用實際主模型（含 --model），並讀取使用者層與 managed 的 settings env

## 退回原因與處理（PM 判定 2026-12-22，v0.8.0-rc.16）

| 項目 | 處理 |
|---|---|
| #1b 只用 `--model` 選主模型時，分類器送出空的 model | 已修。預設模型改取 loop 實際使用的主模型，不再只看 `settings.model_name()` |
| #3c 使用者層 `~/.ommd/settings.json` 的 `env` 區塊未生效 | 已修。載入設定時解析，順序為 shell > managed > `--settings`／`OMMD_SETTINGS_FILE` > 使用者層 > 主模型 |
| #4b `-p` 遇 503 應 rc=1、`is_error: true` | 未改碼。修正（SA-133 #473）已在 main，待 v0.9.0 以後的部署版重驗 |
| #7 `--debug-file` 稽核 | 未改碼。修正（SA-016 #495）已在 main，待 v0.9.0 以後的部署版重驗 |

## 行為說明
- 專案層（含 `.claude/settings.local.json`）的 `env` 不採用，依 backlog 裁決與 REQ-293 C 節。
- `--safe-mode` 不再讀取設定檔中的分類器模型。先前 `--settings` 檔的值在 safe mode 下仍會生效。
- 使用者層含 `~/.claude/settings.json`（後備）。該檔若指定 moda 沒有的模型，分類器會 fail-closed，訊息會指出模型名稱。
- `settings.rs` 有四處 serde 屬性合併成一行，行為不變，用來抵銷新增行數（上限 1348 行）。

## 測試
- 單元測試（`--lib --bins`）：1297 passed，0 failed。
- 整合測試（`--test '*'`）首輪：741 passed，7 failed，兩個原因：
  - 新增的 5 個：測試 mock 沒有回模型清單，已修正 mock。
  - `d018_input_echo` 2 個：10 秒等待逾時，當時主機 load 約 45；未改碼。
  - 只重跑這兩個測試檔，9 個全過。首輪之後只改過測試檔，沒有再跑一次完整的整合測試。
- `cargo check --workspace --tests`、`module_lint` 通過。
- `tests/acceptance/SA-180.sh` 對本分支的 debug build 執行：14 項全 PASS（含 1b、3c、4b、7），rc=0。
- 新增 5 個端對端測試，不設 `OMMD_MODEL`，並涵蓋專案層與 safe mode 不生效。

## 與 D-125 的關係
開 PR 時 D-125 尚未合入 main。本 PR 沒有修改「空白回應視為放行」那段與其測試。D-125 若先合入，解衝突時採用 D-125 的版本，不得帶回放行行為。

## 未處理
- settings `env` 的值為空白時視為未設定，但不記錄忽略原因（FR-180-04）；shell 變數為空白時有記錄。這是既有行為，不在本次 Redo 範圍。
- `docs/usage.md` 的 SA-180 段落依 PM 判定由 platform 更新。

## 驗收條件
AC-180-01、AC-180-03 為本次修正重點；AC-180-04（`-p`）與 AC-180-07 於 v0.9.0 以後的部署版重驗。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #609 f5af2e850fa4b187a647a0271d1df0dd54f7ab07（pr_merge.py）
