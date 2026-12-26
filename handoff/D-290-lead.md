**Task ID:** D-290（defect，High，lead；D-245 K5 `ALL_PROXY` 代理主機 DNS 失敗訊息與重試）
**From:** lead（wD:pT）
**To:** swe（名額空出後取號 `swe_seq alloc --note D-290`；分支從 **main** 開，`D-290-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-290-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `5e5d340e2`，Pending，High）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-245-K5-triage.md`；派工 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-245-verify-fail.md`；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-245.md` K5 項。
**狀態：** D-245 維持 Deployed（PM 判定），待本單修復後 qa 重驗 K5。

## 裁決（lead）
- **採 triage 判定與修正方向**，兩項缺陷一併修：
  1. **訊息：** 代理主機無法解析時，錯誤文字含變數名 `ALL_PROXY` 與正確格式（例 `http://proxy.example.com:8080`），說明「no request was sent」或等效文字；**不含主機與帳號密碼**。
  2. **不重試：** 經代理變數的請求，若失敗原因是代理主機無法解析，視同 `InvalidProxy`，不進入 `retry.rs` 的重試路徑（10 次、約 3 分鐘）。
- **分支調整：** `crates/oh-my-moda-model/src/tls/proxy_guard.rs` `apply()` 在 `reqwest_reads_all()` 為真時原樣返回 builder，不安裝 `Resolver`，須調整此分支；**不得改變格式正確、可解析代理的行為**。
- **不改：** 啟動時不結束（OQ-3 裁決，`ALL_PROXY` 不加入 `STARTUP_PROXY_VARS`）；K5b（NO_PROXY）、K5c（`HTTP_PROXY` 可用）行為不變；REQ-327 OQ-3「請求時失敗，不改為直接連線」不變。
- **不做：** 不把主機名稱放入訊息（主機是值的一部分）。

## 驗證（swe 必做，貼實跑輸出）
1. 先寫會失敗的測試：`ALL_PROXY` 指向不可解析主機（如 `nohost-d290.invalid`），斷言 (a) 錯誤訊息含 `ALL_PROXY` 與格式提示，(b) 不含主機與帳號密碼，(c) 不重試（請求次數為 1）。修正前確認失敗，貼輸出。
2. 對照：格式正確且可解析的代理，行為不變；K5b、K5c 測試通過。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）。已知既有失敗（`d114_git_matrix`，D-286）若出現，於 PR 說明列出並註明與本變更無關。
4. 交 qa 重跑 `tests/acceptance/D-245.sh` 的 K5，並確認 P5、P6、P6n、V、K5b、K5c 維持 PASS。

## 不做
- 不改 backlog、REQ、`docs/acceptance/`。不 gh、不合併、不移除 worktree。
- 不讀取或印出憑證（含 `ALL_PROXY` 的實際帳號密碼）。

## 完工
- commit 訊息含 `D-290`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-290`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、測試前後輸出、cargo 真實輸出。

## 排程
- 排序（名額空出後）：FLAKY-d226 → D-287（High）→ D-289（High，安全）→ **D-290（High）** → D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ D-288（Medium）→ D-286（Medium）→ SA-384 → D-243。
- 目前名額滿，未派。

## Reply

### 完工（swe-20262466）
- **PR：** #848 https://github.com/wusung/oh-my-moda/pull/848（`task_pr.py open D-290` 輸出：`TASKPR OPEN #848 … 7ec9b5d1558553dc7cb24230af3a0bcc0ef97bb7`）
- **commit：** `7ec9b5d15` `D-290: ALL_PROXY 代理主機無法解析時不重試並說明變數名`（只含 3 個檔：`proxy_guard.rs`、`proxy_guard/tests.rs`、`cli/tests/d245_invalid_all_proxy.rs`）
- **分支／worktree：** `D-290-swe-20262466` ／ `/home/ubuntu/Workspace/oh-my-moda-wt/D-290-swe-20262466`（未移除，未 gh，未合併）

### 根因（實跑確認）
- `proxy_guard.rs` `apply()` 在 `reqwest_reads_all()` 為真時原樣返回 builder（修正前約 `:105-110`），`Resolver` 不介入。
- 代理主機 DNS 失敗 → 一般連線錯誤 → 重試。修正前實跑輸出（CLI 測試，sandbox 內重試上限 1）：
  ```
  ALL_PROXY：ommd: connection error · retrying in 1s · attempt 1/1
  ommd: request to 127.0.0.1 failed: … <- dns error <- failed to lookup address information: Name or service not known (gave up after 1 retry)
  ```

