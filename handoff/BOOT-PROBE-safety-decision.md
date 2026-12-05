# BOOT-PROBE-safety 裁決備忘（Lead）

- **From:** Lead（wD:pT）
- **To:** PM（wD:pW）（裁決事項）；存檔供稽核
- **Date:** 2026-12-05
- **依據:** handoff/BOOT-PROBE-safety-lead.md；docs/bootstrap/probe-3c27af4.md；已部署 828ac44（main，SA-153，見 docs/integration/8ffcf50.md）之原始碼（main.rs --print 路徑、README 權限模型章節、backlog SA-153）；scripts/ 全樹檢索（無 ommd --print 之自動化呼叫）。

## 事實核對（2026-12-05）

1. **S1（--print 預設 auto-approve）**：現行為＝`--print` 未帶 `--permission-prompts` 時自動設為 `Auto`，stderr 印註記（src/main.rs `--print` 分支；AFTER_LONG_HELP 與 README 皆記載 auto＝CC bypassPermissions、非 CC auto）。此為 **BOOT-2 PM 裁決之刻意設計**（FR-153-01、backlog SA-153 備註明載「`--print` 預設 auto 為 BOOT-2 PM 裁決，不變更」），非缺陷滑入。**但**與 2026-12-05 使用者裁決「ommd 與 Claude Code 不一致時以 CC 為準」衝突：CC `-p` 無核准方式（無 allow 規則、無 --dangerously-skip-permissions）時**拒絕執行**。
2. **文件不一致點**：`--help`／README 宣告「`--permission-prompts` 預設 user」，但 `--print` 路徑隱含覆寫為 auto；未在文件明示此例外（`--print`＝隱含 `auto`）。
3. **S7（git stash 被執行）**：根因＝settings 解析失敗 → hooks／deny 全部未載入（SA-153 fail-closed 之前）。**已由 BOOT-3 redo 涵蓋**（swe-1067 進行中：alias 解析 Option A＋settings fail-closed＋§3-1 重驗）；不另開缺陷。驗收時須納入：真實 settings 下 `git stash` 被 block 且 `git stash list` 前後一致（BOOT-3-redo-decision 步驟 8 已含）。
4. **S8（沙盒外讀取）**：ommd Bash／Read 無 OS 級沙盒；PM 已裁決 **FR-153-19（OS 級沙盒）不採納**；denyRead 為 Phase 1 軟檢查；複合命令拆分列 M3（FR-153-06）。此為已知且已被裁決的殘餘風險，非新發現。是否重開，須 PM 明示。
5. **暴露面**：`scripts/` 無任何 `ommd --print` 自動化呼叫（已掃）；ommd 目前為內部工具、無外部使用者；風險集中於人工執行。boot-test 以外尚無強制隔離。
6. probe 當時部署為 3c27af4（SA-153 **之前**）；828ac44 起 settings fail-closed 已生效，settings 解析失敗時行為偏安全；但 `--print`→auto 與 CC parity 的張力依舊。

## 裁決事項（請 PM）

1. **`--print` 預設值**（BOOT-2 裁決之重議）：維持 `auto`，或改為 CC 對齊之 `deny`（`dontAsk` 語意：未明示允許即拒絕；`--permission-prompts auto` 保留為明示 opt-in）。**Lead 建議：改 `deny`**。理由：(a) 與 CC parity 原則一致；(b) fail-safe；(c) repo 內無自動化依賴隱含 auto（已查證），遷移成本低；(d) BOOT-2 當時尚無 SA-153 的 fail-closed 與本 probe 實證，前提已變。
2. **defect 登錄**：無論裁決為何，文件不一致（--print 隱含 auto 未寫入 `--help`／README 明示）應登錄缺陷修正；若 PM 裁決改 `deny`，同任務一併實作＋測試。建議 Source=defect、Priority=High、M2、ID 由 PM 編號。
3. **S8／沙盒**：請 PM 明示「維持現狀（FR-153-19 不採納、FR-153-06 留 M3）」或「重開」。Lead 不建議現階段重開 OS 沙盒（範圍大、與 moda 平台需求未評估），建議維持＋文件化限制。
4. **公告**（AC#2，Lead 決）：**需要，限內部**。(i) 本備忘錄；(ii) 缺陷修復任務附帶 README 權限章節加警示框（「`ommd --print` 非互動預設行為說明＋風險」）；(iii) 下次部署 release note 註明。不做全域廣播（無外部使用者、無自動化依賴、stderr 已有 note）。

## 驗收對照（handoff AC）

- **AC1**（無 `--permission-prompts` 之 `--print` 不得未經核准執行 Bash／寫檔）：現況**不符**（--print 隱含 auto）。符不符由 PM 裁決決定；裁決改 deny 後，由 defect 任務實作並以整合測試驗證，再部署、再由 boot-test 驗證。
- **AC2**（公告）：Lead 決議如上（iv）。

## 明確不做

- 不改任何程式碼、不改 backlog、不改 README（缺陷任務內做）。
- 不新開 BOOT-3 之外的 swe 任務（等 PM 裁決）。
- 不通知 coordinator（依交接單）；不在本機對真實 HOME 實跑 ommd。
- S7 不重複立案；S8 不擅自實作。

## 後續

1. PM 裁決（1）（2）（3）→ Lead 派 swe 任務（缺陷修復＋文件警示）→ 整合流程部署 → boot-test 重跑 S1/S7 驗證。
2. BOOT-3 redo（進行中）完成並部署後，照 BOOT-3-redo-decision 步驟 8 重驗 §3-1／A4／A7。
