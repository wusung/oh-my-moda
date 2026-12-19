**Task ID:** SA-254
**來源：** 任務分支 `SA-254-swe-20261834` 的 PR #394 review agent FAIL（head 75cba4bcdd36ee708da113316d475d3878806199），PR https://github.com/wusung/oh-my-moda/pull/394
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-254｜實作缺陷｜crates/oh-my-moda-config/src/safety_refusal.rs 三處邏輯缺陷會導致模組自有單元測試失敗（`cargo test --workspace` 非綠，違反 REQ-248 NFR-248-02）:① `sudo rm -rf /` 不會被拒絕（`is_destructive_rm` 僅以 `rm` / `rm ` 開頭比對起首詞，`sudo` 開頭直接放行，與測試 `refuses_rm_rf_root_and_home` 及「系統破壞指令預設拒絕」FR-248-01/AC-248-01 矛盾）；② `rm --preserve-root -rf /` 被誤判拒絕（測試 `allows_normal_rm` 期望放行，實作只要參數含 `/` 且帶 `-rf` 就拒絕，誤殺正常操作）；③ `mkfs.ext4 /dev/sda` 不會被拒絕（`is_disk_wipe` 的 `is_cmd` 僅比對首詞 `mkfs` 或 `mkfs `，`mkfs.ext4` 命名不命中，與測試 `refuses_disk_wipe_too

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-254` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
