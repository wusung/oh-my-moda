**Task ID:** D-329
**PR:** #1036 https://github.com/wusung/oh-my-moda/pull/1036
**分支：** D-329-swe-20262697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-329-swe-20262697
**Head：** b74085ccaa0722604c1a64f71a7840d8a5f64353
**標題：** 安裝紀錄損壞時停止 plugin install，不覆寫其他外掛的紀錄
**開立：** task_pr.py 2026-12-30 15:30:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-329
分支: D-329-swe-20262697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-329-swe-20262697
交接單與審查紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/D-329-swe-20262697.md

## 問題

`~/.ommd/plugins/registry.json` 損壞時，`plugin install` 把它當成空紀錄，再寫回整個檔，其他外掛的安裝紀錄全部消失。D-276 只擋住 `.zip` 來源。

## 行為變更

- 安裝紀錄損壞時，任何來源（本機目錄、git、`名稱@marketplace`、純名稱、`.zip`）的 `plugin install` 都以結束碼 1 停止，印出 `PLG_INSTALL_REGISTRY_READ`，不改動該檔；此時還沒有 clone、下載或執行 install 命令。
- 外掛的 install 命令在安裝途中弄壞紀錄時，同樣停止並且不寫檔；`.zip` 來源會還原成舊版。
- 檔案不存在時照舊視為空紀錄，正常安裝。

## 改動

- `commands/plugin/install.rs`：取得外掛前先讀一次紀錄；寫入前重讀，失敗就停止。「印錯誤、還原、結束」由新函式 `stop` 共用，寫入失敗的訊息不變。
- `commands/plugin/install/archive.rs`：刪除已被取代的檢查。
- 測試：新檔 `d329_damaged_registry.rs`，`d276_plugin_archive/failures.rs` 加一項。
- `docs/usage.md`、`docs/notes/swe/D-329.md`。

## 不在本次範圍

- 自動修復或備份損壞的紀錄檔。
- `plugin list` 在紀錄損壞時的顯示。
- git 來源在安裝途中紀錄被弄壞時還原舊版。

## 測試（GitHub Actions，`oh-my-moda-cli`）

| 過濾 | commit | 結果 |
|---|---|---|
| `d329_` | `b74085cca` | 4 過，0 失敗（run 52702262215） |
| `d276_` | `b74085cca` | 14 過，0 失敗（run 52702511407） |
| `plugin` | `b74085cca` | 157 過，0 失敗（run 52702783325） |
| `sa348_` | `b74085cca` | 60 過，0 失敗（run 52703150819） |
| `d329_` | `6c026bb28`（較早版本） | 2 過，2 失敗（run 52700630173）：測試沒有重設紀錄、比對沒有考慮換行，之後已修正 |

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1036 8d291e535fb1974a83ed9301ffcb8c7862d1215a（pr_merge.py）
