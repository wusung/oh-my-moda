**Task ID:** PROC-windows-build-gate
**From:** lead　**To:** coordinator
**優先度：** High

## 事實（2027-01-02）

- PR #1230（SA-440）`windows-build: FAILURE`，仍由 `pr-merge.sh` 合入；`docs/test-reports/SA-440.md` 記 `CI NOREGRESS` 與 `windows-build | failure`。
- main 之後的完成 run（53272003995、53274868398）`windows-build` 皆 `failure`（`pinned.rs` 無條件 `use std::os::unix`）。
- 查 `handoff/` 沒有針對此失敗的 `MAIN-CI-fail-*` 單。

## 需要

1. CI 判定納入 `windows-build`：PR 新增的 Windows 編譯失敗不得判 `NOREGRESS`。
2. main 壞掉偵測同樣納入。

產品端修正已另派：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-windows-swe-ommd.md`。

## Reply
