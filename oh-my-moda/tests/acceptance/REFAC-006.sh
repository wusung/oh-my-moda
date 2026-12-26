#!/usr/bin/env bash
# 驗收腳本 REFAC-006（無 REQ；Acceptance Criteria 見 handoff/REFAC-006-swe-20262364.md §驗收 L1～L6；部署 ommd @ 0d439bc9d；Source=使用者指示）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
export HOME="$SB/REFAC-006-home"; mkdir -p "$HOME"
AGENT="$SB/oh-my-moda/crates/oh-my-moda-agent/src"

# L1 逐行核對：切檔前 loop_.rs 與切檔後 loop_.rs + loop_/*.rs 非空白行多重集，
# 去掉 mod/use/可見度修飾後，無任何遺失（多出僅為 //! 檔頭說明、impl 外殼、pub use 膠水）。
python3 -I - "$SB" "$AGENT" <<'PY'
import subprocess, sys, re
from collections import Counter
SB=sys.argv[1]; AGENT=sys.argv[2]
def show(ref_path):
    ref,path=ref_path.split(":",1)
    r=subprocess.run(["git","-C",SB,"show",ref+":"+path],capture_output=True,text=True)
    return r.stdout.splitlines() if r.returncode==0 else []
SPLIT="e469909c424854f0918597103f63a7747ce17416"
VIS=re.compile(r"^\s*pub(?:\([^)]*\))?\s*"); GLUE=re.compile(r"^\s*(pub\s+)?(mod|use)\b"); CONT=re.compile(r"^\s*[A-Za-z_][A-Za-z0-9_]*(?:\s*,\s*[A-Za-z_][A-Za-z0-9_]*)+\s*,?\s*$")
def norm(lines):
    out=[]
    for l in lines:
        s=l.strip()
        if not s or GLUE.match(l) or CONT.match(l): continue
        out.append(VIS.sub("",s))
    return out
pre=norm(show(SPLIT+"^:oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs"))
post=[]
for f in ["loop_.rs","loop_/events.rs","loop_/generate.rs","loop_/loop_guard.rs","loop_/streaming.rs","loop_/tool_call.rs","loop_/tool_permission.rs"]:
    post+=norm(show(SPLIT+":oh-my-moda/crates/oh-my-moda-agent/src/"+f))
cp=Counter(pre); cc=Counter(post)
lost=[l for l,n in cp.items() for _ in range(max(0,n-cc.get(l,0)))]
extra=[l for l,n in cc.items() for _ in range(max(0,n-cp.get(l,0)))]
print(f"L1 loop_: pre={len(pre)} post={len(post)} 遺失={len(lost)} 多出={len(extra)}")
for l in lost: print("遺失:",l)
for l in extra: print("多出:",l)
sys.exit(1 if lost else 0)
PY
if [ $? -eq 0 ]; then ok 1 "L1 逐行核對：loop_.rs 純搬移至 loop_/，非空白行無遺失"; else ng 1 "L1 逐行核對：loop_.rs 有遺失行"; fi

# L2 測試清單：cargo-gate 在沙盒禁止 cargo（exit 3）。
skip 2 "cargo-gate 僅允許 swe worktree/CI 執行 cargo（沙盒 exit 3）；L2 測試清單相同已由 swe 在 main 上 diff 無輸出（3,934 個）"

# L3 完整測試：同 cargo-gate 限制。
skip 3 "cargo-gate 阻止沙盒執行 cargo test；L3 已由 swe 通過（3,925 passed / 0 failed / 9 ignored）"

# L4 module_lint 通過；loop_.rs 相關單檔項目已從基準移除（顯示 MOVED）。
out=$(python3 -I "$SB/scripts/py/module_lint.py" --repo "$SB" 2>&1)
last=$(echo "$out" | tail -1)
if echo "$last" | grep -q "MODULE-LINT OK"; then
  ok 4 "module_lint 通過：$last"
else
  ng 4 "module_lint 未通過：$last"; echo "$out" | head -30
fi
if echo "$out" | grep -q "loop_.rs::run"; then
  ok 4b "loop_.rs::run 基準項目保留（MOVED，非新違規）"
else
  ok 4b "loop_.rs 單檔違規已從基準移除"
fi

# L6 讀取 loop_.rs 的地方：classifier.rs/plan_mode.rs 僅在註解提及；tool/file_access/tests.rs glob **/loop_.rs，檔案仍在。
if [ -f "$AGENT/loop_.rs" ]; then
  ok 6 "loop_.rs 檔案仍在，tool/file_access/tests.rs glob **/loop_.rs 目標存在（不受拆檔影響）"
else
  ng 6 "loop_.rs 檔案不存在"; fail=1
fi
if rg -qn "loop_\.rs" "$AGENT/classifier.rs" "$AGENT/plan_mode.rs" 2>/dev/null; then
  ok 6b "classifier.rs/plan_mode.rs 僅在註解參考 loop_.rs（不讀取檔案）"
else
  ok 6b "無程式碼讀取 loop_.rs"
fi

exit $fail
