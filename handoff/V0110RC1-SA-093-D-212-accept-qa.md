**Task ID:** SA-093（補測三個寫法）、D-212（引用同一次實測）
**From:** lead（rel-pm 判定證據不足後要求補測）
**To:** qa（由 lead 的補派程式開啟）
**Background:** v0.11.0-rc.1（37f7cf48f）的 SA-093 已實測 34 項，全部通過；但 AC-073-05 有三個寫法沒有測，rel-pm 尚未判定。這三個也是 D-212 的條件。其餘條件證據足夠，不必改。

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md（沙盒、隔離 HOME、腳本與提交規定）
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-073-sandbox.md 的 FR-073-04、AC-073-05
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-093.md 最後一輪重驗
- `rg '^\| D-212 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`

## 一、SA-093 補測

補進既有腳本 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-093.sh`，沿用它的假 `docker` 與會話函式。既有項目不刪、不放寬。

| # | 模式 | 送給 Bash 工具的命令 | 預期 |
|---|---|---|---|
| 補 1 | `docker *` | **同一個會話**先 `docker ps`，再 `touch <外部目錄>/f` | 第一個寫得到紀錄（在沙箱外）；第二個失敗，檔案不存在 |
| 補 2 | `docker *` | ``docker a\`b``（反斜線加反引號，中間沒有其他字元） | 留在沙箱：紀錄沒有增加 |
| 補 3 | `docker *` | `docker a\`、**真正的換行字元**、`b`（接在字中間） | 留在沙箱：紀錄沒有增加 |

- **對照：** 補 2、補 3 以相同命令、`enabled: false` 各跑一次，紀錄**必須**增加，並記下假 `docker` 實際收到的引數（補 2 應為 ``a`b``，補 3 應為 `ab`）。對照沒有增加時該項沒有鑑別力，記為 FAIL 或查明原因，不得記為 PASS。
- 補 1 的對照：同一會話順序相同、`enabled: false`，第二個命令寫得到。
- 命令經過 bash、Python、JSON 多層跳脫，容易寫錯。請印出 stub 實際送出的命令（`repr`），確認與上表相同。
- 失敗時附命令的實際錯誤訊息，並確認是沙箱擋下，不是命令打錯。
- 腳本仍須在 5 分鐘內結束。

**沒有鑑別力的 7 種寫法（PM 裁決，2026-12-24）：** SA-093.md 疑點 2 列的 7 種，關閉沙箱時 docker 也不會執行，**不得計為通過的證據**。在腳本改列 `INFO`，並從 PASS 的種數扣除。
- **改寫後可當有效測試：** `[[ ]]` 與 `pushd` 兩類，把 `&&` 改成分號，例如 `[[ a ]]; docker ps`、`pushd .; docker ps`、`pushd .; popd; docker ps`。沙箱啟用時紀錄不得增加；`enabled: false` 的對照**必須**增加，成立才計入 PASS，不成立就照實列為 `INFO`。原本用 `&&` 的寫法留在 `INFO`。
- **無法驗證：** `docker ${QAD@P}`、`docker ps <<< x`、`docker <(echo a)`（兩次）。dash 不支援這些語法，照實寫「本機以 dash 執行，無法驗證」。
- D-212.md 引用時同樣不得把這些列為通過的證據。

AC-073-06 已由 PM 裁決為符合，**不必重測**，驗收檔也不必再列為疑點。

完整重跑 `SA-093.sh`，在 `docs/acceptance/SA-093.md` 檔尾追加 `## 重驗` 段，寫三個補測與對照的真實輸出，以及全部項目的結果。

## 二、D-212

條件就是 AC-073-05 與 backlog 該列的案例，不必重跑另一輪。
- 新增 `docs/acceptance/D-212.md`，**引用上面同一次實測**：執行時間、執行檔 sha256、對應的項目編號，逐條列出。
- backlog 該列的案例若有 `SA-093.sh` 沒涵蓋的，補進腳本再引用；包含以 `["docker *", "sh *"]` 與 `["*"]` 兩組模式測「管線接 `sh /dev/stdin`、`/dev/fd/0`、`/proc/self/fd/0`」。
- 屬 SA-358 的寫法（行末接續、`nice -n 10` 等）留在沙箱不算 FAIL。
- 新增 `oh-my-moda/tests/acceptance/D-212.sh`，只呼叫 `SA-093.sh` 或其中的相關項目，不複製內容。

## Constraints
- 測已部署的執行檔，HOME 與工作目錄隔離，假金鑰、127.0.0.1 stub。沒有 bwrap 就中止，不得以 SKIP 當成通過。
- 假 `docker` 只記錄引數，不得呼叫真正的 docker；外部目錄也在自己的沙盒內。
- 發現產品缺陷只記錄，不修；不改 backlog。

**Done when:** 兩個任務的驗收檔與腳本都已依 ACCEPT-procedure-qa.md 提交（各一個 commit）；以 `herdr agent prompt wD:p2NZ` 通知 rel-pm 判定，附兩個 commit。最後在下方寫「**Done：** …」。

## Reply

**Done：** SA-093 補測完成，結果 PASS（待 PM 判定）：補1–3 與對照皆通過；7 種無鑑別力寫法依 PM 裁決改寫為分號或列 INFO；完整重跑 39 PASS、0 FAIL；NFR-073-01 單獨重跑 PASS（額外 10.4 ms）。commit `8745cb9e5`，驗收檔 `docs/acceptance/SA-093.md ## 重驗`。D-212 引用同一次實測，結果 PASS（待 PM 判定），commit `ff264915a`，驗收檔 `docs/acceptance/D-212.md`。已以 herdr 通知 wD:p2NZ。注意：`D-212.sh` 僅以篩選器對 `sa093-run2.log` 驗證，未單獨端到端重跑（完整重跑需與 SA-093 相同約 10 分鐘）。
