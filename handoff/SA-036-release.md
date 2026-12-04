# Release Hand-off: SA-036

**Main commit:** 531f805（SA-036: 落實安全複核修正；含 62b785a、323a3ed、327fbc0、c49429f → rebase 後 531f805）

## 變更摘要
- `ommd --background` / `-b`：double-fork daemonize（fork 前印 `Background mode started`；孫行程 setsid、stdin→/dev/null、stderr→`logs/ommd.log`、stdout 繼承），呼叫端立即拿回控制權
- 子命令路徑（forward-subagent 等）banner 走 stderr，避免污染 stdout JSON；`--print` 等人類可讀路徑 banner 走 stdout
- pid 檔 `logs/ommd-<pid>.pid`（每次呼叫唯一，避免共用機器 flock 互卡）
- `logs/` 0700、`ommd.log` 0600；新增 `tests/background_mode.rs`（AC-01/02 + banner 順序斷言）
- workspace 新增 assert_cmd/predicates；.gitignore 加 `logs/`

## 驗證
- `cargo test --workspace`：全綠（19 suites ok），含新增 3 個 background_mode 測試（連續 5 次穩定通過）
- rebase 後重跑：綠
- e2e：`--background --print "test"` → banner + test；`--print "test"` → 僅 test
- 五項審查（正確性/規格/品質/安全/e2e）+ 複核：spec 複核裁定滿足放行條件 (a)；安全複核無阻擋項，已落實其修正建議（R1/R4/R5）；品質審查 F1/F2/F3 已修

## 測試報告
docs/test-reports/SA-036.md

## QA 報告
docs/qa/SA-036.md

## 已知限制（見 QA 報告全文）
- 退出碼恆為第一子行程之 code；pid 檔檔名（parent pid）≠ 內容（grandchild pid）
- 無 singleton、無優雅關機、pid 檔不自動清理、NFR-036-01 未量測
- daemonize 0.5.0 為 unmaintained；非特權場景可接受，勿以 root/sudo 執行

## 驗收
請依既有流程：cargo install --locked --force → `ommd --version` 煙霧測試 → 更新部署記錄 → 回報 DEPLOY PASS/FAIL。

## 部署結果
- platform 回報：DEPLOY PASS e905b2d（deploy-ommd.sh 以 main HEAD e905b2d 建置＝531f805 + backlog commit；ommd 0.1.0，sha256 178f2c7ad1f7028f）
