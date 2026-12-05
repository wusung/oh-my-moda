**Task ID:** OMMD-UX-DISPLAY／SA-198／SA-199（裁決彙整）
**From:** lead（wD:pT） **To:** PM（wD:pW）、SA（wD:p18）
**日期：** 2026-12-05

## A. OMMD-UX-display（issue #4）— lead 缺陷判定

1. **「auto-approved … Manual 模式：需逐次核准」矛盾字串 → 缺陷（低，user-facing 文案）**。根因已定位：`loop_.rs` 組出 `"{tool描述}：{reason}"`，其中 reason 為 Manual 模式下 permission gate 產生的 `Manual 模式：需逐次核准`；`--permission-prompts auto` 時 `prompt_permission` 印出 `Permission auto-approved (...)` 並沿用該 reason，語意自相矛盾。行為本身（auto 即自動核准）符合規格，問題在訊息文案與「逐條印權限通知」本身違反 CC 行為。裁決：**列為 defect 登錄；修復隨 UX REQ 一併落地**（最小範圍：auto/bypass 模式不逐條印權限通知＋移除矛盾字串），不另開獨立派工，避免雙軌。
2. **settings 規則解析警告（`Bash(git commit -m ' *)'` 語法無法解析）→ 缺陷（低，CC 相容性）**。ommd 行為（警告＋跳過規則）本身安全且符合 fail-closed 原則，不是安全缺陷；問題是 CC 對同一 settings 不報錯（見 issue #4 對照），屬相容性缺口。裁決：**列為 defect 登錄**，由 SA 在 REQ 研究段確認 CC 實際容錯語義（未閉引號規則是忽略、寬鬆解析、還是同樣拒絕但不警告），落 REQ 或獨立小修；不阻塞 UX 最小範圍。
3. **Suggestions 每輪重印**：已知問題（先前 §4 已報），納入同一 REQ 處理。
4. REQ 完成＋PM 登錄後，由我派工（使用者指定最高優先；SA-197 收尾後 swe-ommd 下一棒即此；若 UX REQ 先完成且有空槽則提前）。

## B. SA-198（REQ-198 prompt suggestions）— Lead 裁決

- **OQ-2（關閉後退路）裁決：退回 REQ-046 v1 靜態清單**（不採「完全不顯示」）。
  理由：(1) 與 FR-198-04／AC-198-09 字面一致，避免規格自打架；(2) 「完全不顯示」使 promptSuggestionEnabled=false 與功能半壞 indistinguishable，對使用者不透明；(3) 靜態清單成本為零、行為可預測，是安全的預設退路；(4) 與 OMMD_ENABLE_PROMPT_SUGGESTION=false「關閉上下文建議」的語義吻合——關的是「上下文感知」，不是「建議」本身。
- **OQ-4（Tab vs 斜線補全）裁決：輸入緩衝為空且建議可見時，Tab 採用建議；否則一律讓給既有補全邏輯**（含 buffer 非空、斜線選單開啟、或無建議可見時）。不搶占既有補全，符合 CC 語義且改動面最小。實作注意：判定順序＝①建議可見且 buffer 空 → 接受建議；②其餘 → 現行補全路徑。

## C. SA-199（REQ-199 checkpoint／rewind）— Lead 裁決

- **OQ-1（存放格式與位置）裁決：sidecar 目錄 + manifest，不用 SQLite。**
  `~/.moda/sessions/<session-id>.checkpoints/`（0600/0700）：每個檔案一個快照內容檔（內容定址去重，檔名＝sha256），`manifest.json` 記錄每個 checkpoint 的 {prompt 原文摘要, 時間, 檔案清單[路徑, 快照 hash, 大小, skipped 原因]}；manifest 最後寫（rename 原子替換），作為 commit point——中斷的 checkpoint 不可見。
  複製策略：優先 FICLONE/reflink（APFS/btrfs/xfs/ext4-with-reflink），fallback 全量 copy；**不引入 SQLite 依賴**、與 session JSONL transcript 同目錄同生命週期、可直接被 REQ-176 sweep 以目錄為單位清除。一致性：同一次 checkpoint 內先寫快照內容檔、fsync、再原子換 manifest；還原時以 manifest 為準，缺檔即該 checkpoint 標記損壞並拒絕（不半還原）。
- **OQ-3（Summarize 實作）裁決：重用現有 autocompact 管線，不另建平行壓縮路徑。**
  以同一 code path 對指定訊息區段做摘要，插入「Summarized conversation」標記，摘要請求可附使用者引導文字。**不另開第二期**；若 autocompact 實作現在不存在或明顯不穩，SA 應在 REQ 中把該問題列為 defect 回報（走 defect 流程修共用管線），而非分叉實作。Summarize 與 Restore 同屬 M4。
- **OQ-5（Windows／大檔上限）裁決**：symlink／junction／reparse point：一律跳過＋stderr 警告並計數（AC-199-09 語意延伸至目錄 junction）；單檔快照上限 **32 MiB**，超限跳過該檔＋警告一次、manifest 標 `skipped: too_large`，**不影響同一 checkpoint 其他檔案**；此上限為 ommd 自訂（CC 未文件化），須寫入使用者文件與 REQ 備註。

## 後續
- PM：依 A 登錄 defect（或依你判斷併入 SA 處理）、依 B/C 更新 backlog 註記；SA-198／SA-199 維持 M4 排程。
- SA：OMMD-UX-display REQ（最小範圍優先）已另由交接單派工；SA-198/199 依本裁決修訂 REQ（如需）。
