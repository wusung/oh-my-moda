**Task ID:** D-198
**PR:** #715 https://github.com/wusung/oh-my-moda/pull/715
**分支：** D-198-swe-20262320
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-198-swe-20262320
**Head：** 20e9aad5afff926570cf5717ee52e7bf58677981
**標題：** D-198: 工作中按 Enter 改為排隊訊息
**開立：** task_pr.py 2026-12-23 19:44:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
模型工作中按 Enter，輸入列立即清空，訊息列在進度列上方並標示 `Queued`；回合結束後送出。對應 REQ-308 FR-308-01～09。

**判讀腳本（D-198-ommd-screen-coordinator）合入前不得部署。**

## 畫面

修正前（0.10.0-rc.6，工作中輸入後按 Enter）：
```
* Taxiing… (3s · ↓ 9 tokens)
────────────────────────────────
❯ typed-while-busy

────────────────────────────────
```

修正後：
```
> typed-while-busy
  ⎿  Queued
✻ Gliding… (4s · ↓ 9 tokens)
────────────────────────────────
❯ Press up to edit queued messages
────────────────────────────────
```

## 行為
- **行為變更**：連續的排隊訊息合成一個回合，每則為獨立文字區塊（Anthropic 與 OpenAI 相容格式皆同）；原本每行一個回合。啟動前預打仍逐行。
- `/` 命令依序單獨執行；`/exit` 後還有項目時，印出沒送出的則數。
- ↑ 取回全部排隊訊息；Esc、Ctrl+C 中斷後立即送出佇列，草稿保留。
- 排隊訊息不會成為核准詢問的答案。
- `/goal` 先處理排隊訊息，再決定是否接續。
- 合計上限 64 KB，超過時內容留在輸入列並提示。
- 只適用固定底部區；逐行輸出不變。
- 另修正：工作期間按 Backspace、Ctrl+U 偶爾沒有作用。

## 測試
- commit 前全 workspace：3226 項通過，2 項失敗，都在 `sa201_paste_collapse`（已知的 D-197）；單執行緒重跑 4 項全過。
- 併入 main 後：`cargo check --workspace --tests` 通過；agent＋model 974 項、cli 受影響測試 566 項全過。
- 新增 `d198_queue.rs`、`d198_queue_edges.rs`、`d198_messages_in_one_turn.rs`，涵蓋 AC-308-01～10，以及 Enter 與回合結束、詢問、縮放同時發生。
- `SA-210.sh` 新增 11b，依版本判斷期待值；本次建置與 0.10.0-rc.6 都 PASS。

不含：同一回合內送達（D-199）、`ctrl+x ctrl+s`（SA-345）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** 等 coordinator 的 D-198-ommd-screen 單（有排隊訊息時的畫面判讀腳本）；解除條件：該單的腳本合入 main 後，由 lead 移除本行
