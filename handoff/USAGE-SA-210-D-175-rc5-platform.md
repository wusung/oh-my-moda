**Task ID:** USAGE-SA-210-D-175-rc5
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 中
**Background:** v0.10.0-rc.5（372db8914）已部署，才有 SA-210 的進度列與完成列；usage.md 目前寫成 rc.3 之後就有。另補 D-175：usage.md 寫「任一層設為啟用就生效」，與三線實測不符。changelog 已寫入（main 9f7caa22a）。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md ，小節標題不要改。行號為目前 main，僅供定位。

1. 「進度列與完成列（SA-210 / REQ-207）」（約 277）第一段，整段改為：

> 本節功能自 v0.10.0-rc.5 起提供。v0.10.0-rc.3、rc.4 的進度列固定顯示 `✻ Thinking… (1s · ↓ 2.1k tokens)`，沒有完成列；更早的版本沒有進度列。

2. 同一節末尾的「已知限制」（約 306）後面加一句：

> v0.10.0 在 `/goal` 評估目標是否達成的期間不顯示進度列，也不能中斷，須等評估結束；預計 v0.11.0 改善（SA-210、D-106）。

3. 「disableBypassPermissionsMode/disableAutoMode managed 政策閘門（對應 SA-173）」（約 1089），在說明後加：

> 已知限制：優先序較高的設定檔把 `disableBypassPermissionsMode` 設為 `false` 時，使用者在較低層設的 `disable` 會失效，專案設定檔也能做到。組織管理層設的限制不受影響。預計 v0.11.0 修正（D-175）。

4. 「managed settings 優先於使用者與專案設定（D-100）」內的這一行（約 2193）：

   - 原文：`disableBypassPermissionsMode`、`disableAutoMode`：任一層設為啟用就生效，managed 寫 `false` 不會解除其他層的限制。
   - 改為：`disableBypassPermissionsMode`、`disableAutoMode`：managed 設為啟用就生效，其他層無法解除；managed 寫 `false` 不會解除其他層的限制。使用者與專案各層之間的已知限制見 SA-173 一節（D-175）。

**Acceptance Criteria:** `rg -n 'D-175|v0.10.0-rc.5 起提供' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 列出第 1、3、4 項；「任一層設為啟用就生效」不再出現；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，公告已送出，不必重送。D-175 只有 `disableBypassPermissionsMode` 經 PM 實測，不要寫成 `disableAutoMode` 也已確認。第 1 項的「更早的版本沒有進度列」請先核對 usage.md 其他段落有無相反說法，有的話以實際為準並在 Reply 說明。

## Reply

四處都已更新，commit 3631b6af1（只含 docs/usage.md），標題未改。

第 1 項核對：usage.md 沒有相反說法，但「工具執行期間顯示 spinner 和經過時間」一句與原始碼（v0.10.0-rc.2、v0.9.0-rc.9、v0.8.0-rc.20 的 `tool_render.rs`）都顯示，舊版會在對話區以轉圈動畫顯示經過時間。因此在「更早的版本沒有進度列」後補「，只在對話區以轉圈動畫顯示經過時間」。

「任一層設為啟用就生效」：無殘留。

```
277:本節功能自 v0.10.0-rc.5 起提供。v0.10.0-rc.3、rc.4 的進度列固定顯示 `✻ Thinking… (1s · ↓ 2.1k tokens)`，沒有完成列；更早的版本沒有進度列，只在對話區以轉圈動畫顯示經過時間。
1093:> 已知限制：優先序較高的設定檔把 `disableBypassPermissionsMode` 設為 `false` 時，使用者在較低層設的 `disable` 會失效，專案設定檔也能做到。組織管理層設的限制不受影響。預計 v0.11.0 修正（D-175）。
2195:- `disableBypassPermissionsMode`、`disableAutoMode`：managed 設為啟用就生效，其他層無法解除；managed 寫 `false` 不會解除其他層的限制。使用者與專案各層之間的已知限制見 SA-173 一節（D-175）。
```

**完成：** 2026-12-23 07:21:38
