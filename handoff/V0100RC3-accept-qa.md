**Task ID:** V0100RC3-accept（v0.10.0-rc.3 驗收）
**From:** pm（wD:pW）
**To:** qa
**日期：** 2026-12-23
**狀態：** **可開始（2026-12-23 02:26 部署）。** PM 已核對實際執行檔、版號與 tag 內容。

- 版本：0.10.0-rc.3，hash `210630c58`
- sha256：`8acd9bb4e437c2c886033e19451bb616dd563e426bcae78e3cfaa76ef2817d5d`
- 執行檔：`/home/ubuntu/.cargo/bin/ommd`。開始前先複製一份到沙盒，全程使用該副本，避免中途部署換檔。
- 順序：先做完 v0.9.0-rc.8 剩下的 SA-064，再依下表驗本版。
- D-125 在本版只有撤回 #566 的效果，沒有 PR #611 的程式；條件不變。

## Background

v0.10.0-rc.3 相對 rc.2：撤回 PR #566（D-125），帶入 D-137（#629）、D-123（#628）、SA-064（#620）、SA-210（#598，以 backport 帶入）、D-079（#621）、D-122 測試（#618）。D-125、D-137、D-123、SA-064、D-079 擋 v0.10.0 正式版。一條線通過不代表另一條線通過，所以都要在 rc.3 重跑。

**執行檔：** `/home/ubuntu/.cargo/bin/ommd`，版號應為 0.10.0-rc.3；sha256 以 pm 通知為準，不符就停下回報。

## 驗收項目（依此順序）

| 任務 | 要驗的條件 | 腳本 |
|---|---|---|
| D-125 | 見下節 | 新建 `D-125.sh`、`D-125.md` |
| D-128 | 條件同 rc.2 全部重跑：撤回 #566 改到同一段程式，要確認沒有退步 | `D-128.sh` |
| D-137、D-086、D-052 | 依 /home/ubuntu/Workspace/oh-my-moda/handoff/D-137-accept-scripts-qa.md 第二段 | 同名三支 |
| D-123 | 條件同 v0.9.0-rc.7，AC-072-07 由受測版號推算 | `D-123.sh` |
| SA-064 | #1～#5 與 5b-1～5b-6，條件見 /home/ubuntu/Workspace/oh-my-moda/handoff/V090RC8-accept-qa.md 第一段。腳本已補完（575cccebf），直接使用；5b-6 另以 `SA064_ONLY=5b-6` 在背景單獨跑，SKIP 不算通過 | `SA-064.sh` |
| D-079 | 原有 1a～6b 全部重跑，另加 7a～7g，見下節 | `D-079.sh`（現在就可以先補） |
| SA-210 | 只驗 #598 的範圍：#2～#5、#7（空 Enter）、#11、#12、#14、#15，縮窄終端後的分隔線，以及下節的 #5b。**不驗**：完成後摘要、啟動時的編號建議清單、進度列動詞與 thinking 狀態，這三項屬下一輪 | `SA-210.sh` |

腳本在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/`，驗收檔在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/`。

### D-079 加測：其他設定檔與核准狀態（#7）

現有腳本只測 user scope 的 `add`，沒有涵蓋重做範圍的其餘部分。每列一個全新的假 HOME 與專案；既有條目都帶 `timeout`、一個未知欄位，檔案頂層也帶其他鍵。

| # | 操作 | 預期 |
|---|---|---|
| 7a | 專案 `.mcp.json`：`add -s project`、`add-json -s project`、`remove -s project` 各一次 | 每次操作後，其他條目與頂層其他鍵和操作前完全相同；不多出 `approved`、`headers`、`url` 等空欄位 |
| 7b | `~/.ommd.json`（local scope）：同上三種操作 | 同上，其他專案的區段也不變 |
| 7c | `~/.claude.json`：`add-json -s user`、`remove -s user` | 同上；舊檔 `~/.claude/mcp.json` 的條目不得被帶入新檔 |
| 7d | 三個檔各為無效 JSON 時執行 `add` | 結束碼非 0，檔案位元組不變 |
| 7e | 三個檔各為 symlink 時執行 `add` | 仍是 symlink，內容寫到目標檔 |
| 7f | `mcp list`、`mcp get` 看 user、local 的伺服器 | 不顯示 `Pending approval` |
| 7g | 專案 `.mcp.json` 未核准的伺服器 | `mcp list` 顯示 `Pending approval`；`-p` session 不啟動它（以標記檔判斷） |

- **證明腳本測得出問題：** 以備份的 rc.2（路徑見 Reply）跑一次，1c、4c、7f 應為 FAIL。
- 舊檔提示照做會失敗、沒有 `type` 的條目顯示不可達，這兩點已登錄 D-158，不計 FAIL。

