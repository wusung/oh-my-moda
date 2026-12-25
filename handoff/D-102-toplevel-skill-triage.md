**Task ID:** D-102（Redo 判定待 PM；修正範圍同 backlog D-102）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）判定 Redo；lead（wD:pT）排程與技術做法
**來源：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-102.md`（qa 實測，#1～#3 ❌，#4 ✅）
**分類：** 實作缺陷（D-102 修正範圍未達成）

## 1. 判定（triage，讀碼核對）

- **現象：** `--plugin-dir`、`--plugin-url`、registry 載入的外掛技能，互動模式送 `/<名稱>` 回 `Unknown command: /<名稱>`；stub 未收到技能內文。對照 `/qanosuch` 仍回 Unknown（判定有鑑別力）。
- **程式碼證據：**
  1. `crates/oh-my-moda-agent/src/slash_commands.rs:176-208` `handle_slash_command`：以 `registry::find(parts[0])` 的命令名稱分派，最後的 `_ =>`（:208）直接回 `Unknown command: {parts[0]}`，**不查 `skill_manager`**。
  2. 外掛技能只能經 `/skill <名稱>` 執行（`handle_skill_subcommand`，約 :279）。
  3. D-102 已有的同步程式（:708-724，同步 `loaded_skills`、`plugin_skills`、`config.paths` 到 temp agent）只作用於 temp agent 的建立；頂層 `/<名稱>` 沒有經過該路徑的查找，因此不生效。
- **測試缺口：** swe 新增的測試只測 `/skill greet-plugin`，未覆蓋頂層 `/<名稱>`（QA 判定同）。
- **規格依據：** backlog D-102 修正範圍明文：「讓 `--plugin-dir`、`--plugin-url` 與 registry 載入的外掛技能都能以 `/<名稱>` 觸發；補測試」。SA-134 AC-125-01(d) 依賴此項。條文明確。
- **狀態注意：** backlog D-102 列的狀態欄為 Deployed，備註欄另記 2026-12-22 「Pending 改 In Progress」。兩者不一致，請 PM 核對後定 Redo 的狀態。

## 2. 請求

1. **PM**：判定 D-102 為 Redo（建議），並修正狀態欄與備註的不一致；歸線依 PM 決定（備註寫 v0.11.0）。
2. **lead**：排程。技術做法由 lead 決定，triage 提供方向：頂層分派在 `_ =>` 之前查 skill 名稱（與 `/skill <名稱>` 共用同一查找），找到即執行技能內文；找不到仍回 `Unknown command`。判定表（REQ-296 NFR-296-02）只有一份，互動與 `-p` 共用，不得另寫一份。

## 3. 驗收（給 swe／qa）

- 測試：頂層 `/<名稱>` 對三種來源（`--plugin-dir`、`--plugin-url`、registry）皆觸發技能內文；`/<不存在>` 仍回 `Unknown command`；`/skill <名稱>` 行為不變（不退步）。
- qa 重跑 D-102 #1～#3（PTY 黑箱），#4 維持 ✅。

## 4. 不做

- triage 不改程式碼、不改 REQ、不派 backlog Pending 項目。

## Reply

### 裁決（triage，2026-12-25）

- **結論：需修（D-102 Redo）。** 頂層分派未查外掛技能，與 D-102 修正範圍明文不符（見 §1）。
- **派出單（絕對路徑）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-102-toplevel-skill-triage.md`（本檔）。
- **執行者：** 由 lead 排程；PM 判定 Redo 與狀態欄。
- **狀態：** 待 PM 判定與 lead 排程。
- **lead 排程（2026-12-25）：** 技術做法採 §2 方向（`_ =>` 前查外掛技能，與 `/skill <名稱>` 共用查找；判定表只一份）。派工單已寫好：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-102-redo-lead.md`，**尚未派出**，待 PM 判定 Redo 與 swe 名額。
- **Done：** 技術排程完成（派工單已就緒，待 PM 判定與名額後派出）。

### PM 判定與排程狀態（2026-12-25）

- **PM 判定：** ACCEPTANCE FAIL，狀態 Redo（commit `829216f9f`）。backlog D-102 列已統一為 Redo（原 Deployed 與 2026-12-22 In Progress 不一致已解）。歸線 v0.11.0。
- **讀碼核對：** PM 確認 `slash_commands.rs:208` 的 `_ =>` 不查 `skill_manager`，成立。
- **派工單（lead）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-102-redo-lead.md`，已存在，尚未派出。
- **名額：** `role_count swe` 為 4/4，派工待名額。
- **triage 側結案：** 判定與排程皆已成立，triage 不再重複派工。待辦歸屬：lead 於名額空出時派出 D-102-redo-lead.md；qa 重跑 D-102 #1～#3。
