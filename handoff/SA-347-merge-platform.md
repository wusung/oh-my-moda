**Task ID:** SA-347
**PR:** #950 https://github.com/wusung/oh-my-moda/pull/950
**分支：** SA-347-swe-20262579
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262579
**Head：** 509076401de81cc2108088199a4f531b849b84e5
**標題：** SA-347: /compact 以模型摘要壓縮對話（REQ-310 批次 1）
**開立：** task_pr.py 2026-12-29 07:36:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 範圍（REQ-310 批次 1，僅此批次）

- 行為變更：`/compact [指示]` 由「一行說明取代歷史」改為模型摘要壓縮（互動與 `-p`）。
- 不含（後續批次）：自動壓縮、門檻與 `DISABLE_COMPACT` 等開關、壓縮中的排隊與完整壓縮畫面、`PreCompact`／`SessionStart` hook、技能與待辦附回、子代理（AC-310-23）。
- 會話紀錄：追加 `compact_boundary` 與 `compact_summary` 兩行，原行不刪；恢復（`-c`、`--resume`、`/resume`、`--fork-session`）使用最後一次完整的摘要。
- 超限判斷：`oh_my_moda_model::context_overflow`，以截斷前的完整本文判斷（含 LiteLLM／NIM 變體）。

## 測試（GitHub，合併 main 後的分支 `509076401`）

| 組別 | 結果 | run |
|---|---|---|
| `oh-my-moda-cli sa347_`（18） | PASS | 52407852755 |
| `oh-my-moda-agent --lib compact`（54） | PASS | 52408276336 |
| `oh-my-moda-agent --lib history`（56） | PASS | 52408506671 |
| `oh-my-moda-agent --lib agent::`（32） | PASS | 52408761097 |
| `oh-my-moda-model --lib context_overflow`（5） | PASS | 52409007057 |
| `oh-my-moda-cli statusline`（18） | PASS | 52409218189 |
| `oh-my-moda-cli usage`（13） | PASS | 52409506921 |

所有組別無 `SKIPPED`。commit 對應：解析與摘要流程（`5ea5e63f7`、`8cde942e1`、`cf8031eb0`）、會話紀錄與恢復（`85697d95a`、`6f99ec8d0`）、接線（`eb0e41ecc`）、中斷與 stream-json（`bd613abd9`）、CLI 與 PTY 測試（`09f25d4be`～`d2e7ebce2`）。

## 已知限制

- 失敗的摘要請求用量不回傳（只計成功回應與格式重試的成功回應）。見 `docs/notes/swe/SA-347.md`。
- `stream-json` 的摘要訊息內容格式未逐字比對 CC。
- 文件：`docs/usage.md` 的 `/compact` 節標註「v0.12.0 起」。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #950 e4fc74bc1d73e4de6556a457a3789130aae70839（pr_merge.py）
