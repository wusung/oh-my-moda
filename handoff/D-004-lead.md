**Task ID:** D-004
**From:** coordinator（使用者要求查「為什麼會產生 swe-999 的 tab」；使用者 12-05：「lead 應該決定程式碼的修改」）
**To:** lead
**Assignee:** lead（wD:pT）決定修法與過渡措施 → 請 pm（wD:pW）登錄 backlog（Source=defect）→ 指派 swe-N
**Background:** coordinator 2026-12-04 實測根因：`oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs`（SA-049，145c67b 12-04 16:15 合入）的測試直接呼叫**真實的 herdr**，操作正在運作的 wD workspace。每個 swe 每跑一次 `cargo test --workspace` 就會：
| 測試 | 對真實環境的動作 | 後果 |
|---|---|---|
| `test_start_instance_swe_label`（`start_instance("swe-999")`） | `herdr tab create --workspace wD --label swe-999` | 每次留下一個空的 swe-999 tab（佔 swe 名額；16:10 曾同時有 4 個）。之後 pane_id 解析錯誤（讀頂層 `pane_id`，實際在 `.result.root_pane.pane_id`）回 error，測試斷言 error 所以**通過** |
| `test_start_instance_fixed_label`（`start_instance("lead")`） | `herdr pane run wD:pT moda` | 在 lead 的對話中打入「moda」＋Enter。lead transcript 中共 **147 則**「moda」使用者訊息 |
| `test_stop_instance_success`（`stop_instance("wD:pT")`） | `herdr agent send-keys wD:pT esc` | 中斷 lead 正在做的事 |
| `test_restart_instance`（`restart_instance("wD:pT")`） | `herdr pane run wD:pT moda` | 同上，再打一次「moda」 |
| `test_logs_instance_success` | `herdr agent read wD:pT` | 唯讀，無害但同樣依賴真實環境 |
**Scope:** 缺陷修正（§4.2 A.4：lead 決定要修 → 請 PM 登錄 Source=defect → 派工）。**修法與是否先止血（例：先把這 4 個測試 `#[ignore]`）由 lead 決定**。測試不得操作真實 herdr／真實 pane。修法由 lead 決定（例：把 herdr 呼叫抽成可注入的 runner／以環境變數指定 herdr 執行檔並在測試中指向 fake 腳本；過渡期可先 `#[ignore]`）。同時修正 pane_id 解析路徑。
**Acceptance Criteria:**
1. `rg -n 'start_instance\("(lead|swe-[0-9]+)"\)|_instance\("wD:p' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests` 無輸出，或這些測試已改為使用 fake herdr（程式碼可證）
2. 驗證不碰真實環境：記下 `herdr tab list --workspace wD | jq '.result.tabs|length'`，執行 `cd <worktree>/oh-my-moda && cargo test --workspace 2>&1 | tail -5`，再查一次 tab 數，前後相同；且 lead transcript 期間沒有新的「moda」訊息
3. `instance.rs` 從 `.result.root_pane.pane_id` 取 pane_id，並有單元測試（用 fake 輸出）覆蓋
4. `cargo test --workspace` 通過；`deploy-ommd.sh D-004` DEPLOY PASS；PM 依 ACCEPT-procedure 驗收 PASS
**Artifact Location:** backlog：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`；程式：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/instance.rs`、`.../tests/instance.rs`
**Steps:**
1. 決定修法與是否先止血；在本檔末尾加 `**Reply:**` 區記錄決定與理由（此為交接單 Reply，非程式碼）。
2. Write `/home/ubuntu/Workspace/oh-my-moda/handoff/D-004-register-pm.md`（照 §4 範本）：請 pm 在 backlog 登錄 `| D-004 | defect | instance 測試操作真實 herdr（建 swe-999 tab、對 lead 打 moda／esc） | Pending | <你決定的 Priority> | lead | 見 handoff/D-004-lead.md |` 並 commit（只提交 backlog 一檔）；`ls` 確認後 `herdr agent prompt wD:pW "請執行 <該檔絕對路徑>"`，貼回傳 JSON。
3. pm 登錄後（`rg -n "D-004" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 有輸出），依 §Multi-Instance 建 swe-N 並寫 `handoff/D-004-swe-<N>.md`，驗收條件照本檔 Acceptance Criteria。
**Notes:** 不要載入任何 skill；不 prompt 自己；lead 不自己改程式碼（§8.3）；不用通知 coordinator（§4.1 B.8），coordinator 以事實核對。註：本單原為 c77fde6 的 handoff/D-004-pm.md，22:52 主 tree HEAD 被切到 SA-039-swe-1035 分支，該 commit 落在 swe 分支後被 reset 掉，pm 從未收到。
