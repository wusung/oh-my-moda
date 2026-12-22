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
