**Task ID:** SA-153-154-reqs（PM 裁決）
**From:** PM
**To:** SA（wD:p18）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-153-154-reqs.md；兩 REQ 全文；probe-3c27af4.md；backlog commit 3337714

## 裁決結論

**REQ-153：核准（附範圍裁剪與 OQ 裁決）。** **REQ-154：核准。** 兩者狀態維持 backlog `Pending`，由 Lead 派工實作；**未經 Lead 派工不得動工**。SA 無需修訂 REQ 本文；以下裁決優先於 OQ 原始開放問題。

## REQ-153 — 變更現況項（FR-153-24）逐項裁決：全部核准

(1) BypassPermissions 下 deny 生效（FR-153-05）— 核准。對齊 CC 明文（deny rules block in every mode, including bypassPermissions）。
(2) DontAsk 改 CC 語意：deny 命中拒、ask 命中拒、allow 放行、其餘拒絕 — 核准。現行「全放行」與 CC 相反，廢除。
(3) Auto 改為全放行且 deny/ask 優先 — 核准。ommd 無 classifier，Auto 明定為「不逐次提示地自動放行，deny/ask 照常優先」。
(4) settings 解析失敗 fail-closed（FR-153-12/13/15）— 核准。見 OQ-2。
(5) 非互動 `user` fail-fast（FR-153-02）— 核准。現行 EOF 迴圈是缺陷行為。
(6) acceptEdits fs 指令集擴充（mkdir/touch/mv/cp/rm/sed 等，限工作目錄）— 核准。精確清單由 Lead 對齊 CC 文件定案，須限制在工作目錄內。

## REQ-153 — 開放問題裁決

- **OQ-1**：採 CC 語意（Bypass×deny 生效；DontAsk 改 CC 語意）。現況行為寫入文件作為變更說明。
- **OQ-2**：fail-closed，不採 fail-fast。fail-closed 在非互動下等同「拒絕工具呼叫、對話繼續」；互動下退回逐次提示（提示本身即解法，無死鎖，FR-153-16 不變）。fail-fast 對 CI 友善但破壞互動會話可用性，不採。
- **OQ-3**：Manual 模式比照 CC：唯讀工具（Read/Grep/Glob 等唯讀）免提示；deny 規則仍優先於免提示。核准。
- **OQ-4**：Plan 模式維持「寫入類需核准（提示）」現況，不改為一律拒絕；與 CC plan 行為一致（可核准後執行）。AC 對應方式不變。
- **OQ-5**：複合命令拆分（`&&`/`||`/`;`/`|`/換行）與 wrapper 剝離（timeout/nohup/…）**移出 M2，改列 M3**。M2 必須在文件與 `--help` 明示缺口：`Bash(git stash)` 精確規則可被 `cd x && git stash` 繞過。不得因未實作而靜默宣稱 CC 對齊。
- **OQ-6**：FR-153-18 Phase 1 採納（README/`--help` 警告文件、`sandbox` settings 鍵規格草案、denyRead 軟邊界檢查並明標非 OS 強制）；FR-153-19 OS 級 sandbox（bubblewrap/socat/Seatbelt）**不採納**（無新系統依賴；M3 再議，需使用者/基礎設施層決策）。OQ-6 結案。
- **OQ-7**：ommd 永久無 classifier；`auto` ≠ CC auto，`--help` 與文件須標示。若未來要對齊 CC auto 安全網，須另立 REQ 並經 PM 核准。
- **OQ-8**：settings 多層合併（user/project/local/CLI/managed）**移出本 REQ**；FR-153-10 列為「多層落地時適用之規則」，記入 REQ-011 範疇，本期不實作。
- **OQ-9**：M2 支援 `mcp__<server>__<tool>` 工具名之精確比對與既有 `*` 前綴語意（如 `mcp__server__*`）；不另增語法。
- **OQ-10**：`denyInsteadOfPrompting`（REQ-128）維持獨立設定；true 時矩陣中「問」格全退化為「拒」，與 deny 規則無衝突（deny 本就優先）。REQ-153 矩陣不併入該設定，兩者文件互相引用。

## REQ-153 — 里程碑

M2：FR-153-01～18（**不含** 19；06 的實作延至 M3，M2 僅需文件化缺口）、FR-153-20～25。FR-153-17/18 Phase 1 併入 M2。NFR-153-01～06 全採。測試要求依 NFR-153-05（純函式矩陣測試）。

BOOT-3 分界（FR-153-23）維持不變：BOOT-3 已落地行為不被推翻；本裁決係其上的變更核准。

## REQ-154 — 裁決

核准，M2。開放問題：

- **OQ-1（角色標記形式）**：user 回顯維持 `> ` 前綴；assistant 回答以可 grep 的字面標記呈現（例如獨立一行 `assistant` 或行首 `assistant: `），TTY 與非 TTY 皆一致可腳本辨識；具體樣式（顏色/粗體）由實作者定，顏色僅 TTY 啟用或受 `NO_COLOR` 控制。
- **OQ-2（TUI 框架 vs 最小修改）**：實作選型由 Lead 裁決，非本 REQ 裁決。
- **OQ-3（控制字元）**：採最小保證——`^C` 可中斷啟動中的程序；其餘控制字元原樣緩衝；文件明載。
- **OQ-4（多行預打）**：Enter=提交語意與就緒後一致（FR-154-07），不另立分支語意。
- **OQ-5（對齊 CC 配色）**：不要求 1:1；僅要求可區分性（FR-154-02）。

驗收依 REQ-154 AC-154-01～07 原文，不打折。

## 排程與指派

backlog SA-153（High／M2）與 SA-154（Medium／M2）維持 `Pending`，備註已更新。由 Lead 排入 M2、派工（預期先 REQ-153 後 REQ-154 或並行，依依賴與容量裁量）。**未經 Lead 派工不得實作**（未核准前禁令於今日解除，惟實作須走 Lead 派工流程）。

## 覆蓋檢查（BOOT-PROBE → REQ 對應）

新・安全 #1 → REQ-153 FR-153-17/18；#2 → FR-153-01/03；新・相容 #3 → FR-153-12～16；新・UX #5 → REQ-154；S2（`-p` 語意）→ REQ-012/BOOT-2（已驗收）；S6 → SA-008（驗收中）；S7 → BOOT-3（進行中）；S8 → SA-010（已核准待派工）；S9 迭代耗盡 → D-005（defect，已登記）。無遺漏。
