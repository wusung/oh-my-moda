**Task ID:** SA-047
**PR:** #782 https://github.com/wusung/oh-my-moda/pull/782
**分支：** SA-047-swe-20262388
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-047-swe-20262388
**Head：** 97a1c554a4e4bd5ea90c24310ec6a559316ce40f
**標題：** Redo 修正 --remote-control 用戶端收不到回覆
**開立：** task_pr.py 2026-12-24 18:41:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-047（Redo 第 1 部分，歸 v0.12.0）
**分支：** SA-047-swe-20262388
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-047-swe-20262388
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-047-swe-20262388.md

`git log --oneline --first-parent main..HEAD`：
- da79fffa6 Merge branch 'main' into SA-047-swe-20262388（只有 usage.md 同一行衝突）
- ef167fe3d SA-047: Redo 修正 --remote-control 用戶端收不到回覆

## 退回原因與修正
退回條件 AC-047-03：「授權的遠端用戶應該能夠成功連接並互動」，實測授權後收不到任何回覆。

| 退回原因 | 修正 |
|---|---|
| `OK` 送出後寫入鎖未釋放，串流回覆卡死 | 鎖只在寫入期間持有 |
| 斜線指令的送出條件寫反，結果與錯誤都沒送出 | 每次輸入都送回結果或 `Error: …` |
| 用戶端每次輸入只讀一行 | 每則回覆以結束標示收尾（`0x04`；錯誤為 `0x04error`），用戶端讀到標示為止；內容中相同的字元會跳脫 |
| 沒有真伺服器的測試 | 新增 `tests/sa047_remote_control_reply.rs`：一般訊息、`/help`、模型錯誤、連續輸入、用戶端與伺服器各自中途斷線 |

## 請審查者留意
1. **新增遠端斜線指令允許清單。** 以已部署的 ommd 實測，遠端送 `/run touch <檔案>` 會直接在本機執行，不詢問，只是看不到輸出。只修正送出條件，等於開放有輸出的遠端 shell，違反 AC-047-05。現在只放行 `/help`、`/context`、`/mcp`、`/debug`、`/skill-doctor`、`/clear`、`/new`、`/reset`、`/exit`、`/quit`；其他已知指令（含 `/config`、`/skill`、`/statusline`）回覆拒絕訊息，新增的指令預設不放行。
2. **`-p` 的結束碼。** 收到錯誤回覆，或回覆完成前斷線時改為 1；原本是 0，看起來像成功。
3. **協議變更。** 伺服器與用戶端須同版本。`tests/remote_control_client.rs` 的假伺服器已補上結束標示。

## 未做
- 第 2 部分（FR-047-05～11 的工具與核准路徑）與 D-229：依 lead 指示不做。遠端會話維持沒有工具，並以測試固定：請求的工具數為 0，模型仍要求 Bash 時也不執行。
- 每則訊息各自獨立，模型看不到同一連線先前的訊息：讀碼發現的既有行為，不在 Redo 範圍。

## 驗證
- 併入 main 前的完整測試（分兩部分執行）：cli 以外的 crate 2143 通過、0 失敗；cli 2265 通過、4 失敗。4 項都在新測試檔，原因是測試的模型 stub 用錯協定；只改該測試檔後重跑，9/9 通過。
- 併入 main 後：只重跑遠端控制相關測試，全部通過；完整測試由 CI 判定。
- `cargo check --workspace --tests` 通過（併入 main 前）；`module_lint` OK，基準刪去 `handle_connection` 一項（已符合上限）。

## 驗收條件
- AC-047-03：`--remote-control-client <ADDR> -p "hi"` 印出完整回覆，結束碼 0；互動模式連續輸入，每次都顯示完整回覆。
- AC-047-05：遠端會話工具數為 0，`/run` 不執行。

**已合入：** PR #782 7bbf3481055579a9373caedc442bcef0fda74765（pr_merge.py）
