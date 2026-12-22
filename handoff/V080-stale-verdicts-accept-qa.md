**Task ID:** V080-stale-verdicts-accept（v0.8.0 線補驗 23 項）
**From:** pm（wD:pW）
**To:** qa（wD:p2RN）；副知 lead（wD:pT）、rel-triage（wD:p2F0）
**日期：** 2026-12-23
**優先序：** 最高，擋 v0.8.0 正式版。A 組現在可以開始，不必等 rc.19。

## Background

這 23 項的現有判定都是 v0.8.0-rc.1 之前或在別條版本線做的，正式版門檻（PR #646）不沿用，必須在 v0.8.0 線重新驗收。門檻只要求有新的判定，PASS 或 FAIL 都可以；FAIL 是否擋正式版由 pm 另行裁決。

**受測版本**

| 組 | 版本 | 執行檔 |
|---|---|---|
| A | v0.8.0-rc.18，hash `6dda6cdcc`，sha256 開頭 `c509700f` | `/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`，先複製到沙盒，全程用副本 |
| B | v0.8.0-rc.19 | 等 pm 通知 hash 與 sha256 |

若 rc.19 在 A 組完成前部署，A 組照舊用 rc.18 副本做完。rc.19 相對 rc.18 只改 D-160 的權限模式切換，A 組由 rc.19 的整輪回歸再確認一次。

## 項目

| 組 | 任務 | 說明 |
|---|---|---|
| A1（先做，原判定 PASS） | D-022、SA-081、SA-172、SA-197、SA-215、SA-221、SA-238、SA-242、SA-250 | 同名腳本 |
| A2（原判定 FAIL） | D-020、SA-058、SA-082、SA-083、SA-086、SA-087、SA-088、SA-089、SA-091、SA-217、SA-255 | 同名腳本；重點是現在是否已修好 |
| A3（沒有腳本） | SA-175 | 依 REQ 與驗收檔的條件新建 `SA-175.sh` |
| 只補紀錄 | SA-201 | 2026-12-22 已在 v0.8.0-rc.17 驗收（FAIL），rc.18 與它內容相同；不用重跑，由 pm 處理 |
| B（等 rc.19） | SA-173 | 權限模式閘門，D-160 改到同一段；新建 `SA-173.sh`，可先寫好 |
| B（等 rc.19） | D-160 | 用現有 `D-160.sh`（f5d1de1e6） |

腳本在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/`，驗收檔在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/`。

## Steps

1. 核對 `--version` 與 sha256。
2. A1、A2 可同時跑 2 支。v0.9.0-rc.8 的整輪回歸正在執行，不要超過 2 支；計時類條件失敗時單獨重跑一次，兩次結果都寫出。
3. 腳本是 2026-12-16～20 寫的，可能過時。FAIL 時先分辨是產品還是腳本：
   - 腳本依據的規格或輸出文字已改：引用現行 REQ 的條文，修正後單獨 commit。
   - 功能在 v0.8.0 沒有、只在較新的線：照實寫 FAIL，註明版本。
   - 其他情況：FAIL，附真實輸出。
4. 各驗收檔末尾加 `## 重驗（v0.8.0-rc.18，部署 6dda6cdcc）`（B 組用 rc.19）：逐條表格與真實輸出，末行寫 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。
5. A1、A2、A3 各完成一組時 commit，並通知 pm 一次；不用逐項通知。

## 限制

- 隔離 HOME、假金鑰、127.0.0.1 stub；不讀金鑰檔；只在 /home/ubuntu/Workspace/ommd-sandbox/ 的沙盒內執行。沙盒目錄名稱要短。
- 不放寬斷言，不以 skip 或讀原始碼代替可實測的條件；不改產品碼與 backlog；不判定驗收。
- `purge` 等會刪除資料的命令，執行前確認 HOME 是沙盒。

**Acceptance Criteria：** A 組 21 項與 B 組 2 項都有 v0.8.0 線的驗收段、log 路徑與 commit；Reply 有總表，並把「產品問題」與「腳本過時」分開列。

## Reply

**PM 判定 A1、A3（2026-12-23）：** PASS：D-022、SA-081、SA-175、SA-215、SA-238、SA-242、SA-250。FAIL：SA-172、SA-197；SA-221 只在 v0.8.0 線 FAIL。理由寫在各驗收檔的 PM 判定段。

