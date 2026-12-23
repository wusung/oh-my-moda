> **訂正（2026-12-23，SA-347，PM 已採用，REQ-310 OQ-1；REQ-310 批次 7 合入前，以下原條文仍是現行行為）。** 依 Claude Code 現行文件（model-config、env-vars、settings-reference）：
> - 視窗是「上下文多滿時壓縮」，不是「壓縮後保留多少」。
> - 值為 100K 以上的 token 數（`200000`、`500k`、`1M`；指令與旗標的 100～1000 視為千）或 `auto`。沒有百分比，也不以 `0` 關閉；關閉用 `autoCompactEnabled: false` 或 `DISABLE_AUTO_COMPACT=1`。
> - 沒有設定時，一般在模型的上下文上限附近壓縮，不是 50%。
> - 環境變數是 `CLAUDE_CODE_AUTO_COMPACT_WINDOW`，優先於指令、旗標與設定檔；設定後 `/autocompact` 只回報覆寫，不儲存。旗標優先於所有設定檔。
> - `/autocompact <值>` 依模型儲存在使用者設定的 `modelSettings`。
> - 受影響的條文：FR-094-01～03、FR-094-05、FR-094-06，AC-094-02～05。

# 功能說明
`/autocompact` 設定自動壓縮視窗（auto-compact window）：對話接近上下文上限時，Claude Code 自動摘要壓縮較早的對話以釋放空間。本設定決定「保留多少 token」，不是「何時觸發」的佔比；預設保留 50%。

# Claude Code 行為（來源）
基於官方文件 model-config「Set the auto-compact window」與 commands 表 `/autocompact`（2026-12 擷取，verbatim 節錄）：
- 指令：`/autocompact`（無參數 → 開互動滑桿，顯示目前百分比與 token 數，Enter 確認）；`/autocompact <value>` 直接設定，立即套用於下次 compaction 並儲存為預設。{: .doc}
- 值格式：token 數（如 `100000`）或上下文百分比（如 `50%`，**百分號必填**）；commands 表亦列出 `auto` 可把視窗還原為依模型調校的預設、以及 `500k` 這類 k 後綴寫法（v2.1.221+），細節以設定參考為準。{: .doc}
- 其他設定入口：`--autocompact <value>`（單次啟動）；環境變數 `CLAUDE_CODE_AUTOCOMPACT_WINDOW`；設定檔 `autoCompactWindow`（settings，對新 session 生效並儲存為預設）。{: .doc}
- 預設：50%。超過模型上下文窗口的 token 數 → 保留整個窗口。`0` → 關閉自動壓縮（上下文填滿為止，之後只能手動 `/compact`）。{: .doc}
- 滑桿只在所選模型上下文 ≥ 100K tokens 時可用；顯示為佔上下文的百分比，footer 顯示 token 數。{: .doc}
- commands 表補充：`/autocompact` 無參數開對話框顯示目前視窗；需 Claude Code v2.1.221+。{: .doc}

# 使用者故事
作為長對話使用者，我想控制自動壓縮保留多少上下文——想保留更多脈絡就調大視窗；想省 token/加快回應就調小；不想要自動壓縮就設 0。

# 功能需求 (FR)
- FR-094-01：系統必須實作 `/autocompact`（無參數→滑桿/對話框顯示目前值；`<value>`→直接設定），值接受 token 數與百分比（百分號必填）。
- FR-094-02：設定優先序：`/autocompact`（即時）＞ 啟動 flag `--autocompact`（僅該 session）＞ 環境變數 `CLAUDE_CODE_AUTOCOMPACT_WINDOW` ＞ settings `autoCompactWindow`（新 session 預設）＞ 預設 50%。（文件未明示完整優先序鏈；此處依「即時 > 環境/啟動 > 設定檔 > 預設」歸納，見開放問題。）
- FR-094-03：百分比值依當前模型上下文窗口換算；token 值若超過窗口則保留整個窗口；`0` 關閉自動壓縮（之後僅 `/compact` 手動壓縮）。
- FR-094-04：滑桿 UI 僅在模型上下文 ≥ 100K tokens 時提供；footer 顯示 token 數、對話框顯示百分比；Enter 確認、無參數確認目前值。
- FR-094-05：`/autocompact`、`--autocompact`、`CLAUDE_CODE_AUTOCOMPACT_WINDOW`、`autoCompactWindow` 值格式一致（token 數或 `N%`）。
- FR-094-06：新值套用於「下一次」compaction，不中斷進行中的回合；設定後回寫為使用者預設（settings）。

# 非功能需求 (NFR)
- NFR-094-01：自動壓縮不得遺失未落盤的對話語義（摘要品質不在本 REQ 範圍，但觸發邊界必須可預期、可測試）。
- NFR-094-02：設定值非法（如 `abc`、`101%`、負數）必須報錯且不變更既有設定。
- NFR-094-03：`0` 關閉自動壓縮時，上下文塞滿前不得靜默截斷或遺失訊息；應明確提示使用者執行 `/compact`。

# 驗收條件（可測試）
- AC-094-01：`/autocompact` 無參數 → 顯示對話框含目前百分比與 token 數；Enter 後不變更。
- AC-094-02：`/autocompact 50%` 於 200K 模型 → 下次 compaction 保留 100K tokens；`/autocompact 600000` 於 200K 模型 → 保留整個 200K。
- AC-094-03：`/autocompact 0` → 自動壓縮停用；對話填滿窗口時出現明確提示而非靜默失敗。
- AC-094-04：`CLAUDE_CODE_AUTOCOMPACT_WINDOW=25% claude` → 新 session 以 25% 生效；`/autocompact` 對話框顯示 25%。
- AC-094-05：settings 設 `autoCompactWindow: "30%"` → 新 session 預設 30%；`/autocompact 80%` 後顯示 80% 且 settings 被更新為 80%。
- AC-094-06：`/autocompact 101%` 或 `autocompact abc` → 錯誤訊息、設定不變。

# 相依
- REQ-011-config-layers（settings 讀寫 `autoCompactWindow`）。
- REQ-080-context-command（`/context` 顯示用量，與 auto-compact 閾值互動）。

# 建議里程碑
M2 — 與 context 管理同批；實作面小（解析＋一個閾值比較）。

# 開放問題
- 文件未明示 `/autocompact`（無參數、滑桿）在 <100K 上下文模型的行為（應隱藏或降級為文字輸入？）。
- `auto` 值與 `500k` 後綴是否為正式語法（僅 commands 表提及，model-config 未載）？需以實測或最新版文件確認。
- `autoCompactWindow` 在 `.claude/settings.json`（專案層）與 user settings 的優先序？