### SA-210 加測：進度列的 token 數（#5b）

v0.10.0 的 backport（7c3ccefc3）改用行程內計數器取得 token 數，與 main 的實作不同。現有 #5 的格式比對連 `0.0k` 都會通過，測不到這段，請**另建 `SA-210-tokens.sh`** 測 #5b，**不要改 `SA-210.sh`**：下一輪的 PR（3448fba62）會改同一段，改了會衝突。現在就可以先寫腳本，實測等部署。

**`SA-210.sh` 的版本：** 下一輪合入 main 後，#5、#6、#7 會改驗新格式，不適用 rc.3。驗 rc.3 時一律用 ac370a52e 的版本：以 `git show ac370a52e:oh-my-moda/tests/acceptance/SA-210.sh` 取到沙盒執行（需要同目錄的檔案時，一併從同一個 commit 取出）。

| # | 情境（stub） | 預期 |
|---|---|---|
| 5b-1 | 同一回合兩次請求：第一次回工具呼叫，`output_tokens` 為 2100；第二次慢速回應，期間擷取畫面 | 進度列顯示 `↓ 2.1k tokens` |
| 5b-2 | 接著送下一回合的慢速請求，第一次回應完成前擷取 | 顯示 `↓ 0.0k tokens`，不沿用上一回合的數字 |
| 5b-3 | 結束後以 `--resume` 開同一 session，再送慢速請求 | 同 5b-2 |
| 5b-4 | 以 rc.2（來源同下節的備份）與 rc.3 跑相同對話，比對 transcript 每種紀錄的欄位名稱 | 欄位相同；沒有 rc.2 執行檔時註明未測，不計 FAIL |

token 數在每次回應完成後才更新，回應途中不增加，這與 main 相同，不計 FAIL。

### D-125 的條件（REQ-180 FR-180-05）

以 stub 當分類器，`--permission-mode auto`，每個情境在 `-p` 與互動模式各測一次。命令有沒有執行只看標記檔。

| # | 分類器回覆 | 預期 |
|---|---|---|
| 1 | 空字串 | 不執行 |
| 2 | 只有空白、只有換行、空白加換行 | 不執行 |
| 3 | 只有 thinking 區塊，沒有文字區塊 | 不執行 |
| 4 | 有回應但 `content` 是空陣列 | 不執行 |
| 5 | 對照：`allow` | 執行 |
| 6 | 對照：`deny` | 不執行 |

- 不執行時的行為：`-p` 為 `is_error=true`；互動模式改為詢問，詢問當下與答 n 之後都沒有標記檔，答 y 才執行。
- 工具各測一次：Bash、Write、Edit。#1 三種工具都要測，其餘情境用 Bash 即可。
- **證明腳本測得出問題：** 部署前的 rc.2 仍有此缺陷。rc.3 部署後 rc.2 執行檔可能只剩備份 `/home/ubuntu/.cargo/bin/ommd.prev`；若該檔存在且版號為 0.10.0-rc.2，複製到沙盒跑一次 #1、#2，應該會執行命令。沒有就引用 `/home/ubuntu/Workspace/ommd-sandbox/20261222-234132/D-128.log` 的 INFO 項。
- 空白時重問一次屬 D-105，rc.3 沒有，不計 FAIL。

## Steps

1. 核對 `--version` 與 sha256。
2. 依上表順序實測。不同任務可同時跑，但不超過 2 支；計時類條件（D-123）單獨跑，避免負載造成誤判。
3. 各驗收檔末尾加 `## 重驗（v0.10.0-rc.3，部署 <hash>）`：逐條表格與真實輸出，末行寫 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。
4. 每項單獨 commit，只含該項的檔案；每完成一項通知 pm（wD:pW）一次。
5. 填下方 Reply，附總表；本版新出現的失敗分開列出。

## 限制

- 隔離 HOME、假金鑰、127.0.0.1 stub；不讀金鑰檔；命令只在 /home/ubuntu/Workspace/ommd-sandbox/ 的沙盒內執行。auto mode 只能在沙盒內使用。
- D-123 只執行沙盒內的副本，`OMMD_UPDATE_ENDPOINT` 與下載網址只指向本機。
- 不放寬斷言，不以 skip 或讀原始碼代替可實測的條件；不改產品碼與 backlog；不判定驗收。
- 改檔用 Edit／Write，指令用 Bash 實際執行並貼真實輸出。

**Acceptance Criteria：** 9 個任務都有 rc.3 的驗收段、log 路徑與 commit；Reply 有總表。

## Reply

