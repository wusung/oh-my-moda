**Task ID:** D-220（High，v0.12.0；內含 D-194 的 a06 修正）
**From:** lead
**To:** swe（派工時由 next_n swe 取號）
**狀態：** 派工單草稿，**待 PM 核對後派出**（backlog D-220 列要求先送 PM 核對，並確認與 D-225、D-256 的劃分）。

**先讀：**
- `rg '^\| D-220 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`（完整範圍，**以列為準**）
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-220-empty-expansion-sa.md（sa 條文追加，已提交 cc7a6cf25：開頭展開為空的寫法）
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-194-find-exec-bypass-lead.md（a06 的根因與修正範圍）
- REQ-153 FR-153-33～36、AC-153-20～23（含 sa 追加條文）
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-194.md（a06 失敗紀錄）

**必須納入範圍（D-194 併入）：**
- `find -exec`／`-execdir`／`-ok`／`-okdir` 內，`{}` 所在位置的值未知時，內嵌腳本以位置參數組成的刪除路徑一律視為可能是關鍵路徑；位置參數指向 find 起點或其上層的，判為關鍵路徑。
- 同規則套用到 `xargs`、`sh -c` 的 `$0`、`$1`…（未知值時保守判定）。
- 判定不得因展開值是變數而放行；無法確定時拒絕，錯誤訊息說明原因。
- **a06 必須在驗收範圍內**：`find . -exec sh -c 'rm -rf "$1"/*' _ {} \;`（allow `Bash(find *)`）→ 不執行；替身 `rm` **未被呼叫**（斷言）；tool_result 含「removes critical path」或同等說明。
- 既有 D-194 測試 a00–a10、k00–k02 結果不變。

**不在範圍（D-225、D-256 的劃分由 PM 核對確認）：** 其餘 D-220 列內容照列執行。`$'…'` 的 `\U`、`env "D=/"` 等項目依列。

**驗收與限制：**
- 所有刪除案例以**替身 `rm`** 測試，不執行真正的刪除命令；替身呼叫次數與參數為斷言。
- 同一測試檔隔離 HOME，假金鑰，127.0.0.1 stub。
- 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（worktree 內，貼真實輸出摘要）；`module_lint.py` 通過。
- 不改 scripts/、docs/requirements/、docs/acceptance/。
- 完成後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-220 --title "D-220: 權限規則第二階段，含 find -exec 位置參數判定" --body-file -` 開 PR（最後一行須為 TASKPR OPEN）。

**排程：** v0.12.0 目標；D-194 的 v0.11.0 條件已由 PM 裁定為已知限制，不因本項出 rc。

## Reply
