# REQ-180：分類器只回 thinking、沒有文字時的處理

**Task ID:** D-105（相關 D-125、D-119、SA-180）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**優先序：** High。

## 背景

auto mode 的權限分類器有時只收到 thinking 區塊，沒有文字。PR #566 把這種空白回應當成允許，造成動作未經判定就執行；D-125 會撤回它。撤回後，原問題會重現：同一種模型回應會讓 auto mode 的 edit、bash、write 全部被拒絕。裁決與證據見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-125-triage.md 。

## 紅線

- 空白、無法解析或沒有 verdict 時，一律不得放行（FR-180-05 不變）。
- 不以更換模型作為解法。

## 請完成

1. 查明空白回應的成因：分類器請求目前的 thinking 設定、`max_tokens` 與回應解析方式（`crates/oh-my-moda-agent/src/classifier.rs`）。輸出上限被 thinking 用完、解析略過其他區塊，都要納入考慮。
2. 對照 Claude Code 官方文件中 auto mode 分類器的行為；官方未載明的部分要寫明。
3. 評估並選定做法，至少比較下列三項：
   - 空白時重問一次，仍空白就拒絕。
   - 分類器請求不啟用 thinking。是否有效尚未驗證，請以 stub 驗證請求內容；需要真實模型才能確認的部分請標明。
   - 提高輸出上限，或以結構化方式取得 verdict。
4. 修訂 REQ-180：寫明重問次數、逾時、拒絕時的訊息與 debug log，並補可用 stub 測試的 AC。AC 須包含：第一次空白、第二次明確允許 → 執行；兩次都空白 → 不執行，互動模式與 `-p` 各一條；只有 thinking 區塊 → 不執行；明確拒絕 → 不重問。
5. 檢查與 D-119（分類器 prompt 與 `autoMode` 規則）是否改同一段程式，建議先後順序。

## Done when

- REQ-180 已 commit，Reply 寫明 commit、成因與選定做法的理由。
- 自訂值在 Reply 逐項列出，由 PM 核准。

**限制：** 不改 backlog、驗收檔與產品碼。不讀取、不印出任何金鑰。

## Reply

