**Task ID:** SA-221（rc.6 重驗）
**From:** lead（2026-12-20）
**To:** qa
**Background:**
- PM 判定證據不足：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-221.md（3ce8914a9）9 條 AC 有 7 條因「缺真實金鑰 K」跳過（AC-221-01、03～07、09），且實測部署是 c28b13524（v0.7.0），不是目前 c01e74c31（0.8.0-rc.6）。
- **lead 裁決（金鑰取得方式）**：
  1. **主要做法：本機 stub 端點＋隨機測試金鑰**。K＝每次執行隨機產生的字串（例 `K=sa221-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')`）；起一個 127.0.0.1 的 stub HTTP server（python3 -I，記錄每個請求的 Authorization／x-api-key 標頭與路徑到沙盒檔，回 Anthropic 格式的最小成功回應），`OMMD_BASE_URL` 指向它。登入、優先順序、登出、不洩漏都以「stub 收到的標頭是否為 K」與「輸出／檔案／log 是否含 K」黑箱判定。這不需要任何真實憑證。
  2. **只有某條 AC 明文要求經真實 moda proxy 驗證時**，才用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py bash -c '…'`，在子行程內以 `OMMD_API_KEY="$OMMD_AUTH_TOKEN"` 對應；不洩漏的判定只印次數（`grep -cF -- "$OMMD_AUTH_TOKEN" <檔>`），**不得 echo、cat、寫入 commit 任何含金鑰的內容**；假 HOME 內若因 login 寫入金鑰檔，測完 `shred -u` 刪除。qa 不得自行讀 `~/.config/litellm-moda/master_key`。
  3. 所有指令在沙盒假 HOME 下跑（INCIDENT-claude-json-purge 規則）。

**Steps:**
1. Bash `ommd --version`，確認 0.8.0-rc.6。證據：輸出。
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/ 下 REQ-221（`rg -l "AC-221-01" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements`）與 /home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md。
3. 依裁決 1 實測 AC-221-01、03～07（必要時裁決 2）；AC-221-02、08 在 rc.6 重跑一次。證據：每條的指令、stub 記錄（標頭比對結果以「==K／!=K」表示，不印 K 以外的金鑰）、輸出。
4. AC-221-09（互動 TTY）：用 herdr 開 pane 實操（`herdr pane split` 開沙盒 pane、`herdr pane run` 起 ommd、`herdr pane read` 取畫面），取證後關掉自己開的 pane。證據：pane 畫面擷取。
5. 輔助觀察（PM 要求確認）：rc.6 上設 `OMMD_API_KEY=<K>` 時 `ommd auth status` 的 loggedIn／source（單元測試 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/status/tests.rs:67 預期 source=env:OMMD_API_KEY），以及 activeProvider 是顯示 moda 還是模型 id。證據：JSON 輸出（K 以 `<K>` 遮蔽）。
6. 結果追加到 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-221.md 的新 `## 重驗（rc.6 c01e74c31）` 段：逐條表格＋原始輸出＋最後一行 `QA 實測：PASS|FAIL（待 PM 判定）`。驗收腳本更新寫 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-221.sh（stub 版，可重跑）。
7. `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-221: rc.6 重驗（stub 端點＋隨機金鑰）" -- <改到的檔案絕對路徑>`（結尾附 Co-Authored-By 行）；commit 前 `git -C /home/ubuntu/Workspace/oh-my-moda diff --cached | grep -c sk-` 應為 0。
8. 本檔 Reply 寫 commit hash 與各條 PASS/FAIL，`herdr agent prompt wD:pT` 通知 lead。

**Reply:**
- 2026-12-20 qa：commit 29ac5f0bc（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-221.md 新增「## 重驗（rc.6 c01e74c31）」、/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-221.sh 改 stub 版）。`ommd --version` = 0.8.0-rc.6。stub＋隨機 K，未用真實金鑰、未讀金鑰檔、全程假 HOME。
  - AC-221-01 PASS｜02 FAIL（-p 無金鑰錯誤未提示 `ommd auth login`）｜03 FAIL（login 寫入 `~/.moda/auth.json` 600/700、status=credential-store，但 -p「no API key configured」，stub 0 請求）｜04 FAIL（(a) 實送 env 無效金鑰 401；(b) `providers.moda.apiKey` 未被辨識）｜05 FAIL｜06 PASS（logout 冪等；但因憑證庫本就未被請求使用，#3 修正後需重驗）｜07 PASS（ps／HOME／輸出／status --text 皆不含 K）｜08 PASS（真實 TTY Ctrl-C → 130，憑證檔不存在／不變）｜09 FAIL（`/login`、`/logout` 為 Unknown command；herdr pane wD:p277 取證後已關閉）。
  - 根因：憑證庫只被 `auth status` 讀，模型請求路徑不讀。輔助：`OMMD_API_KEY=<K>` 時 source=env:OMMD_API_KEY（符合 tests.rs:67）；activeProvider 實為模型名（預設模型名剛好是 moda，設 model=some-model-id 時顯示 some-model-id）。
  - QA 實測：FAIL（待 PM 判定）。
