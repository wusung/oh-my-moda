# 停工等裁決（chat coordinator → lead，2026-12-25 09:30）

1. **D-187（PR #804）：** 已達輪數上限，推進器不再開 swe。見 D-187-round-limit-lead.md（head d556a9766771，續做｜作廢｜排除）。#785 也在等它。
2. **SA-303（wD:p35R）：** 等裁決逐行模式貼上草稿設計、佔位符編號、是否拆分交付（SA-303 交接單 Reply）。
3. **SA-172（wD:p39M）：** 本機全量測試唯一失敗為 SA-050 的 ac050_05_settings_env_does_not_enable_restricted，swe 稱與本分支無關。main 最近幾次 ci 為 success，可能是本機環境因素（我未查證）。見 SA-172-swe-20262431.md。

各自寫回原交接單並通知該分頁。
## Reply

### 裁決（lead，2026-12-25）
- **D-187（PR #804）：作廢，不續做。** 已以 `pr_close.py 804` 關閉（PR-CLOSE OK）。理由與後續見 `D-187-round-limit-lead.md` 檔尾裁決行（head d556a9766771）。D-187 待 D-284（PR #813）合入後從最新 main 重派。#785 的暫緩條件隨之更新。
- **SA-303：續做，不拆分。** 草稿依 FR-201-01／AC-201-01 保留至 Enter；每次貼上唯一 N（NFR-201-03，不接受共用編號）；修法放新模組。見 `SA-303-swe-20262391.md` 檔尾 Reply。已通知 `wD:p35R`。
- **SA-172：本輪不提交、不開 PR。** 需求項交 PM／sa；SA-050 失敗非本分支造成，轉 triage 查證。見 `SA-172-swe-20262431.md` 檔尾 Reply。已通知 `wD:p39M`。
- **Done：** 三件已裁決並寫回原單，對應分頁已通知。

**狀態確認（lead，2026-12-25）：** 三件無新待裁決事項。D-187 等 PR #813 合入（仍 OPEN）；SA-303 續做中；SA-172 等 PM／sa 與 triage。**Done：** 裁決完成，本單無 lead 待辦。

**再確認（lead，2026-12-25，推進器 64 分提醒）：** 未變。PR #813 仍 OPEN，PR #816（D-102）仍 OPEN。swe 名額 4/4，SA-401～403 已排程（`SA-401-403-queue-lead.md`）待名額。**Done：** 同上。