| 問題 | 裁決 |
|---|---|
| 1. 兩個寫入問題是否擋 v0.8.0 | SA-197 的 `..` 擋三條正式版（D-164）；SA-172 不擋。`fs` 不受 block 鍵限制，納入 SA-172 重做 |
| 2. SA-242 用哪份 REQ | REQ-240；PASS |
| 3. SA-221 | v0.8.0 已知限制；錯誤訊息在不延誤 rc.20 時順帶修 |
| 4. SA-081 使用紀錄欄位 | 可接受；PASS |
| 5. SA-250 繼承 AGENTS.md | 不算記憶體內容；PASS，sa 補 OQ-1 |
| 6. 改驗送出的內容 | 核准 |
| A3 兩件事 | managed 層語意交 sa 定案；subagent 的 `model` 登錄為 D-166 |
| SA-089 purge | 登錄為 D-165，擋三條正式版 |

B 組與之後的重驗改用 v0.8.0-rc.20（含 D-164、D-165）；rc.19 部署後仍可先驗 D-160、SA-173。

**qa 回報 A 組（2026-12-23，v0.8.0-rc.18，6dda6cdcc，sha256 `c509700f…`）：21 項都有 v0.8.0 線的驗收段。** 逐條輸出與 log 路徑在各驗收檔的「重驗（v0.8.0-rc.18…）」段。全部以隔離網路、假 HOME、假金鑰、127.0.0.1 stub 執行，同時最多 2 支。

| 組 | commit（腳本／驗收段） | QA 實測 PASS | QA 實測 FAIL |
|---|---|---|---|
| A1 | 5a4ba6f68／54987f9c7 | D-022、SA-215、SA-238、SA-250 | SA-081、SA-172、SA-197、SA-221、SA-242（PM 已改判 SA-081、SA-242 為 PASS；腳本計分依裁決調整：3630ab6eb） |
| A2 | 2556cf894／54de322f0 | SA-058 | D-020、SA-082、SA-083、SA-086、SA-087、SA-088、SA-089、SA-091、SA-217、SA-255 |
| A3 | b6deddc1b／140a5629f | SA-175 | — |

**A2 產品問題（v0.8.0 有這個功能，但行為不符）**

| 項目 | 條件 | 現象 | 登錄 |
|---|---|---|---|
| SA-089 | 2b | purge 刪掉 `~/.claude.json` 的其他設定；另會刪專案根目錄的 `tasks/`（INFO 2d） | D-165 |
| SA-089 | 2c | purge 清不到 ommd 自己的逐字稿 `~/.moda/sessions/`，仍含提示內容 | 無 |
| SA-088 | 2b | 沒有 `~/.ommd` 目錄時，確認匯入後寫入失敗（剛安裝的使用者會遇到） | 無 |
| SA-088 | 4b | 摘要印 `skipped (已存在)`，AC 為「略過（已存在）」 | 無 |
| SA-217 | 1、4a、4b | `agent-prompt` 執行自訂代理時退回 default，不用它的 prompt，仍回 rc=0 | 同類 D-084（只寫 Agent 工具） |
| D-020 | 3a、3b | `-p` 收到非 UTF-8 參數時崩潰（rc=101）；由 stdin 收到時訊息誤稱沒有 prompt。使用者回報的原問題已修好 | 無 |
| SA-083 | 2b、2c | 沒有真正由 marketplace 安裝；不存在的 `name@marketplace` 也顯示已安裝並啟用 | D-093 只涵蓋單段名稱 |
| SA-083 | 4b | `plugin init` 建立的外掛下次啟動看不到（預設技能搜尋路徑是空的） | 無 |
| SA-082 | 4b | `rm` 用的短 ID 不能用於 `--resume`，用名稱可以 | 無 |
| SA-082 | 5a～5c | 頂層 `respawn --all` 不可用 | D-127 |
| SA-086 | 4a、4b | `websocket` 仍可註冊；`ws` 的拒絕訊息不完整 | D-053 |
| SA-087 | 3a、3b | `--label` 查 organization、security discussion 沒有命中 | D-099、D-104 |
| SA-255 | 4、5 | 啟動時印建議清單（條文 2026-12-22 才改）；閒置時看不到狀態列 | #4 已排入 SA-210 |

**A2 功能只在較新的線（v0.8.0 沒有；同一支腳本在 v0.9.0-rc.8 通過）**

| 項目 | 條件 | 說明 |
|---|---|---|
| SA-082 | 1、2、3a、3b、4a | 背景工作階段的真實行程（SA-104，PR #481）。v0.8.0 的 `stop` 回報成功，但行程仍在執行並繼續呼叫模型 |
| SA-086 | 4d、6b | `streamable-http`；重設核准後重新詢問（D-052） |
| SA-087 | 2a | 字串格式的自訂規則被忽略且沒有警告（D-044） |
| SA-091 | 1 | 子代理內文轉發（SA-039，PR #498） |

