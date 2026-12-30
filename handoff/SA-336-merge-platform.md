**Task ID:** SA-336
**PR:** #1030 https://github.com/wusung/oh-my-moda/pull/1030
**分支：** SA-336-swe-20262688
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262688
**Head：** 66cc9e8544e70388082cc09d39ecd3e49daec612
**標題：** 沙箱擋下未列入的主機後詢問使用者（批次 2b）
**開立：** task_pr.py 2026-12-30 10:48:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-336 批次 2b，REQ-073 FR-073-03、AC-073-02）

互動模式中，沙箱命令連到未列入的主機時，回合結束後詢問使用者是否允許。

- 命令不等待回答：proxy 立即以 403 拒絕，其他連線不受影響；工具結果說明會在回合結束後詢問。
- 輸入列上方顯示 `Allow <主機> in the sandbox?`；`ctrl+x y` 永久允許、`ctrl+x o` 本次會話允許、`ctrl+x d` 拒絕。
- 永久允許寫入專案的 `.claude/settings.local.json`；允許後自動開始新回合並告知模型。
- 拒絕清單、`strictAllowlist`、`allowManagedDomainsOnly` 優先於使用者的同意，符合時不詢問。
- `-p`、遠端會話、子代理、背景命令、`--permission-prompts none`、終端放不下固定底部區時不詢問，直接拒絕。中斷回合或送出訊息會放棄詢問。
- 使用說明更新在 `docs/usage.md`。

## 行為變更

- `default`、`acceptEdits`、沒有 bypass 的 `plan`：原本只拒絕，現在拒絕後會詢問。連線在使用者同意之前仍然不會送出。
- 工具結果的原因在會詢問時改為 `host is not on the allow list; waiting for the user to decide`。

## 不相容變更

無。設定鍵與規則寫法不變。

## 不在本次範圍

- 執行中的命令不會因同意而恢復連線，要重新執行。
- NFR-073-01 的額外時間量測。

## 測試

- 單元測試：`network_asks`、`sandbox::net`、`block_gate`、`bottom_bar::question`。
- `interactive::network_consent` 位於執行檔（bin）內，它的單元測試只有 CI 會跑。
- 整合測試 `sa336_network_ask`：在 PTY 上執行真正的 ommd，只連本機 stub。

結果（GitHub Actions）：

| 版本 | 範圍 | 結果 |
|---|---|---|
| `7358e2fa0` | agent `network_asks` 10、`sandbox` 225、`block_gate` 6、`session_rules` 4；cli `--lib bottom_bar` 43 | 全過 |
| `7358e2fa0` | cli `sa336_` | 32 過、1 失敗（`this_session_is_not_saved_and_ends_with_the_conversation`） |
| `66cc9e854` | cli `sa336_` 33 項，連續兩次 | 全過 |
| `66cc9e854` | agent `--lib` 1345、cli `--lib` 256、agent 整合 291 | 全過 |
| `66cc9e854` | cli 整合整套 | 2909 過、5 項略過，沒有失敗 |

失敗的一項是測試的等待條件有誤：測試用的終端機模擬不處理「清整個畫面」，舊文字一直留著。改為檢查原始輸出，產品程式沒有改動；「`/clear` 之後重新擋下並重新詢問」的斷言不變。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1030 036c12938466700f3741c6445856c1781bf1599e（pr_merge.py）
