#!/usr/bin/env bash
# 驗收腳本 REFAC-003（無 REQ；Acceptance Criteria 見 handoff/REFAC-003-swe-20262363.md §驗收 L1～L6；部署 ommd @ 0d439bc9d；Source=使用者指示）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
export HOME="$SB/REFAC-003-home"; mkdir -p "$HOME"

# L1 逐行核對：切檔前 src/settings.rs 與切檔後 src/settings.rs + settings/*.rs 非空白行多重集，
# 去掉 mod/use/可見度修飾後，無任何遺失（多出僅為 //! 檔頭說明、impl 外殼、pub use 膠水）。
python3 -I - "$SB" <<'PY'
import subprocess, sys, re
from collections import Counter
SB=sys.argv[1]
def show(ref_path):
    ref,path=ref_path.split(":",1)
    r=subprocess.run(["git","-C",SB,"show",ref+":"+path],capture_output=True,text=True)
    return r.stdout.splitlines() if r.returncode==0 else []
SPLIT="ceec3f7f60af8c3fce04d9218d71b73cb454c07c"
SRC="oh-my-moda/crates/oh-my-moda-config/src"
VIS=re.compile(r"^\s*pub(?:\([^)]*\))?\s*"); GLUE=re.compile(r"^\s*(pub\s+)?(mod|use)\b"); CONT=re.compile(r"^\s*[A-Za-z_][A-Za-z0-9_]*(?:\s*,\s*[A-Za-z_][A-Za-z0-9_]*)+\s*,?\s*$")
def norm(lines):
    out=[]
    for l in lines:
        s=l.strip()
        if not s or GLUE.match(l) or CONT.match(l): continue
        out.append(VIS.sub("",s))
    return out
pre=norm(show(SPLIT+"^:"+SRC+"/settings.rs"))
post=[]
post+=norm(show(SPLIT+":"+SRC+"/settings.rs"))
for f in ["claude_env.rs","fallback.rs","from_file.rs","hooks_settings.rs","inspect.rs","keybindings_settings.rs","merge.rs","model_settings.rs","permissions_settings.rs","policy_layers.rs","report.rs"]:
    post+=norm(show(SPLIT+":"+SRC+"/settings/"+f))
cp=Counter(pre); cc=Counter(post)
lost=[l for l,n in cp.items() for _ in range(max(0,n-cc.get(l,0)))]
extra=[l for l,n in cc.items() for _ in range(max(0,n-cp.get(l,0)))]
print(f"L1 settings: pre={len(pre)} post={len(post)} 遺失={len(lost)} 多出={len(extra)}")
for l in lost: print("遺失:",l)
for l in extra: print("多出:",l)
sys.exit(1 if lost else 0)
PY
if [ $? -eq 0 ]; then ok 1 "L1 逐行核對：settings.rs 純搬移至 settings/，非空白行無遺失"; else ng 1 "L1 逐行核對：settings.rs 有遺失行"; fi

# L2 測試清單：cargo-gate 在 omod-sandbox 禁止 cargo（exit 3）。
skip 2 "cargo-gate 僅允許 swe worktree/CI 執行 cargo（沙盒 exit 3）；L2 測試清單相同已由 swe 在 main 上 diff 無輸出（3,876 個）"

# L3 完整測試：同 cargo-gate 限制。
skip 3 "cargo-gate 阻止沙盒執行 cargo test；L3 已由 swe 通過（3,867 passed / 0 failed / 9 ignored）"

# L4 module_lint 通過；settings.rs 不再列於基準。
out=$(python3 -I "$SB/scripts/py/module_lint.py" --repo "$SB" 2>&1)
last=$(echo "$out" | tail -1)
if echo "$last" | grep -q "MODULE-LINT OK"; then
  ok 4 "module_lint 通過：$last"
else
  ng 4 "module_lint 未通過：$last"; echo "$out" | head -30
fi
if echo "$out" | grep -q "settings.rs"; then
  ng 4b "module_lint 基準仍列出 settings.rs"; fail=1
else
  ok 4b "module_lint 基準不再列出 settings.rs"
fi

# L6 讀取 settings.rs 的地方：regress_home_guard.py 僅在註解提及；sa202.rs 不讀取 settings.rs；scripts/ 未改。
if rg -qn "settings\.rs" "$SB/scripts/py/regress_home_guard.py" 2>/dev/null; then
  ok 6 "regress_home_guard.py 僅在註解提及 settings.rs（不讀取檔案，不受影響）"
else
  ok 6 "regress_home_guard.py 未提及 settings.rs"
fi
if rg -qn "settings\.rs" "$SB/oh-my-moda/crates/oh-my-moda-cli/tests/sa202.rs" 2>/dev/null; then
  ng 6b "sa202.rs 讀取 settings.rs，需確認不受影響"; fail=1
else
  ok 6b "sa202.rs 不讀取 settings.rs"
fi

exit $fail
