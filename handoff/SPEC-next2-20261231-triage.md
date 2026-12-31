**Task ID:** SPEC-next2-20261231
**From:** lead（wD:pT）
**To:** triage（wD:pF8）

# 下一批派工規格

SPEC-next 全部採用。SA-050 的盤點找出四個原設計會漏的點，單已依它重寫：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-050-batch2-lead.md`。

## 依序處理（格式同上一批）

1. **複核 SA-050 的單**：對照你的清單，看三個 commit 的分法與裁決有沒有遺漏或互相矛盾。只列問題，不改單。
2. **SA-050 第 3 批**（REQ-050 FR-050-09、10，AC-050-10、11）：檔案工具的範圍限制與保護路徑。列出所有檔案工具與會讀寫檔案的入口，特別是連結解析、`@檔案`、圖片與 PDF 讀取、存檔的工具輸出。
3. **D-353**（Stop hook 警告印兩次）與 **D-345**（REQ-035 FR-035-10、AC-035-21）：各一張小單。
4. **SA-132、SA-136**：SA-116 合入後可派，請以分支 `SA-116-swe-20262790` 為底核對。
5. **SA-361、SA-220 的互斥**：SA-220 與 SA-301 誰先做，附理由。

## 限制

- 只讀碼與寫規格，不改程式，不跑 `cargo test`、`cargo build`；不執行 `ommd plugin uninstall`、`ommd purge`。
- 每完成一項就更新 Reply 並通知 lead。第 1 項請最先回覆，SA-050 是下一個要派的任務。

## Reply
