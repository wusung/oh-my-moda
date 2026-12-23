# 驗收回歸：已登錄的扣除項（非產品回歸／已知產品退步）

由 `scripts/py/regress_waive.py add` 追加（triage／PM）；release.sh 正式版檢查只扣除 rc 與項目都相符的新失敗。只追加，不改舊列。

| rc | 項目 | 登錄時間 | 登錄者 | 交接單 | 理由 | 類別 | 追蹤 |
|---|---|---|---|---|---|---|---|
| v0.8.0-rc.20 | SA-013 | 2026-12-23 10:25:11 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 修正沒有帶入本版，產品現況未通過、不是測試問題；v0.8.0-rc.18 已同樣 FAIL，不是 rc.20 的退步（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | SA-016 | 2026-12-23 10:25:15 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 修正沒有帶入本版，產品現況未通過、不是測試問題；v0.8.0-rc.18 已同樣 FAIL，不是 rc.20 的退步（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | SA-060 | 2026-12-23 10:25:19 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 修正沒有帶入本版，產品現況未通過、不是測試問題；v0.8.0-rc.18 已同樣 FAIL，不是 rc.20 的退步（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | SA-096 | 2026-12-23 10:25:22 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 修正沒有帶入本版，產品現況未通過、不是測試問題；v0.8.0-rc.18 已同樣 FAIL，不是 rc.20 的退步（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | SA-104 | 2026-12-23 10:25:25 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 修正沒有帶入本版，產品現況未通過、不是測試問題；v0.8.0-rc.18 已同樣 FAIL，不是 rc.20 的退步（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | SA-202 | 2026-12-23 10:25:29 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 修正沒有帶入本版，產品現況未通過、不是測試問題；v0.8.0-rc.18 已同樣 FAIL，不是 rc.20 的退步（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | SA-221 | 2026-12-23 10:25:32 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 修正沒有帶入本版，產品現況未通過、不是測試問題；v0.8.0-rc.18 已同樣 FAIL，不是 rc.20 的退步（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | SA-173 | 2026-12-23 10:25:35 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 驗收未通過，PM 已判不擋版：閘門確實擋下，只缺警告訊息（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | D-057 | 2026-12-23 10:25:38 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | e1 狀態列不顯示模式屬 SA-203，不計入本項；v0.8.0-rc.18 已同樣 FAIL（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | SA-084 | 2026-12-23 10:25:42 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 腳本問題：只認 v0.9.0 起的憑證路徑；改用本版路徑後 5 項全過，腳本已修（27c6540ef）（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | SA-107 | 2026-12-23 10:25:47 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 腳本問題：真實模型碰到 20 秒上限；放寬後 2 項全過，腳本已改用假模型（27c6540ef）（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | D-028 | 2026-12-23 10:25:52 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 真實模型逾時；單獨重跑 1a～1c、4a 全部通過（PM 2026-12-23 同意，只限本 rc） |
| v0.8.0-rc.20 | SA-095 | 2026-12-23 10:25:59 | rel-triage | handoff/REGRESS-f6c832a19-triage.md | 真實模型 4 秒內沒有輸出；單獨重跑 6 項全過（PM 2026-12-23 同意，只限本 rc） |
| v0.9.0-rc.9 | D-160 | 2026-12-23 10:26:04 | rel-triage | handoff/REGRESS-b192613bb-triage.md | 腳本 #6、#7 只適用 v0.8.0 的文字選項，v0.9.0 起改用選單；rc.8 已同樣 FAIL（PM 2026-12-23 同意，只限本 rc） |
| v0.9.0-rc.9 | SA-067 | 2026-12-23 10:26:07 | rel-triage | handoff/REGRESS-b192613bb-triage.md | 既有產品缺口，屬 D-099，不是測試問題；rc.8 已同樣 FAIL，登錄只表示不是 rc.9 的退步（PM 2026-12-23 同意，只限本 rc） |
| v0.9.0-rc.9 | D-036 | 2026-12-23 10:26:12 | rel-triage | handoff/REGRESS-b192613bb-triage.md | 測試期間外部改動使用者設定檔 ~/.ommd/settings.json，唯一 FAIL 是 HOME-GUARD；功能檢查全過（PM 2026-12-23 同意，只限本 rc） |
| v0.9.0-rc.9 | D-123 | 2026-12-23 10:26:16 | rel-triage | handoff/REGRESS-b192613bb-triage.md | 測試期間外部改動使用者設定檔 ~/.ommd/settings.json，唯一 FAIL 是 HOME-GUARD；功能檢查全過（PM 2026-12-23 同意，只限本 rc） |
| v0.9.0-rc.9 | SA-196 | 2026-12-23 10:26:20 | rel-triage | handoff/REGRESS-b192613bb-triage.md | 機器負載高而逾時；單獨重跑 21 PASS、0 FAIL（PM 2026-12-23 同意，只限本 rc） |
| v0.10.0-rc.6 | SA-272 | 2026-12-23 11:53:33 | rel-triage | handoff/REGRESS-c840e208b-triage.md | #2 腳本比對錯誤：D-180 讓核准提示折行，規則全文仍完整顯示；有詢問，答 y 後才執行（PM 2026-12-23 同意，只限本 rc） | 非產品回歸 | - |
| v0.10.0-rc.6 | SA-294 | 2026-12-23 11:53:39 | rel-triage | handoff/REGRESS-c840e208b-triage.md | #4 腳本計數錯誤：多出的 1 筆請求是 D-088 的背景完成通知，不是審查請求；錯誤訊息正確（PM 2026-12-23 同意，只限本 rc） | 非產品回歸 | - |
| v0.10.0-rc.6 | D-088 | 2026-12-23 11:53:45 | rel-triage | handoff/REGRESS-c840e208b-triage.md | #4 既有產品缺口，屬 D-138，不是測試問題，v0.10.0-rc.1 起即如此，修正歸 v0.11.0（PM 2026-12-23 同意，只限本 rc） | 非產品回歸 | - |
| v0.10.0-rc.6 | D-020 | 2026-12-23 11:59:35 | rel-triage | handoff/REGRESS-c840e208b-triage.md | #1a 已知產品退步，D-185，修正歸 v0.11.0；整輪回歸另有的 1b 失敗是腳本期望值過期，腳本 1862089ca 在 rc.6 單獨重跑 6 PASS／1 FAIL，只剩本條（PM 2026-12-23 裁決，只限 1a、只限本 rc） | 已知產品退步 | D-185 |
| v0.10.0-rc.6 | D-040 | 2026-12-23 12:04:49 | rel-triage | handoff/REGRESS-c840e208b-triage.md | #4 腳本過期：D-065 起 -p 不提供 ExitPlanMode；改走互動模式的腳本 4ace237c8 在 rc.6 單獨重跑 4 PASS／0 FAIL／1 SKIP，計畫檔在 ~/.moda/plans，檔案 600、目錄 700（PM 2026-12-23 同意，只限本 rc） | 非產品回歸 | - |
| v0.10.0-rc.6 | D-059 | 2026-12-23 12:04:58 | rel-triage | handoff/REGRESS-c840e208b-triage.md | #1 腳本過期：D-065 起 -p 不提供 plan 工具；改走互動模式的腳本 a21963c4e 在 rc.6 單獨重跑 3 PASS／0 FAIL，計畫檔在 ~/.moda/plans，檔案 600、目錄 700（PM 2026-12-23 同意，只限本 rc） | 非產品回歸 | - |
| v0.10.0-rc.6 | SA-202 | 2026-12-23 12:05:05 | rel-triage | handoff/REGRESS-c840e208b-triage.md | #1c 腳本過期：D-065 起互動與 -p 的工具清單不同；腳本 e7e328c1b 在 rc.6 單獨重跑 12 PASS／0 FAIL／2 SKIP，剛好只差 EnterPlanMode、ExitPlanMode（PM 2026-12-23 同意，只限本 rc） | 非產品回歸 | - |
| v0.10.0-rc.6 | D-057 | 2026-12-23 13:52:22 | rel-triage | handoff/REGRESS-c840e208b-triage.md | #e1 腳本擷取錯誤：只取畫面前 200 字元，被輸入框分隔線佔滿；畫面實際有 plan mode on。腳本 0bc049212 在 rc.6 單獨重跑 10 PASS／0 FAIL（PM 2026-12-23 同意，只限本 rc） | 非產品回歸 | - |
