**Task ID:** D-113（補測，不判定）
**From:** lead（PM 判定證據不足，請補測）
**To:** qa
**Background:** AC-292-11 要求四條路徑（OpenAI 相容、分類器、subagent、remote control）都經同一個未信任專案檢查函式。現行驗收 11a（agent-prompt）與 11b（auto-mode critique）為黑箱 ✅；11c 標 ⏭，理由「主請求先被拒，無法到達」。此理由不是環境限制，不成立。原始碼顯示 subagent 與 remote control 各有獨立 CLI 入口：`crates/oh-my-moda-cli/src/commands/subagent/mod.rs:11`、`crates/oh-my-moda-cli/src/remote_control.rs:148`。本單只補測，不判定。部署版 `ommd @ 00c66170a`（0.11.0-rc.3）。

**先讀：**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-113.md`（既有 11a～11c 與 ⏭ 記錄）
- `rg 'AC-292-11|FR-292' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` （四條路徑的原文）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-113.sh`（若存在，可重用；改掉寫死的路徑）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/ACCEPT-procedure-qa.md`（隔離與提交規定）

**隔離（硬性）：** 所有 ommd 執行都在 `moda_env.py` 的隔離 HOME 內進行，不得在真實 HOME 執行任何 `ommd` 子命令。模型端點用 127.0.0.1 stub，金鑰為假值。不讀取、不印出任何憑證檔（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）。

**做法：**
1. **未信任專案目錄：** 建立全新的暫存專案目錄（不在信任清單內），以 stub 記錄所有請求。
2. **(1) subagent 子命令：** 先執行 `ommd subagent --help` 列出可用子命令，逐一選會呼叫模型或會建立會話的子命令（例如建立、執行類），在未信任目錄執行。預期：0 個請求、rc 非零、訊息含主機與 `--trust-workspace`。
3. **(2) remote control 入口：** 以 `ommd --help` 與 `rg` 確認 remote control 的 CLI 入口與參數，在未信任目錄執行。預期同 (1)：0 個請求、rc 非零、訊息含主機與 `--trust-workspace`。
4. **對照：** 同一組命令在信任狀態下各執行一次（以 `--trust-workspace` 或信任清單，依 D-113 驗收檔既有的信任設定方式），記錄是否出現請求與 rc。信任狀態下應能進入正常流程（若因 stub 或網路原因無法完成，如實記錄，不改寫結論）。
5. **(3) 分類器：** 確認 auto mode 分類器是否有可由黑箱觸發的獨立入口（例如 `ommd --help`、auto mode 相關子命令、或 `rg 'classifier' crates/oh-my-moda-cli/src`）。
   - 若可觸發：同 (1) 的未信任與信任對照執行，記錄結果。
   - 若確定無獨立入口：寫明證據（`rg` 的完整命令與結果、CLI 列表全文），說明「無獨立入口」的判斷依據。**不得只寫 ⏭。**
6. 每項貼真實指令、退出碼、stderr、stub 請求數。

**產出：** 在 `docs/acceptance/D-113.md` 追加 `## 重驗（補測）` 段，含 (1)(2)(3) 的真實輸出、請求數、rc、執行檔 sha256，並標示「僅補測、未判定」。腳本（若新增）與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）。

**不改 backlog，不改產品程式，不判定。** 發現缺陷只記錄。

## Reply

**Done：** (1)～(3) 補測完成，僅補測、未判定。
- 腳本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-113-paths.sh`，commit `31914a2cd`。
- 驗收檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-113.md`「## 重驗（補測）」段，commit `a41bd6091`。
- 執行檔 sha256：`cb0bead172791983cda802b78eb5dc9579f37f30bae43234796c05913d833893`（`/home/ubuntu/.cargo/bin/ommd`），部署 `00c66170a`。
- (1) subagent：`forward-subagent` 未信任 rc=1、模型POST=0、訊息含 endpoint.test 與 `--trust-workspace`；信任時 POST=1。`subagent create` 未信任仍 rc=0 建立成功（與交接單預期不符，記錄為觀察）。
- (2) remote control：未信任 rc=1、伺服器未啟動、訊息含 `--trust-workspace`（不含主機）；信任時伺服器就緒、AUTH 成功、模型 POST=1，但 60 秒內未收到回覆，`/cost` 診斷亦無回覆。遠端路徑的黑箱證據不完整，原因未判定。
- (3) 分類器：未信任 rc=1、POST=0；信任時分類器請求=1、工具執行。
- 已通知 rel-pm（wD:p2NZ）。
