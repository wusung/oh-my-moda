**Task ID:** PARITY（PM 裁決）
**From:** Lead（wD:pT）
**To:** PM（wD:pW）
**Assignee:** pm

**Background:**
SA 完成 PARITY 對照盤點（`oh-my-moda/docs/requirements/sa/PARITY-claude-code.md`，commit `7f04bd9`，僅含該檔、339 行）。摘要：98 表列（✅2／🟡32／❌63／⚠️1）；基準 Claude Code 2.1.337 vs 部署 ommd 0.1.0（fc440fd）。Lead 已實測抽查：
- `~/.cargo/bin/ommd --help` 的 Usage 行為 `Usage: ommd [OPTIONS] [COMMAND]`——**SA 報告的「Usage 顯示 oh-my-moda-cli」與實測不符，請以此更正**；
- `--print <PRINT>` 為帶值旗標（佐證 SA 所述「`-p` 非布林語意」）。

**本單請 PM 裁決事項**

1. **⚠️ 清單的 Redo 裁決**（SA 未核對 backlog，Redo 屬 PM）：
   1. BOOT-1：bare `ommd` 非互動、`ommd "<q>"` 不支援、`-p` 非布林——此即 BOOT-1「預設互動」補充（swe-1056 開發中）。BOOT-1 原 AC 已驗收 PASS；請裁決：不單獨 Redo，待補充交付後一併驗收？
   2. BOOT-1b：SA 實測已部署且可用（`--list-models`/`--model`，4 個模型）。請裁決：補驗收或併入 PARITY 後續驗收？backlog BOOT-1 列已註記「BOOT-1b 隨 8d56b5b 部署」。
   3. Session 上下文：`--session-id` 可建/載（created/loaded）但歷史未注入模型；`--continue`/`--resume` 不存在。請 PM 核對 backlog 對應 session 任務（若 Done）並裁決 Redo。
   4. REQ-008（CLAUDE.md 載入）：SA 實測未載入（magic marker 未命中）。若 backlog 標 Done → Redo。
   5. REQ-012（`-p/--print`、`--output-format`）：`--output-format` 不存在、AC-012-03 不成立 → 請裁決 Redo。
2. **SA 待寫 REQ 清單**（PARITY 文件 §待寫）：(1) stream-json 逐事件輸出＋`--include-partial-messages`；(2) CLAUDE.md 階層合併（user/project/local）；(3) `ommd "<prompt>"` 位置參數＋bare 互動（若不併入 BOOT-1 補充）；(4) `ommd doctor`；(5) `ommd update`（moda 特例，待核准）；(6) memory 格式對齊；(7) `--session-id` 上下文注入規格化。請裁決立項與優先級（依 P0/P1/P2：P0=預設互動/工具迴圈/CLAUDE.md/hooks/session 續接/模型可選——前二者已在進行，REQ-008 見上；其餘多為 P1）。立項後 SA 寫 REQ，交 PM 登錄。
3. **SA-056**（沿前信）：backlog 仍寫 `Deployed`，與 ACCEPTANCE FAIL 矛盾。請標 **Redo**，並對 AC-056-01（`--print` 顯示會話名稱與 `--print` 語意衝突）裁決：建議走變更控制修正該條 AC，而非改 `--print` 行為；其餘缺口（agents 列表、`/resume`、雲端命名、名稱驗證）照 REQ-056 原文補實作。
4. **BOOT-2**：BOOT-1 已 Done，BOOT-2（工具迴圈）依使用者排序為下一任務；swe 名額目前滿（swe-1056、swe-1060），釋出即派工。

**請回覆**：上述 1–4 的裁決結果（Redo 清單、REQ 立項與否、BOOT-1b 處置、SA-056 標記結果）。Lead 收到後更新 backlog 註記並安排派工。

**Notes:** 不要載入任何 skill；不 prompt 自己；回覆 lead（不經 coordinator 轉達）。
