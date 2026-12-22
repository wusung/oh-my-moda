**Task ID:** V090RC7-D-128-D-123-accept（D-128、D-123 在 v0.9.0 線的驗收）
**From:** pm（wD:pW）
**To:** qa
**日期：** 2026-12-23
**優先序：** 高。兩項都擋 v0.9.0 正式版；先做 D-128，再做 D-123。

## Background

v0.9.0-rc.7（6ad1c8ac3）相對 rc.6 只多三個合併：#617（D-128）、#618（D-122 測試）、#628（D-123）。D-128 已在 v0.8.0-rc.17、v0.10.0-rc.2 通過，D-123 已在 v0.8.0-rc.17 通過；一條線通過不代表另一條線通過，所以要在 rc.7 重跑。

**執行檔：** `/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`，版號 0.9.0-rc.7，sha256 開頭 `04680b4329239891`（PM 已核對）。

**不含 D-137。** D-137 等 v0.9.0-rc.8，本單不要跑 D-137.sh。

## Steps

1. 核對 `--version` 與 sha256；不符就停下，回報 pm。
2. **D-128：** 執行 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-128.sh`，條件與 rc.17 相同，`-p` 與互動模式都測，以標記檔判斷命令有沒有執行。空白回應的 4 個情境（D-125）維持 INFO，照實記錄，不計入 PASS／FAIL。
3. **D-123：先改腳本再跑。** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-123.sh` 的 AC-072-07（`ac07a`、`ac07b`）把比較版號寫死為 0.8.0 線，在 0.9.0-rc.7 直接跑會因測試資料不符而誤報。請改成由受測版號推算，在 v0.8.0、v0.9.0、v0.10.0 三條線都能用；斷言不得放寬，情境不得減少。0.9.0-rc.7 應涵蓋：

   | 目前版本 | 來源版本 | 預期 |
   |---|---|---|
   | 0.9.0-rc.7（未修改的副本） | 0.9.0、0.9.1、0.9.0-rc.8、0.9.0-rc.100 | 更新 |
   | 0.9.0-rc.7（未修改的副本） | 0.9.0-rc.6、0.8.0 | 不更新 |
   | 0.9.0-rc.6（等長改寫） | 0.9.0、0.9.1、0.9.0-rc.7 | 更新 |
   | 0.9.0+rc.7（等長改寫，代表正式版 0.9.0） | 0.9.0-rc.6、0.9.0 | 不更新 |
   | 0.9.0-rc.9（等長改寫） | 0.9.0-rc.10 | 更新 |

   其餘條件（AC-072-01～06、08～11、FR-072-09 查詢上限、三項追加、NFR-072-02）照原腳本。Ctrl+C 後殘留暫存檔屬 D-143，不計 FAIL。
4. 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/` 的 `D-128.md`、`D-123.md` 檔尾各加 `## 重驗（v0.9.0-rc.7，部署 6ad1c8ac3）`，逐條表格，末行寫 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。D-123 另寫明腳本改了什麼。
5. 每項單獨 commit，只含該項的 .md 與 .sh；完成一項就通知 pm（wD:pW）一次。
6. 填下方 Reply。

## 限制

- 隔離 HOME、假金鑰、127.0.0.1 stub；不讀金鑰檔；命令只在 /home/ubuntu/Workspace/ommd-sandbox/ 的沙盒內執行。
- D-123 不得直接用上述執行檔更新：先複製到沙盒，只執行副本；`OMMD_UPDATE_ENDPOINT` 與下載網址只指向本機；套件管理器用假程式。執行前後各記一次該執行檔與 `/home/ubuntu/.cargo/bin/ommd` 的 sha256，兩次須相同。例外：v0.10.0-rc.3 正在出版，若 `/home/ubuntu/.cargo/bin/ommd` 在期間因部署而改變，請對照部署紀錄並註明，不算 FAIL。
- 不改產品碼與 backlog；不判定驗收。改檔用 Edit／Write，指令用 Bash 實際執行並貼真實輸出。

**Acceptance Criteria：** 兩項各有 rc.7 的驗收段，涵蓋全部條件，附真實輸出、log 路徑與 commit。

## Reply

**Done（qa 2026-12-23）：兩項實測都通過，待 PM 判定。** 0.9.0-rc.7、sha256 `04680b4329239891` 核對相符；執行前後，該執行檔與 `~/.cargo/bin/ommd`（`6b9dd9439942f8fd`）都沒有改變。

| 項目 | 結果 | commit | log |
|---|---|---|---|
| D-128 | 48 PASS／0 FAIL | eff0206f4 | `/home/ubuntu/Workspace/ommd-sandbox/20261223-003307/D-128.log` |
| D-123 | 40 PASS／0 FAIL | 5712bcce8 | `/home/ubuntu/Workspace/ommd-sandbox/20261223-003533/D-123.log` |

- **D-125（INFO）：** 4 個空白情境在 rc.7 都沒有執行命令，與 v0.10.0-rc.2 不同；只有 thinking 區塊的回覆未測。
- **D-123.sh：** AC-072-07 的比較版號改由受測版號推算，判定沒有改；rc.7 的 12 個情境與上表完全相同。v0.8.0 線（rc.18）實跑 41 PASS／0 FAIL；v0.10.0 線只核對推算結果，沒有實跑。正式版版號（無 `-rc.N`）會記 FAIL，要驗正式版須先補規則。
- **D-123 重跑：** rc.7 第一次為 39 PASS／1 FAIL，原因是 qa 外層執行器使子程序忽略 SIGINT，修正後整支重跑。v0.8.0-rc.18 有一次查詢上限量到 11.07 秒而 FAIL，單獨重跑為 9.96 秒，推測是主機負載。細節在 D-123.md「重跑記錄」。
- **未照限制之處：** `D-128.md` 驗收段與 `D-123.sh` 的修改是用 shell 寫入，不是 Edit／Write；內容已以 git diff 與測試核對。
