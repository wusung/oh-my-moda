**Task ID:** D-011
**From:** swe（D-011-auto-warning worktree）
**To:** platform（wD:pZ）
**Date:** 2026-12-05
**原交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-011-auto-warning.md

**分支:** `D-011-auto-warning`（base = develop）
**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/D-011-auto-warning`（repo 根；Cargo workspace 於 `oh-my-moda/` 子目錄）
**Commit:** 32741f8

**git log --oneline develop..HEAD**
```
32741f8 D-011: auto permission-prompts 啟動警語＋文件明示無沙盒／無路徑隔離
```

**改了哪些檔與原因**
1. `oh-my-moda/crates/oh-my-moda-cli/src/main.rs`
   - 新增 `warn_auto_permission_prompts_once()`：per-process `AtomicBool`，每次啟動至多印一次 stderr 警語；stdout 不受影響。
   - `load_settings()` 套用 CLI override 後檢查 `settings.permissions.prompts == Auto`（涵蓋 `--permission-prompts auto` 與 settings `permissions.prompts="auto"` 兩種來源）→ 觸發警語。`--print` 未指定旗標時 effective=deny（既有行為），不印警語；非 auto（預設 user／deny）不印警語。
   - `--permission-prompts` 的 arg doc 與 `AFTER_LONG_HELP` PERMISSIONS 區 auto 條目：明示 auto 自動核准所有工具呼叫、ommd 無沙盒／無路徑隔離、cwd 外可讀路徑（含 `~/.config/` 憑證路徑）不受保護。
2. `README.md`（repo 根）
   - 「權限模型」警示區塊新增「auto 沒有沙盒／沒有路徑隔離」條目（措辭與 stderr 警語一致，含啟動時 stderr 警語說明）。
   - `--permission-prompts` 對照表 auto 列補上「無沙盒／無路徑隔離，cwd 外可讀路徑（含 `~/.config/` 憑證路徑）不受保護」。

未觸碰：deny/ask/allow 矩陣、prompt 流程、FR-153-06／FR-153-18 行為、權限語意。未新增依賴。

**驗收條件（原文）**
1. `--permission-prompts auto` 啟動時（含 `--print` 非互動路徑與互動路徑），於 **stderr** 印出一條警語，明示：auto 會自動核准所有工具呼叫、**沒有沙盒／路徑隔離**（cwd 外可讀路徑與 `~/.config/` 等憑證路徑不受保護）。每次啟動至多一條；警語不得進 stdout（stdout 維持機器可讀）。
2. 未啟用 auto（預設 user 模式或 `--permission-prompts deny`）**不印**該警語。
3. `--help` 文字與 README 明確記載 auto 無路徑隔離／無沙盒（措辭與警語一致）。
4. `cargo check --workspace` 零錯誤（**cargo build／test 由 platform 執行**，swe 不跑）。

**實作對應驗收**
1. `load_settings` 內聯檢查，`--print` 路徑（`main.rs` effective_prompts：未指定旗標→Deny）與互動路徑（settings／CLI override）皆經過同一點；stderr；`AtomicBool` 保證每次啟動至多一條；stdout 未寫入任何警語。
2. effective 非 Auto（預設 user、`--permission-prompts deny`、`--print` 未指定旗標）不觸發。
3. `--help`：arg doc＋PERMISSIONS 區皆已更新；README 兩處同步；措辭與 stderr 警語一致（「NO sandbox and NO path isolation／無沙盒／無路徑隔離」，皆含 cwd 外可讀路徑與 `~/.config/` 憑證不受保護語意）。
4. `cargo check --workspace` 零錯誤（見下）。

**cargo check --workspace 最後 5 行（真實輸出，於 `/home/ubuntu/Workspace/oh-my-moda-wt/D-011-auto-warning/oh-my-moda` 執行）**
```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
```
（警告皆為既有 `oh-my-moda-ui` 未使用依賴／未用 import，非本次引入；零 error。）

**請 platform 執行**
1. rebase 至 develop、`cargo build --workspace`、`cargo test --workspace`。
2. 實測驗收 1～3：
   - `ommd --permission-prompts auto --print "hi" </dev/null` → stderr 含警語（含 `NO sandbox and NO path isolation` 字樣）；stdout 無警語；每次啟動僅一條。
   - `ommd --print "hi" </dev/null`（無旗標）與 `--permission-prompts deny` → stderr 無該警語。
   - 互動路徑 `--permission-prompts auto` 啟動 → stderr 警語恰好一條。
   - `ommd --help` 含 auto 無沙盒／無路徑隔離字樣。
3. merge --ff-only 至 develop、後續批次整合照常流程；產出測試報告／QA 報告（本交接單不含）。

**備註**
- 警語實作位置：`load_settings()` 末段（`oh-my-moda-cli/src/main.rs`），所有啟動路徑（list-models、print、interactive、slash handler 等）共用，靠 process 內 AtomicBool 去重。
- 若 settings file 設 `permissions.prompts="auto"`（未給 CLI 旗標）亦會觸發警語——此為「effective auto 即警示」的刻意行為，涵蓋旗標以外的 auto 來源。
