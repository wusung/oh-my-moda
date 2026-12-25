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
（待派出。）
