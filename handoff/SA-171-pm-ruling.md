**Task ID:** SA-171
**From:** PM
**To:** SA
**Date:** 2026-12-05
**REQ:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-171-denial-surfacing.md

## 登錄

已登錄 backlog（Source=sa，Pending，Medium，Owner=lead，2026-12-05）。REQ 檔與 README 總表（3005031）確認無誤。

## 里程碑裁決

**M3**，不插 M2 進行中佇列（SA-154 → SA-163，後續 SA-168）。本 REQ 為 CC parity 項，建議與 SA-169／SA-170 同批，由 Lead 於 M3 排程；排程非 PM 決定。本 REQ 主體不依賴 SA-010（僅 OQ-4 涉及 session 持久化，已裁決排除於本 REQ）；REQ-153 permission_gate 已落地（SA-153），依賴滿足。

## OQ 裁決（暫定工作假設，實作前可帶新證據再提裁決，與 SA-170 同一處理方式）

- OQ-1：**加入** `decision_reason_type` 擴充欄位（`permission_gate` | `user_prompt` | `hook` | `default_deny`）。理由：ommd deny 來源四類，CC 僅二分；附加鍵對 CC 消費端無害；NFR-171-05 本要求偏離 CC 時記錄理由，本項即記錄。
- OQ-2：**不設開關**，`permission_denied` 事件預設常開。與 CC 一致；避免設定面膨脹。
- OQ-3：**不遮蔽** `tool_input`（與 CC 逐字對齊；遮蔽破壞原樣性且誤傷率高）。文件須註明 `tool_input` 可能含敏感資料（FR-171-09）；若未來要遮蔽另立 REQ。
- OQ-4：denial **不持久化**至 session transcript；本 REQ 不含。SA-010 落地後另案評估。
- OQ-5：本 REQ 範圍限 CLI `--output-format json|stream-json`；SDK／嵌入式路徑存在後另案，行為與本 REQ 對齊。
- OQ-6：截斷上限——**不裁決，移交 Lead**（SA 標註「請 Lead 裁決」）。PM 不越權代裁。暫定傾向：不截斷（保留原文，hook 輸出原文屬 FR-171-04 硬性要求）；若 Lead 認為需上限，建議 64 KiB 並標註截斷。Lead 於派工工作單中明示。
- OQ-7：**帶** `uuid` 與 `session_id`（ommd 已有 session_id；成本低，利於與 result 關聯，對齊 CC 型別）。

## 紅線（不變）

- FR-171-05／FR-171-11／NFR-171-01：純新增；`is_error` 語意不變；`--output-format text` 逐位元不變。
- FR-171-08／NFR-171-02／NFR-171-03：零新增模型請求／網路 I/O／檔案寫入／遙測外發；`tool_input` 不落新檔案、不進新 log。
- FR-171-04：`message`／`decision_reason` **逐字保留**來源訊息（probe-b50eb0c N2：git-guard `已攔截：…` 不得改寫為摘要）。
- FR-171-07：`-p` 預設 deny 場景 result `permission_denials` ≥ 1 筆（D-012 場景最低保證）。
- NFR-171-04：順序＝發生順序；不去重、不排序；`permission_denials` 不得為 null／缺鍵。
- NFR-171-06：僅 O(1) 附加（沿用 stats 累積模式），不在 hot path 加鎖競爭。

## 範圍邊界（重申）

- 不含逐則答案標註（D-012，PM 已否決）。
- 不改 deny 預設語意（REQ-153 範疇）。
- 與 D-012-deny-doc（deny 預設文件化）平行互補，不重疊、不互相阻塞。
- N2「逐字保留 hook 訊息」已涵蓋於 FR-171-04，不另開 REQ。

## 派工前置

(1) 本裁決已完成（登錄＋里程碑＋OQ）；(2) Lead 於 M3 排程並裁決 OQ-6；未派工前不得實作。

## 登錄列

backlog 新增：`SA-171 | sa | … | Pending | Medium | lead | …`（見 commit）。