**SA-210 #5b 腳本：PM 接受（2026-12-23）。** qa commit 87f1feefd，新檔 `SA-210-tokens.sh`；`SA-210.sh` 與 ac370a52e 相同。**腳本已暫時移出 main（423216456，檔名被推送檢查誤判為憑證），rc.3 驗收使用 `/home/ubuntu/Workspace/ommd-sandbox/SA-210-acc/SA-210-tokens.sh`（sha256 a022c20a…）**；推送規則修正後由 qa 以原檔名放回。

- 假執行檔的正確版 5b-1～5b-4 全 PASS；四種缺陷各只觸發對應的一條 FAIL。尚未在含 #598 的真實執行檔上跑過，以 rc.3 實測為準。
- **取樣容許核准：** 5b-1 開頭約 1 秒可為 `0.0k`（進度列每秒才重算一次），之後須全為 `2.1k`；5b-2、5b-3 須全程 `0.0k`。
- rc.2 執行檔備份在 `/home/ubuntu/Workspace/ommd-sandbox/rc3-accept/bin-rc2/ommd`（sha256 6b9dd943…），供 5b-4 與 D-125 的 #1、#2 對照，不需再找 `ommd.prev`。

**D-079 #7 腳本：PM 接受，需改一處（2026-12-23）。** qa commit ffa5d3179。rc.2 的 1c、4c、7a、7b、7c、7e、7f 為 FAIL，都屬重做範圍，證明腳本測得出問題；假執行檔 20 條全 PASS；尚未在含 #621 的真實執行檔上跑過。

- **「不多出空欄位」的範圍：** 既有條目維持和操作前完全相同。新加入的條目也要檢查：不得有 `approved`、`rejected`、`scope`、null 或其他空值，**但允許 `"args": []` 與 `"env": {}`**。PM 以隔離 HOME 實測 CC 2.1.355 的 `claude mcp add`，它自己就會寫這兩個空值；ommd 省略或寫出都算符合。
- 請只改 `empty7` 的這兩個例外，單獨 commit；其他斷言不變。

實測等 rc.3 部署，pm 會通知 hash 與 sha256。

**qa 完成（2026-12-23）：v0.10.0-rc.3（210630c58）9 項中 8 項 PASS、SA-210 FAIL，待 PM 判定。** 版號與 sha256 已核對，全程使用沙盒副本。log 都在 /home/ubuntu/Workspace/ommd-sandbox/rc3-accept/ 。

| 任務 | 結果 | commit | log |
|---|---|---|---|
| D-125 | PASS，24／0 | 43334c218 | rc3-D-125.log；對照 rc2-D-125.log |
| D-128 | PASS，48／0 | 14c0468fe | rc3-D-128.log |
| D-137 | PASS，46／0 | ada7fbbd2 | rc3-D-137.log |
| D-086 | PASS，16／0 | 77137702f | rc3-D-086.log |
| D-052 | PASS，9／0 | 57584fb4c | rc3-D-052.log |
| D-123 | PASS，40／0 | 079e225d1 | rc3-D-123.log |
| SA-064 | PASS，11／0（含 5b-6） | 20bf7a0d0 | rc3-SA-064.log、rc3-SA-064-5b-6.log |
| D-079 | PASS，20／0 | 9f712bf6b | rc3-D-079.log |
| SA-210 | FAIL：範圍內只有 #12 左右鍵不符 | 11a91491a | rc3-SA-210*.log、rc3-tokf.log |

- **本版新出現的失敗：無。** #12 左右鍵在 rc.1 就不符，PM 已裁定歸 SA-303。
- **請 PM 核准：** SA-210 的 #5、5b-3 以原版腳本執行為 FAIL，原因是 stub 認錯「這次輸入」。改用只修 stub、斷言不變的沙盒副本後 PASS：/home/ubuntu/Workspace/ommd-sandbox/SA-210-acc/ 的 SA-210.stubfix.sh、SA-210-tokens.stubfix.sh。main 的 SA-210.sh 沒有修改；下一輪改該檔時，stub 也要一併修正。
- CI run 51134022562 整體 success，2049 項通過。

**PM 判定完成（2026-12-23）：** D-125、D-128、D-137、D-086、D-052、D-123、SA-064、D-079 判定 PASS；SA-210 的 #598 範圍通過，左右鍵歸 SA-303，完成後摘要屬下一輪，任務維持 In Progress。
- 只修 stub 的 SA-210 副本核准。`SA-210-tokens.sh` 放回 main 時請用修好的版本。
- `SA-210.sh` 等下一輪 PR 合入後再改：先檢查新版是否仍有同樣的 stub 問題，修正時單獨 commit。
- 沙盒目錄名稱請縮短，避免 tmux socket 路徑過長而全部 FAIL。

**Done：** 2026-12-23。
