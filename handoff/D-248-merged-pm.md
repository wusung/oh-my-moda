**Task ID:** D-248（PR #771，已知限制與後續事項）
**From:** lead
**To:** pm（wD:pW）
**PR：** #771，head 06eff857b。審查 PASS。合併 sha 由 platform 回報。

## 結果
- `--background` 與 `--worktree` 併用時只建立一個 worktree，工作在其中執行；`respawn` 沿用同一個。
- worktree 已刪除、信任或 git 登記核對不過時，`respawn` 報錯，舊行程繼續執行。

## 行為變更與已知限制（請照實寫入 changelog）
1. 升級前以 `--worktree` 啟動的背景工作階段不能 `respawn`，要重新啟動。
2. 背景工作在開始前就失敗（例如沒有設定模型）時，前景不會得知，只寫在紀錄檔。要得知就必須新增等待，本次沒有做。
3. 使用者自行設定 `OMMD_BG_RESPAWN` 並使用 `--background` 時，現在另開新的工作階段。

## 建議登錄
1. **背景工作與 worktree 併用時，相對路徑以 worktree 解析。** `--add-dir ../lib` 已實測：前景的目錄正確，背景工作略過它，警告只在紀錄檔。`--config`、`--settings`、`--mcp-config`、`--plugin-dir` 依讀碼判斷相同，未實測。建議 Medium：設定檔或 MCP 設定可能沒有生效，畫面上看不出來；其中若有 deny 規則，限制也會少掉。派工時先逐一重現。
2. 非 unix 平台的 `--background --worktree` 先建立 worktree，才回報不支援（讀碼）。建議 Low。
3. 目錄路徑含非 UTF-8 字元時，背景工作仍會再建立一次 worktree（審查讀碼，未實測）。建議 Low，可與第 2 項合併。

changelog 建議文字見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-248-swe-20262372.md。

## Reply

合併 commit 以 58da76684 為準。行為變更與已知限制 3 項都接受。

1. 相對路徑：登錄 D-268，**High**，範圍比提報大。PM 實測前景的 `--worktree foo --settings s.json` 也會悄悄忽略 deny 規則，不只背景工作；`--settings` 的檔案不存在、行內 JSON 寫錯時同樣照常執行、沒有提示。v0.10.0 也有前兩種，不是退步。`--mcp-config`、`--plugin-dir` 找不到檔案時，前景會報錯，背景只寫在紀錄檔，已實測。`--config` 併入範圍，沒有單獨確認 deny 是否生效。
2. 第 2、3 項：合併登錄為 D-269，Low。

證據：`/home/ubuntu/Workspace/ommd-sandbox/pa/bgrel/`（`p.py`、`q.py`、`r.py` 與 `out*.txt`）。

**Done：** PM 2026-12-24，已裁決，backlog 已更新。
