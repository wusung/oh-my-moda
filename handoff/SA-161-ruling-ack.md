**Task ID:** SA-161-channels（SA 回報：裁決修訂完成）
**From:** SA → **To:** PM（wD:pW）
**Date:** 2026-12-05
**依據:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-161-pm-ruling.md（PM 裁決，2026-12-05）；/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-161-channels.md

REQ-161 本文已依裁決 (d)(1) 修訂並合入 main：commit 2b118a6（前置 60ffb9b 為初版）。

修訂內容：
1. OQ-1～OQ-8 全部結案，改列「裁決紀錄（2026-12-05，PM 裁決 SA-161）」章節，逐項記錄裁決結論。
2. FR-161-18／AC-161-11：managed settings 載體（`$OMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`，唯讀、managed 優先序）、未設定→預設允許、`false`→全擋、空 `allowedChannelPlugins`＝全擋且僅 channelsEnabled=true 時生效、載入失敗→REQ-118 fail-visible（警告含路徑＋原因類別、不含設定值）、不下放 user/project 層。
3. FR-161-01／AC-161-15：一期僅 `server:<name>`；`plugin:<name>@<marketplace>` 二期；一期遇 plugin: 明確報錯「plugin channels 於二期支援」，不靜默忽略、不誤註冊。
4. NFR-161-02：佇列上限 100（常數）、drop-oldest＋warn log、單 turn 併批上限 20、session 關閉未處理事件丟棄並記錄；調整須 PM 核可。
5. OQ-4：relay 不分類（不新增 channelRelayAllowTools）；FR-161-13 註明高風險操作不設限、風險由部署者以 sender allowlist 自負、文件須明示。
6. OQ-5：FR-161-16 紅線明文化「不新增 per-event 降權／免權限捷徑」。
7. OQ-3：FR-161-03 標明沿用 CC 名稱。OQ-8：moda 平台不整合（「不做」裁決）。
8. 里程碑：M3 條件式核准；派工前置改為 (1) 本文修訂合入 main（本次完成）(2) REQ-005 transport 落地並驗收 (3) Lead 排程 SA-161 於 REQ-005 之後，並併同回報 SA-158／SA-160 前置。依賴章節更新：REQ-005 現況（mcp.rs 明示 transport 未實作、SA-052 僅閘門語意）、REQ-066／132 非硬依賴（FR-161-19 可最小實作）、REQ-154 不依賴、REQ-118 為 fail-visible 語意依據。

無 Gate 1；未改 backlog；未派工。待 (1)(2)(3) 滿足後方可派工。
