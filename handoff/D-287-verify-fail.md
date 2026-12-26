**Task ID:** D-287
**來源：** 任務分支 `D-287-swe-20262453` 的 PR #841 review agent FAIL（head cccd8b9121ad7b730dc2d925bf354224b99bb678），PR https://github.com/wusung/oh-my-moda/pull/841
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-287｜實作缺陷｜未達 D-287-lead.md 裁決 A 第 3、5 條（「測試各自指向 tempdir」「不得以任何方式觸碰真實家目錄」）:只有 `tests/sa314_support/mod.rs` 設定 `OMMD_TEST_REGISTRY_ROOT`；`tests/d141_sandbox_settings.rs:163-183` 與 `tests/sa317_managed_sandbox.rs:99-115` 只把 `HOME` 指向 tempdir。重現:有 bwrap／socat、外層未設該變數時跑 `cargo test --workspace`（例如 `object_sections_merge_and_deny_read_applies`、`managed_enabled_keeps_user_deny_read`）→ 沙箱命令經 `bwrap.rs:146-151` 呼叫 `registry::dir()` → 取 passwd 家目錄 → 對真實 `~/.local/state/ommd/sandbox` 執行 `make_reachable`、`

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-287` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #841 review agent FAIL（head c1c1f05a80fc1123b54543a92469d04a98f0799d）
**來源：** 任務分支 `D-287-swe-20262453` 的 PR #841 review agent FAIL（head c1c1f05a80fc1123b54543a92469d04a98f0799d），PR https://github.com/wusung/oh-my-moda/pull/841
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-287｜實作缺陷｜未達 D-287-lead.md 裁決 A 第 3、5 條（「測試各自指向 tempdir」「不得以任何方式觸碰真實家目錄」）:仍有啟用 sandbox 的 spawn 點未設 `OMMD_TEST_REGISTRY_ROOT`。(1) `oh-my-moda/crates/oh-my-moda-cli/tests/d235_worktree_state.rs:354-371` `l4_state_is_read_only_in_the_sandbox`（`sandbox.enabled=true` 並執行 bash）經 `tests/d114_support/mod.rs:145-159` `command()` 啟動，該處 `env_clear()` 且只設 `HOME`。(2) `tests/d196_hook_safety.rs:60-64` `sandbox_and_deny_read_apply` 經 `tests/d196_support/mod.rs:196-201` 啟動，同樣 `env_clear()` 且只設 `HOME`。重現:有 bwra

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-287` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #841 review agent FAIL（head 590fd906c408b901d294249f732940418d2a8af9）
**來源：** 任務分支 `D-287-swe-20262453` 的 PR #841 review agent FAIL（head 590fd906c408b901d294249f732940418d2a8af9），PR https://github.com/wusung/oh-my-moda/pull/841
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-287｜實作缺陷｜`test-registry-root` 會編入 release，違反 D-287-lead.md 裁決 A 第 3 條（「僅 dev-dependency 啟用，release 不編入」）與第 4 條（正式行為仍由 passwd 家目錄決定）。`oh-my-moda/Cargo.toml:1-11` 為 virtual workspace 且未設 `resolver`，Cargo 採 resolver 1（`docs/coordination/integrate-last.log:1` 有此警告）；resolver 1 即使不建置測試目標，也會合併成員的 dev-dependency feature，因此 `oh-my-moda/crates/oh-my-moda-cli/Cargo.toml:42` 啟用的 feature 會進入 `.github/workflows/ci.yml:293` 的 `cargo build --release --locked -p oh-my-moda-cli --bin ommd`。重現:以該指令建置；會話一照常啟動、換掉 

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-287` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
