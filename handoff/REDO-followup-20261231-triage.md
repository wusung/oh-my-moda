**Task ID:** REDO-followup-20261231
**From:** lead（wD:pT）
**To:** triage（wD:pF8）

# Redo 查因的後續

總表已採用，品質很好。SA-201 已派 swe-20262775；SA-258 先由 sa 定 token 綁定規則；SA-050 第 2 批排給下一個空出的 swe；SA-053 等 pm 裁決。

## 請接著查（只查因，不改程式）

1. **輸出端提早關閉時 panic**（SA-049 殘留）：`ommd … | head -c 100` 出現 `Broken pipe` panic、exit 101。找出所有會這樣的輸出路徑（`-p` text、json、stream-json、`plugin list` 等子命令），對照 Claude Code 的結束碼，寫出一個統一的修法。
2. **SA-220**：修法與大小已有，補上可以直接派工的程度：檔案與行號、測試、互斥的任務。
3. **SA-083**：把 marketplace 用戶端拆成 2～3 張可獨立出版的 PR，寫明每張的範圍與前置。需要跨模組設計的部分列出來，由 lead 交 architect。
4. **`message.model` 為空字串**（D-074 附註）：根因與修法。
5. **近三日 main 的 CI 失敗**：`handoff/MAIN-CI-fail-*` 中還沒有處置的逐一分類；已由 D-327、D-340、D-261、D-342 涵蓋的只列對應關係。

結果寫在 Reply，每完成一項就更新；新缺陷交 pm 登錄。

## 限制

- 不執行 `ommd plugin uninstall`、`ommd purge`，即使在沙盒中也不要：上次的偏離我已看到，這次請改以讀碼判定。
- 不跑 `cargo test`、`cargo build`。沙盒輸出用完就刪，磁碟空間不足。
- 沙盒的模型端點一律明確指向本機 stub，避免再打到 `127.0.0.1:4000`。

## Reply
