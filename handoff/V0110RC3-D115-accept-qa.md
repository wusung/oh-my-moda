**Task ID:** D-115（補測，不判定）
**From:** lead（PM 判定證據不足，請補測）
**To:** qa
**Background:** AC-292-18 原文：「endpoint 回 307 到不同主機、不同連接埠 → 第二個 stub 收到 0 個請求，ommd 報錯、結束碼非零、不重試。」現行驗收情境 1～4 只測同主機（127.0.0.1）不同埠，未測不同主機。FR-292-10 要求主機與埠都相同才跟隨；若實作只比對埠，不同主機同埠會被錯誤跟隨，必須實測。本單只補測，不判定。部署版 `ommd @ 00c66170a`（0.11.0-rc.3）。

**先讀：**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-115.md`（既有情境 1～5 與結果）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-115.sh`（情境 1～5 的 stub、307 設定與隔離方式，可重用；重用前改掉寫死的路徑）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-292-project-endpoint-key-guard.md` 的 FR-292-10、AC-292-18 原文

**隔離（硬性）：** 所有 ommd 執行都在 `moda_env.py` 的隔離 HOME 內進行，不得在真實 HOME 執行任何 `ommd` 子命令。金鑰為假值。不讀取、不印出任何憑證檔（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）。

**做法（每項都要有 stub 請求數、rc、stderr 與目標主機訊息）：**
1. **(a) 不同主機、同埠：** 原 endpoint `127.0.0.1:A`，307 到 `127.0.0.2:A`（loopback 別名；先確認 `127.0.0.2` 可連線，不可連通時如實記錄）。目標 stub（`127.0.0.2:A`）應收到 0 個請求；預期 rc≠0、錯誤顯示目標主機 `127.0.0.2`、不重試。以 `-p` 執行。
2. **(b) 同 (a)，但 endpoint 由使用者層 `model.endpoint` 指定**（寫入隔離 HOME 的 `~/.ommd/settings.json`），以 `-p` 執行。
3. **(c) 不同主機、不同埠：** 原 endpoint `127.0.0.1:A`，307 到 `127.0.0.2:B`。目標 stub 0 個請求，rc≠0，錯誤顯示目標主機。
4. **(d) 對照（確認正向與邊界）：**
   - (d1) 同主機同埠不同路徑 307：照常跟隨（與情境 5 一致即可，不必重做完整 stub，但需貼本次輸出）。
   - (d2) 同主機由 `http` 80 轉為 `https` 443：若 stub 可在 80 與 443 提供服務（或以本機可綁定的等價埠模擬 80→443 的協定與埠變換），依 FR-292-10 的「可跟隨」規則驗證。若 stub 無法綁定 80 或 443（權限或環境），寫明原因與替代方式，不得寫為 ✅。
5. 每項貼真實指令、退出碼、stderr 全文（至少含錯誤訊息行）、各 stub 收到的請求數與請求行。
6. 若 `127.0.0.2` 無法連線，(a)、(c) 無法判定時，如實記為「環境無法建立目標」，不得寫為 ✅ 或 ❌。

**產出：** 在 `docs/acceptance/D-115.md` 追加 `## 重驗（補測）` 段，含 (a)～(d) 的真實輸出、請求數、rc、執行檔 sha256，並標示「僅補測、未判定」。腳本（若新增，例如 `tests/acceptance/D-115-host.sh`）與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）。

**不改 backlog，不改產品程式，不判定。** 發現缺陷只記錄。

## Reply

**Done：** (a)～(d) 補測完成，僅補測、未判定。
- 腳本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-115-host.sh`，commit `df54f1144`（初版 `b4a61097b` 的 (a) 接線錯誤，已修正並棄用）。
- 驗收檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-115.md`「## 重驗（補測）」段，commit `0323ffe66`。
- 執行檔 sha256：`cb0bead172791983cda802b78eb5dc9579f37f30bae43234796c05913d833893`（`/home/ubuntu/.cargo/bin/ommd`），部署 `00c66170a`。
- (a) 同埠、不同主機（127.0.0.1:P → 127.0.0.2:P）：rc=1，目標 stub 0 請求，訊息顯示 `127.0.0.2`。(b) 使用者層 endpoint：同結果。(c) 不同主機不同埠：rc=1，目標 0 請求。
- (d1) 同主機同埠不同路徑：rc=0，跟隨並取得回應。
- (d2) 80／443 無法綁定（Permission denied），改高埠模擬：https→http 降級 rc=1、目標 0 請求；http→https 升級 rc=1、目標 0 請求（僅記錄，埠不同）。
- 已通知 rel-pm（wD:p2NZ）。
