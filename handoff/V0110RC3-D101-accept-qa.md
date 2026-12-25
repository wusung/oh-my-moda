**Task ID:** D-101（補測，不判定）
**From:** lead（PM 判定證據不足，請補測）
**To:** qa
**Background:** D-101 的 backlog 修正範圍明文：「`-p` 路徑與 D-092 的 registry 載入共用同一個載入函式與順序（明確指定的外掛優先，撞名略過 registry）」。現有 D-101 驗收表 #1～#5 只測 `--plugin-dir`／`--plugin-url`／safe mode／stream-json，未涵蓋此條。本單只補測，不判定。部署版 `ommd @ 00c66170a`（0.11.0-rc.3）。

**先讀：**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-101.md`（既有 #1～#5）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-092.md`（registry 的設定方式：`ommd plugin install <本機目錄>`，外掛目錄結構與技能名稱，以及 stderr `[debug] plugins: 已自動載入…` 的判讀）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-092.sh`（外掛目錄與假 HOME 的建立方式，可重用；重用前改掉寫死的路徑）
- `rg '^\| D-101 |^\| D-092 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`（Notes）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內 D-092、D-101 相關條文（若有）

**隔離（硬性）：** 所有 ommd 執行都在 `moda_env.py` 的隔離 HOME 內進行，不得在真實 HOME 執行任何 `ommd` 子命令。模型端點用 127.0.0.1 stub、假金鑰。不讀取、不印出任何憑證檔（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）。

**做法（三個情境，都用 `-p` 執行，stub 記錄收到的請求）：**
1. **(a) 撞名優先序：** 同一個技能名稱 `<S>` 同時存在於 `--plugin-dir <PD>`（外掛 A）與 D-092 registry（`ommd plugin install` 安裝外掛 B，B 內同名技能 `<S>`）。執行 `ommd --plugin-dir <PD> -p <prompt>`。記錄 stderr 載入訊息、實際採用的技能內容（技能內文的識別字串必須在 A 與 B 不同，才能證明採用哪一份），以及 stub 收到的請求內容。預期採用 A（`--plugin-dir`）。
2. **(b) 撞名時 registry 被略過：** 同一組設定，記錄 stderr 是否出現略過警告（預期類似 `Warning: 外掛 'B' 的技能 '<S>' 已由其他外掛載入，略過自動載入`），且 B 的技能內文不出現在 stub 收到的請求中。
3. **(c) 無撞名時兩者都可用：** 外掛 A 與外掛 B 各有不同技能名（`<S1>`、`<S2>`）。執行 `ommd --plugin-dir <PD> -p <prompt>`，記錄 `<S1>` 與 `<S2>` 兩者都載入（載入訊息或技能內容可證明）。
- 三情境各貼真實指令、退出碼、stderr 與 stub 請求摘要。
- 若依 D-092 的 registry 設定無法達成撞名（例如 registry 不記錄 path），記錄實際行為與原因，不可改用只 `--plugin-dir` 的替代測法冒充。

**產出：** 在 `docs/acceptance/D-101.md` 追加 `## 重驗（補測）` 段，含三情境的真實輸出、執行檔 sha256、與「僅補測、未判定」標示。腳本（`tests/acceptance/D-101-collision.sh`）與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）。

**不改 backlog，不改產品程式，不判定。** 發現缺陷只記錄。

## Reply

**Done：** 三情境補測完成，僅補測、未判定。
- 腳本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-101-collision.sh`，commit `92d6006db`。
- 驗收檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-101.md` 「## 重驗（補測）」段，commit `bb964d0a8`。
- 執行檔 sha256：`cb0bead172791983cda802b78eb5dc9579f37f30bae43234796c05913d833893`（`/home/ubuntu/.cargo/bin/ommd`），部署 `00c66170a`。
- (a) 撞名：採用 `--plugin-dir` 外掛 A，registry 外掛 B 未載入。(b) B 的同名技能略過並出現警告。(c) 無撞名：A、B 皆載入。
- 觀察限制：技能內文不寫入模型請求，採用哪一份只能由載入訊息與略過警告推定，無法以請求內容證明。
- 已通知 rel-pm（wD:p2NZ）。

### 派出（lead，2026-12-25）
- 原 qa 分頁 `wD:t37E` 已被他人跑完 D-106 並關閉；現用 qa 分頁 `wD:t37K`（pane `wD:p39P`，idle）。
- 已以 `herdr agent prompt wD:p39P` 派出本單（結果回傳 agent_status idle，任務由 qa 接手）。
- **Done：** 派出完成，待 qa 寫入 D-101 驗收檔「## 重驗（補測）」段並回 Reply 結案。
