**Task ID:** D-283
**PR:** #800 https://github.com/wusung/oh-my-moda/pull/800
**分支：** D-283-arrow-keys-swe-20262403
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-283-arrow-keys-swe-20262403
**Head：** a3f4a0b994dce30de3c74dd7389d8aa69d0ad0a8
**標題：** 詢問中方向鍵與 Alt 組合鍵不再使答案無效
**開立：** task_pr.py 2026-12-26 01:55:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

詢問中按方向鍵、功能鍵或 Alt 組合鍵，終端送出的 ESC 序列原樣進入答案，使之後的 `n` 被判為無效（REQ-316 FR-316-02／03、AC-316-04；D-218 驗收第 4 列）。

- `stdin_gate/answer.rs`（新）：`strip_sequences` 去除完整 CSI、SS3、Alt 組合（ESC＋可列印位元組）。
- 不完整的尾端 ESC 原樣保留，交給既有 `escape_pressed` 流程；Esc、Ctrl+C、Ctrl+D 路徑未改。
- 括號貼上 `ESC [200~`…`ESC [201~` 區段原樣保留，貼上內容處理不變。
- `prompt.rs::ask_line`：比對前套用去除；回傳值仍以原始位元組數判斷 EOF。
- `tests/terminal.rs`（D-149）：斷言改為新行為（序列不留在答案內）。

## 回顯殘留（triage §2.2）

未清除 `^[[A` 類回顯。原因：Enter 已換行，回顯位於已送出的列上，清除需上移游標跨行；且清除方式需動 ECHOCTL，屬 lead 範圍，本 PR 不改。殘留不影響答案判定。

## 驗證（併入 main 後）

- `cargo test -p oh-my-moda-ui -p oh-my-moda-cli --lib` 與 `d218_prompt_escape`、`d149_prompt_typeahead`、`d180_prompt_spoof`、`d184_approval_prompt`：全部通過。
- **PTY 驗收 `tests/acceptance/D-218.sh`**：以本分支建置的 `ommd` 執行，修改前基準為已安裝的 main 版。18 項全部 PASS，`FAILS: []`。原先失敗的一列：

```
PASS 4 ↑ ↓ Alt+x、ESC 與 [A 相隔 10ms：詢問仍在=True（詢問次數 1）；Interrupted 未出現=True；標記=False；之後 n 可拒絕=n，回合續行=True，標記=False
PASS 6 AC-316-06 六種答案與 Ctrl+C／Ctrl+D 的結果與舊版相同，且終端設定還原（逐項見 6-*）
```

## 文件

- `docs/notes/swe/` 內無 D-218、D-149、D-180 筆記（已檢查），未據以實作。