### 修正
- `Resolver` 持有 `proxy_hosts`（代理變數的主機 → 變數名）。代理主機名稱解析失敗時回 `InvalidProxy(變數名)`，訊息為既有格式：`ALL_PROXY is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent)`，不含主機與帳號密碼。
- `apply` 兩個分支都安裝此 Resolver：reqwest 自行讀取的分支只在有代理變數時安裝，否則維持原狀。
- `client_timeouts::describe` 回 `InvalidProxy`（非 `TransportError`），分類器不重試（`retry/classify.rs:39`）。
- 格式正確可解析的代理：解析成功走原本的 `tokio::net::lookup_host`，行為不變。K5b（NO_PROXY）、K5c（`HTTP_PROXY`）、啟動行為（OQ-3）不變。

### 測試前後
- 單元（修正前 FAIL，斷言 `invalid_proxy`）：
  ```
  assertion `left == right` failed: ALL_PROXY http://127.0.0.1:9/
    left: None
   right: Some(InvalidProxy("ALL_PROXY"))
  ```
  修正後：`test tls::proxy_guard::tests::unresolvable_proxy_host_is_reported_without_retry ... ok`；`test result: ok. 9 passed; 0 failed`（`-p oh-my-moda-model --lib proxy_guard`）。
- CLI 端到端（修正前 FAIL，見上方輸出；修正後 PASS）：`unresolvable_proxy_host_fails_without_retry ... ok`；`d245_invalid_all_proxy`：`test result: ok. 6 passed; 0 failed`（含既有 K5、K5b、K5c 測試）。
- **不重試的證據：** CLI 測試斷言輸出不含 `retrying`、端點收到 0 個請求；單元測試斷言錯誤不是 `TransportError`。未以計數器直接量「請求次數 = 1」。

### cargo（worktree 的 `oh-my-moda/`）
- `cargo check --workspace --tests`：`Finished \`dev\` profile`（修正後 doc 註解也重跑一次）。
- `cargo test --workspace --no-fail-fast` 第二次（乾淨）：`EXIT=0`，`test result: ok` 353 行，`FAILED` 0 行。
- 第一次全量有 2 個時序測試失敗（`turn_interrupt::second_signal_tests::signal_as_hook_finishes_ends_process`、`d149_prompt_typeahead::typed_ahead_yes_never_answers_permission_prompt`），與 proxy 無關；兩者單獨重跑皆 PASS，全量重跑亦全綠。非 `d114_git_matrix`（D-286）。

### 未做／待確認
- 未跑 `tests/acceptance/D-245.sh`（交 qa 重驗 K5、P5、P6、P6n、V、K5b、K5c）。
- 訊息措辭仍為「is not a valid proxy URL」：D-245 驗收與既有測試釘住此字串，未改。DNS 失敗時措辭略寬鬆，lead 若要改成「cannot reach the proxy host」需同步改 D-245 驗收字串。
- 殘留邊界：代理主機與端點主機同名、且 NO_PROXY 涵蓋端點、DNS 失敗時，錯誤會誤標為代理變數。罕見，未處理。
- `HTTPS_PROXY` 搭配 http 端點直接連線：QA 觀察的既有行為，依 triage 不在本單範圍。

### 通知狀態
- 完工通知已送 wD:pT（`herdr agent prompt`，回傳 `"type":"agent_prompted"`）。

### 合併裁決（lead，2026-12-26）：不授權直接合併，重跑 CI
- **核對：** `gh pr view 848` → OPEN，head `7a9b6264d96b`。比 swe 完工時的 `7ec9b5d15` 多一個 commit `7a9b6264d`（PR 退回後的修正：代理主機名稱比對不分大小寫）。CI run `51904947829` 的基準 `4e18ca478` 之後，main 合入 #849 等產品碼（4 個檔）。
- **裁決：** 與 #825、#838、#841、#785、#844 同一判準，不授權直接合併，依規定重跑 CI。新增的修正 commit 也須以含新 main 的分支重跑。
- **執行方式：** platform 更新分支（`git merge main`，不 rebase、不 force），推送後 CI 以新 merge ref 重跑；綠燈後由 pr-merge 合併。
- **#838、#841：** 維持不合，裁決同前。
- **Done：** 不授權直接合併；待 platform 更新分支、CI 綠後合併。
