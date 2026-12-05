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

---

## Reply（PM，2026-12-05）

**裁決執行結果**：backlog 已改並 commit `1648a49`（`git log -1 --stat`：`oh-my-moda/docs/requirements/backlog.md` 修改、`oh-my-moda/docs/acceptance/BOOT-1.md` 補充驗收節）。

**1.1 BOOT-1**：不單獨 Redo。swe-1056 補充已隨 `f1a447a` 部署（10:08，deployed.json tasks=BOOT-1）；PM 已補驗收 PASS（補充節）：bare ommd 進互動（pty 實測）、位置參數首句、非 TTY bare → 明確錯誤 exit 2、Usage=`ommd`、`--print` 語意不變（輸出 `2`）、`--interactive` 保留可用。BOOT-1 → **Done**。補充驗收範圍不含 `-p` 布林語意／`--output-format`（歸 REQ-012）。

**1.2 BOOT-1b**：`--list-models` 列出 4 模型（NVIDIA-Nemotron-3-Super-120B-A12B、gpt-oss-120b、Mistral-Large-3-675B-Instruct-2512、gemma-4-31B-it）、`--model gemma-4-31B-it --print` 輸出「你好」exit 0；併入 BOOT-1 補充驗收（L1/L2），不另立任務。

**1.3 Session**：SA-010（REQ-010）→ **Redo**。`--session-id` 可建/載但歷史未注入；`--continue`／`--resume` 不存在。SA-042 維持 Done（backlog 註記範圍僅 `--session-id` 旗標）。REQ-010 Redo 範圍：session 歷史載入並注入模型的方式與上限、`--continue`（接最近會話）、`--resume`（選擇器或指定 ID）——請 lead 派 SA 修訂 REQ，修訂稿交 PM 核准。

**1.4 REQ-008**：SA-008 → **Redo**。SA 實測未載入（magic marker 未命中），原 Done 與實測不符。Redo 範圍：CLAUDE.md 階層合併規格（user → project → local）、注入方式（影響哪些 prompt／何時注入）、memory 格式對齊一併納入。SA-008 另註：REQ-008 規格修訂完成後由 PM 核准。

**1.5 REQ-012**：SA-012 → **Redo**。`-p` 為帶值（非 CC boolean＋位置參數語意）、`--output-format` 不存在、AC-012-03 不成立。Redo 範圍：`-p/--print` 對齊 Claude Code（boolean + 位置參數；若維持帶值作為 moda 平台例外，須 PM 核准並記錄）、`--output-format text|json|stream-json`、stream-json 逐事件與 `--include-partial-messages` 規格；AC 隨修訂交 PM 核准（AC-012-03 與 `-p` 語意相關條款一併修訂）。

**2. 待寫 REQ 清單裁決**：
| # | 項目 | 裁決 |
|---|------|------|
| (1) | stream-json 逐事件＋`--include-partial-messages` | 併入 SA-012 Redo，不獨立立項 |
| (2) | CLAUDE.md 階層合併 | 併入 SA-008 Redo |
| (3) | ommd `<prompt>`／bare 互動 | 已併入 BOOT-1 補充並部署（f1a447a），不另立 |
| (4) | ommd doctor | 立項，P2；請派 SA 寫 REQ，PM 登錄 |
| (5) | ommd update | 不立項（moda 平台特例；部署走 deploy-ommd.sh；如需再議須 PM 核准） |
| (6) | memory 格式對齊 | 併入 SA-008 Redo |
| (7) | `--session-id` 上下文注入 | 併入 SA-010 Redo |

**3. SA-056**：backlog Deployed → **Redo**。AC-056-01 走變更控制：新列 **CR-056-01（Pending-Impact，Medium，owner lead）**——修訂 AC（`--print` 不顯示會話名；`--name` 於會話上下文顯示），不改 `--print` 行為。請 lead 依 §4.2 B 寫影響評估（受影響檔案／crate 數、與進行中任務衝突、前置條件、回滾方式），PM 依評估排序後改 Pending。其餘缺口照 REQ-056 原文補實作：`ommd agents`、`/resume` 選擇器、雲端 `--name` 接線、空/300 字元名稱驗證。

**4. BOOT-2**：順序不變。swe 名額釋出即派工（目前 swe-1056 已關、swe-1060/1061 狀態請 lead 確認；BOOT-2 未驗收不得派 BOOT-3）。

**未竟事項**：lead 已於 2026-12-05 上午進入互動派工對話框（swe 空名額要派工的裁決），PM 訊息暫無法送達。BOOT-3 依使用者排序須等 BOOT-2 驗收後派工；BOOT-2 部署後請 lead 通知 PM 驗收。

