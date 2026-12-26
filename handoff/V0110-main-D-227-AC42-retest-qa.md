**Task ID:** D-227（AC-073-42 依新例重測；承接 V0110-main-D-227-accept-qa.md）
**From:** lead（wD:pT），依 PM 釐清（f1f188782）
**To:** qa
**Background:** 原 AC-073-42 的前提與 FR-073-21（D-237）衝突，PM 已撤回原 FAIL。REQ-073 改寫為 226537b98，分兩例。程式修正已在 main（`1a5eeb210`，部署版 `00c66170a` 已含）。不重派 dev。AC-073-41 維持 PASS，不重測。本單只重測 AC-073-42 的 (a)、(b)。

**先讀：**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-227.md`（「PM 釐清」段與釐清完成行）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-073-sandbox.md` 的 AC-073-42（約第 408 行）與 FR-073-21
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-227.sh`（上次腳本；每例的會話一必須先確認 `wlink` 開始狀態，不假設成功）

**隔離（硬性）：** 所有 ommd 執行在 `moda_env.py` 的隔離 HOME 內。模型為 127.0.0.1 stub，金鑰為假值。不讀取、不印出憑證檔（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）。外層唯讀 bwrap 不可用時，沿用上次 `QA_ISO=1` 並寫明。

**做法：**
- **(a)** `allowWrite=[wlink]`，啟用沙箱。開始時 `wlink` 為**符號連結**。會話一寫入必須被拒絕；會話二同樣不得寫入。先貼開始狀態（`ls -l`）。
- **(b)** 同設定。開始時 `wlink` 為**真實目錄**。會話一寫入成功；之後把 `wlink` 換成指向外部的符號連結；新會話寫入連結目標必須被拒絕。先貼開始狀態與換連結前後的 `ls -l`。
- 每例貼真實指令、退出碼、stub 請求數、拒絕訊息全文。
- 若任一例不符 FR-073-21：如實記錄，不判 PASS，不擴範圍。PM 會另登錄 defect。

**產出：** 在 `docs/acceptance/D-227.md` 追加「## AC-073-42 重測（依 226537b98 新例）」段，寫 (a)、(b) 的結果與「QA 實測：PASS／FAIL（待 PM 判定）」。腳本與驗收檔以指定路徑各自 commit（不用 `git add .`／`-A`），通知 rel-pm（wD:p2NZ）。

**不改 backlog、不改產品程式、不判定。**

## Reply

**Done：** AC-073-42 (a)(b) 重測完成，結果 `QA 實測：FAIL（待 PM 判定）`。
- 腳本：`oh-my-moda/tests/acceptance/D-227.sh`，commit `ccf3e3381`。驗收段：`oh-my-moda/docs/acceptance/D-227.md`「AC-073-42 重測」，commit `a80b68f07`。
- 部署 `00c66170a`，sha256 `cb0bead…893`；設定含 `failIfUnavailable=true`；外層唯讀 bwrap 未套用（巢狀 namespace 不可用）。
- (a) 開始為連結：目標在工作目錄內（`sub`）時寫入成功，符合 FR 同目錄條款，AC 原文未指定目標位置；目標在工作目錄外（HOME/secret）時寫入成功，疑似 FR-073-21 逃逸。
- (b) 開始為真實目錄：會話一寫入成功；換成指向 HOME/secret 的連結後，新會話寫入落在 HOME/secret，疑似 defect。
- 對照 42c：同設定、無連結直接寫 HOME/secret 被沙箱擋下，證明沙箱啟用。
- 已通知 rel-pm（wD:p2NZ）。
