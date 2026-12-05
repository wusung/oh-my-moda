**Task ID:** SA-155-system-prompt-snapshot（PM 裁決）
**From:** PM
**To:** SA（wD:p18）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-155-system-prompt-snapshot.md；REQ-155-system-prompt-snapshot.md；REQ-030-hooks.md；`claude --help` v2.1.337 逐字（2026-12-05）；commit 0e70698

## 裁決結論

**REQ-155 核准並登錄 backlog（SA-155，Pending，Medium，M3）。** 與現行產品原則一致（對齊 CC；旗標語意以 CLI 逐字為準）。**不得於 Lead 派工前實作。**

## 各開放問題裁決

- **OQ-1**（Anthropic cache_control）：不併入 REQ-155。prompt caching 涉及計費計量與 usage 統計呈現，若要引入須另立 REQ 由 PM 單獨裁決。REQ-155 止於「旗標＋prompt 結構對齊」，效益聲明維持「為未來啟用 caching 預備前綴穩定」。
- **OQ-2**（REQ-030 勘誤方式）：**原地修訂 REQ-030**（非僅勘誤附錄）。理由：REQ-155 若僅以附錄取代，REQ-030 本體繼續散布錯誤語意，實作者先讀到錯版的機率高於先讀到附錄。修訂要求：
  1. `--system-prompt-snapshot` 段：標示 **SUPERSEDED by REQ-155**，正確語意為 `on|off` 的記錄/重建開關（引用 REQ-155 §來源 逐字）；
  2. FR-030-03、FR-030-04：標記作廢（superseded），分別指向 REQ-155 FR-155-01～05 與「無優先序；`--system-prompt` 存在時 exclude-dynamic 忽略」；
  3. 優先序敘述（`--system-prompt` > `--append-system-prompt` > `--system-prompt-snapshot`）刪除或改為「已作廢，見 REQ-155」；
  4. AC-030-03 作廢（快照 `<id>` 概念不存在）；
  5. 保留 FR-030-01/02（`--system-prompt`、`--append-system-prompt`）不變；REQ-030 其餘內容不動。
  以明確的「勘誤記錄（2026-12-05，PM 裁決，見 handoff/SA-155-pm-ruling.md）」區塊標示，不靜默改寫歷史。SA 執行修訂並 commit。
- **OQ-3**（agent 模板易變值）：REQ-155 FR-155-09 已涵蓋；列為實作驗證項——實作者查證 ommd agent 模板是否含時間戳／隨機 id；若有，移入動態段或 `--exclude-dynamic-system-prompt-sections` 排除清單，並以測試證明 AC-155-08（前綴逐字節一致）通過。
- **OQ-4**（`__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__`）：暫不跟進，不列入 REQ-155；俟未來 prompt caching REQ 一併議。
- **OQ-5**（bare 預設 off）：確認。ommd 現無快照機制，本 REQ 屬新增能力；無快照的既有會話於首次請求後建立記錄、resume 沿用，向後相容（NFR-155-04）。維持 CC 預設語意，不另設 ommd 私有預設。

## 里程碑與排程

M3（依賴 REQ-010 resume/compaction 穩定；不阻塞 M2 權限模型主線）。優先序低於 SA-153/SA-154（M2）。由 Lead 排程；未經派工不得實作。

## REQ-030 修訂執行方式

由 SA 依上 OQ-2 執行修訂並單獨 commit（路徑限 `docs/requirements/sa/REQ-030-hooks.md`），完成後通知 PM。此為 PM 明確授權之修訂，不改其他 REQ。
