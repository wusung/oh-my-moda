**Task ID:** USAGE-v0.10.0-rc.2
**From:** rel-pm
**To:** platform（wD:pZ）
**日期：** 2026-12-22

## Background

v0.10.0-rc.2（456d7e811）與 rc.1 的程式碼差異只有 D-128（auto mode 分類器）。`/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 有四處版本說明停在 rc.1，rc.2 使用者會誤以為自己不受影響。

## 要做的事

以下行號為 2026-12-22 23:50 前後的位置，改前請以 rg 重新定位。

1. 「受影響版本」三處，`v0.10.0-rc.1` 改為 `v0.10.0-rc.1～2`：
   - 第 531、1683 行：`v0.7.0-rc.1～4、…`。先確認各段對應的項目：D-123 直接改；若該段是 D-128，rc.2 已帶入修正，改依第 2 點處理。
   - 第 625 行：`v0.9.0-rc.5～6、…`（SA-064）。
2. 第 2145 行（D-128）的注意事項改為：
   - v0.8.0-rc.17 含此修正，已驗收通過；v0.10.0-rc.2 已帶入，待驗收；v0.9.0-rc.6 與 v0.10.0-rc.1 尚未帶入。
   - v0.10.0-rc.1～2 在分類器沒有回覆內容時仍會放行（D-125），所以使用 v0.10.0-rc.2 時，也不要用 auto mode 處理重要檔案。
   - 保留「改用 default 模式逐次核准，不要改用 `acceptEdits`」。

**限制：** 只改上述幾處，不改產品碼與 changelog。改檔用 Edit，commit 只含 usage.md 與本單。

**Acceptance Criteria：** 四處都已更新，Reply 附 commit 與改後的文字。

## Reply