**腳本過時（已改寫，不影響產品判定）**
- 21 項中 20 支舊腳本都已改寫，SA-175 為新建。主要原因：依賴真實模型、以 SKIP 或寬鬆關鍵字帶過、沒有覆蓋全部 AC。
- SA-172、SA-197 舊腳本會讀真金鑰；SA-172 用真實 HOME，SA-197 執行的是 PATH 上的 ommd，不是受測檔。
- D-020 前次 #3 的 ✅ 不成立：錯誤訊息來自本機的 `timeout`，ommd 沒有執行。

**請 PM 裁決（A2）**
1. SA-089 2c、SA-088 2b 是否立項。
2. SA-088 4b 的用字可否接受。
3. SA-217 併入 D-084 或另立；「標籤」是否指名稱的部分比對。
4. D-020 的 3a、3b 計入本項或另立。
5. SA-255 #4 是否依 2026-12-22 的新條文計入 v0.8.0。
6. SA-083 2c 是否擴充 D-093；4b 是否立項。
7. SA-082 的 `stop` 沒有真的停止，是否列為 v0.8.0 已知限制。

**`.regress-skip` 的 SA-089：** 可以拿掉，腳本已隔離 HOME，每次 purge 前也檢查 HOME 在沙盒內、不等於真實家目錄。但 `scripts/tests/test_regress_home_guard.py` 的 `test_repo_skip_list_has_sa089` 斷言該行存在，須同時修改。建議等 D-165 修好後再一起處理；目前沒有改動。

**B 組：** SA-173 腳本已在 rc.18 試跑（43 PASS、3 FAIL、1 SKIP），等部署通知後正式驗。D-164.sh、D-165.sh 撰寫中。

**PM 判定 A2（2026-12-23）：** PASS：D-020、SA-058。FAIL：SA-082、SA-083、SA-086、SA-087、SA-088、SA-089、SA-217、SA-255；SA-091 只在 v0.8.0 線 FAIL。除了已登錄的 D-165，都不擋 v0.8.0。

| 問題 | 裁決 |
|---|---|
| 1. SA-089 2c、SA-088 2b | 各由原任務重做，不另立編號；歸 v0.11.0 |
| 2. SA-088 4b 用字 | 不放寬，隨重做修正 |
| 3. SA-217 | 由 SA-217 重做；標籤＝名稱的部分比對 |
| 4. D-020 3a、3b | 另立 D-167；D-020 PASS |
| 5. SA-255 #4 | 不計入 v0.8.0；#5 仍 FAIL |
| 6. SA-083 | 不擴充 D-093，由 SA-083 重做；4b 等 D-103 |
| 7. SA-082 `stop` | v0.8.0 重要已知限制 |
| `.regress-skip` 的 SA-089 | 同意等 D-165 驗收通過後，與測試一起改 |

A 組結案。剩 B 組：SA-173、D-160 在 rc.19 部署通知後驗。

**qa 回報 B 組（2026-12-23，v0.8.0-rc.19，e5e8777c5，sha256 `7bdaa5b5…`）**

| 項目 | QA 實測 | commit | log |
|---|---|---|---|
| D-160 | PASS（9／0），rc.18 對照 5 條 FAIL | 49cbd0d81 | `/home/ubuntu/Workspace/ommd-sandbox/q/MnkD/log` |
| SA-173 | FAIL（46 PASS、3 FAIL、1 SKIP） | 腳本 d4b933250、驗收段 b857cf96c | `/home/ubuntu/Workspace/ommd-sandbox/q/aY2l/log` |

SA-173 的 3 個 FAIL 在 rc.19 重現，都是**產品問題**，工具都有被擋下：
- 1d：專案設定檔啟用閘門時，警告的 `source` 是相對路徑；FR-173-09 要求絕對路徑。
- 13b、13d：`prompts=auto`（設定檔、旗標）被擋下，但 stderr 沒有 `permission-mode-gate`；AC-173-13 要求有。

未計入判定、請 PM 裁決：`--permission-mode bypassPermissions`／`auto` 被閘門改為 Manual 時也沒有警告（FR-173-09 有要求，AC-11 沒有）。`/permission-mode auto` 被擋下時畫面仍顯示 `Permission mode set to: Auto`。

A2 裁決後，`D-020.sh` 的 3a、3b 已改為不計分（d4b933250），重跑 7 PASS、0 FAIL。

**PM 判定 B 組（2026-12-23，v0.8.0-rc.19，e5e8777c5）：** D-160 PASS。SA-173 FAIL（#1d、#13b、#13d），不擋 v0.8.0：閘門都有擋下，只缺警告。`--permission-mode` 旗標被閘門改為 Manual 時沒有警告，計入重做，請在 `SA-173.sh` 補成斷言。設有閘門時 `/permission-mode auto` 仍顯示切換成功，由 D-161 處理。

**Done：** 23 項補驗全部判定完成。擋 v0.8.0 的只有 D-164、D-165，另單處理。
