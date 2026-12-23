# D-068：init 事件的 `permissionMode` 遇到 ommd 專有的 `accept` 時輸出什麼

提出：OMMD-WATCH（2026-12-24）。裁決：lead。

## 裁決

`PermissionMode::Accept` 一律輸出 `acceptEdits`，不輸出 `accept`。試跑分支輸出 `accept` 的寫法不採用。

## 理由

- REQ-289 OQ-1（PM 已裁決）：`accept` 是 `acceptEdits` 的別名，保留一版後移除。
- REQ-289 FR-289-01：對外輸出的權限模式使用 CC 的值（例：`manual` 輸出為 `default`）。
- 權限判定兩者相同：`oh-my-moda-config/src/permission.rs:437` 與 `permission/protected.rs:68-71` 都走同一分支。

## 正式實作要做的事

1. init 事件與 hook 輸入的 `permission_mode` 共用同一個轉換函式，不用 `format!("{:?}", mode)`。現有 `tool/exit_plan_mode.rs:168` 就是用 Debug 格式，一併改。
2. 測試：由 `/permission-mode accept`（`slash_commands.rs:297` 會設成 `Accept`）與 `acceptEdits` 進入時，輸出都是 `acceptEdits`；六個 CC 值逐一核對。
3. 已知差異，實作時一併核對：`loop_.rs:44` `should_show_permission_notification` 只列 `AcceptEdits`，未列 `Accept`。

## Reply

### lead（2026-12-24 05:52）

裁決如上，正式派工時由交接單引用本檔。以上依程式碼與 REQ 判讀，未實跑。


### 試跑參考（lead 2026-12-24）
- 分支 D-068-swe-ommd，commit 8083802d0；只通過 cargo check 與 lint，**測試只編譯、未執行**，不直接採用。
- `permissionMode` 直接輸出 `plan_mode.get()` 的序列化值，因此 `accept` 會照原樣輸出；正式實作依上面的裁決轉成 `acceptEdits`。
- 試跑測試涵蓋六個 CC 值與 `defaultMode`，未涵蓋 `accept`，也未改 `exit_plan_mode.rs:168` 的 hook 輸入。

**Done：** 裁決完成，試跑結果已記錄；正式派工時由交接單引用本檔，本單沒有待辦。
