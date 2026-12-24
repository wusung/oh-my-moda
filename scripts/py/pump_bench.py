#!/usr/bin/env -S python3 -I
"""推進器規則量測（PUMP-perf／PROC-pump-120s 2026-12-24）：在不碰真系統的前提下，跑 pump.sh 指定規則區段，量耗時與子程序次數，並列出推送決策。

為何不跑整輪 pump.sh：lib-roles.sh 把 ROOT 寫死為真 repo，pump.sh 會真的推送、開關 tab、背景啟動 release／main 推送，
  且 gh／herdr 即時呼叫在本環境無法重現。因此本檔建一個「沙盒 ROOT」，只對它執行：
  - 資料（backlog、handoff、docs/acceptance、oh-my-moda/、.git）：符號連結到真 repo（唯讀使用：git log／show／cat-file、rg、讀檔）；
  - docs/coordination：真目錄的符號連結，但 .pump 是沙盒自有目錄（狀態檔、acc-log-cache 寫這裡，跨次執行保留＝接近正式環境的熱快取）；
  - scripts/：由 --tree 指定的 checkout 複製（before／after 各跑各的版本）；lib-roles.sh 的 ROOT 行改指沙盒；
  - herdr 換成假的（JSON 固定：workspace 內有 qa tab、agent idle），git／python3 以計數包裝；
  - push 換成記錄函式（不推送），log 不寫 patrol.log。
  pump.sh 的規則區段（預設 `# 6 驗收` 至 `# 6b`）原文照跑，所以決策與耗時來自真的程式碼與真的資料。
  未涵蓋的規則（gh／herdr 即時呼叫為主）無法在此重現，見 docs 與 PR 說明的估算。

用法：
  python3 -I scripts/py/pump_bench.py --tree <checkout 根> [--runs 3] [--from "# 6 驗收"] [--to "# 6b "] [--work <沙盒根目錄>] [--out <結果 JSON>]
  輸出最後一行 `BENCH <秒>s`（各次）；決策（PUSH／QA）寫進 --out 的 JSON，供兩版比對：
  python3 -I scripts/py/pump_bench.py --compare a.json b.json   → 決策逐行相同 exit 0，否則 exit 1
"""
import argparse
import json
import shutil
import subprocess
import sys
import time
from pathlib import Path

REAL_ROOT = Path("/home/ubuntu/Workspace/oh-my-moda")
ROOT_LINE = "ROOT=/home/ubuntu/Workspace/oh-my-moda"
HEADER_KEY = "LEAD=${RESIDENT[lead]}"
FAKE_HERDR = r"""#!/usr/bin/env bash
echo "herdr $*" >> "$BENCH_CALLS"
case "$1 $2" in
  "tab list") echo '{"result":{"tabs":[{"tab_id":"t1","label":"qa"}]}}' ;;
  "pane list") echo '{"result":{"panes":[{"pane_id":"wD:p1","tab_id":"t1"}]}}' ;;
  "agent get") echo '{"result":{"agent":{"agent_status":"idle"}}}' ;;
  *) echo '{}' ;;
esac
"""
DRIVER = r"""set -u
export PATH="$BENCH_BIN:$PATH"
. "$BENCH_ROOT/scripts/lib-roles.sh"
. "$BENCH_ROOT/scripts/lib-release.sh"
@@HEADER@@
CD=$COORD/.pump; mkdir -p "$CD"
tabs=$(herdr tab list --workspace $WS)
push() { echo "PUSH|$1|$3|$4" >> "$BENCH_OUT"; return 0; }
log() { :; }
is_idle() { return 0; }
t0=$EPOCHREALTIME
@@BLOCK@@
t1=$EPOCHREALTIME
echo "QA|${qa_ids[*]:-}" >> "$BENCH_OUT"
awk -v a="$t0" -v b="$t1" 'BEGIN{printf "SECONDS|%.2f\n", b-a}' >> "$BENCH_OUT"
"""
WRAP = """#!/usr/bin/env bash
echo "{name}" >> "$BENCH_CALLS"
exec {real} "$@"
"""


def extract(pump_text, start, end):
    """→ (header 行, 規則區段文字)；start／end 為行首子字串（區段不含 end 行）。"""
    lines = pump_text.splitlines()
    hdr = next(ln for ln in lines if ln.startswith(HEADER_KEY))
    s = next(i for i, ln in enumerate(lines) if ln.startswith(start))
    e = next(i for i, ln in enumerate(lines) if i > s and ln.startswith(end))
    return hdr, "\n".join(lines[s:e])


def sandbox(work, tree):
    """建沙盒 ROOT（見檔頭）；work 內的 .pump 跨次保留。→ 沙盒根目錄 Path。"""
    root = Path(work) / "root"
    root.mkdir(parents=True, exist_ok=True)
    for name in ("handoff", "oh-my-moda"):
        link = root / name
        if not link.exists() and not link.is_symlink():
            link.symlink_to(REAL_ROOT / name)
    if not (root / ".git").exists():
        (root / ".git").symlink_to(REAL_ROOT / ".git")
    doc = root / "docs"
    doc.mkdir(exist_ok=True)
    real_docs = REAL_ROOT / "docs"
    for ent in (real_docs.iterdir() if real_docs.is_dir() else []):   # CI 的 checkout 可能沒有 docs/
        if ent.name != "coordination" and not (doc / ent.name).exists():
            (doc / ent.name).symlink_to(ent)
    coord = doc / "coordination"
    coord.mkdir(exist_ok=True)
    # docs/coordination 複製（不用符號連結）：規則區段會寫 patrol.log、.qa-accept-ids 等狀態檔（PR-794 review），寫到副本
    real_coord = REAL_ROOT / "docs" / "coordination"
    if real_coord.is_dir():
        shutil.copytree(real_coord, coord, ignore=shutil.ignore_patterns(".pump"), dirs_exist_ok=True)
    (coord / ".pump").mkdir(exist_ok=True)
    scripts = root / "scripts"
    shutil.rmtree(scripts, ignore_errors=True)
    shutil.copytree(Path(tree) / "scripts", scripts, symlinks=False)
    lib = scripts / "lib-roles.sh"
    text = lib.read_text(encoding="utf-8")
    if ROOT_LINE not in text:
        raise SystemExit(f"ABORT lib-roles.sh 找不到 {ROOT_LINE!r}")
    lib.write_text(text.replace(ROOT_LINE, f"ROOT={root}", 1), encoding="utf-8")
    return root


def bin_dir(work):
    b = Path(work) / "bin"
    shutil.rmtree(b, ignore_errors=True)
    b.mkdir(parents=True)
    (b / "herdr").write_text(FAKE_HERDR, encoding="utf-8")
    for name, real in (("git", shutil.which("git")), ("python3", shutil.which("python3"))):
        (b / name).write_text(WRAP.format(name=name, real=real), encoding="utf-8")
    for f in b.iterdir():
        f.chmod(0o755)
    return b


def run_once(tree, work, start, end):
    pump = (Path(tree) / "scripts" / "pump.sh").read_text(encoding="utf-8")
    hdr, block = extract(pump, start, end)
    root = sandbox(work, tree)
    b = bin_dir(work)
    out, calls = Path(work) / "out.txt", Path(work) / "calls.txt"
    out.unlink(missing_ok=True)
    calls.unlink(missing_ok=True)
    driver = Path(work) / "driver.sh"
    driver.write_text(DRIVER.replace("@@HEADER@@", hdr).replace("@@BLOCK@@", block), encoding="utf-8")
    env = {"PATH": "/usr/bin:/bin", "HOME": str(Path.home()), "BENCH_BIN": str(b), "BENCH_ROOT": str(root),
           "BENCH_OUT": str(out), "BENCH_CALLS": str(calls)}
    marker = Path(work) / "guard.marker"
    marker.touch()
    drv = subprocess.run(["bash", str(driver)], env=env, capture_output=True, text=True, timeout=900, check=False)
    # 寫入守門：handoff 仍以符號連結共用（3.3G，無法複製），規則區段若寫到真 handoff 會在此回報
    wrote = subprocess.run(["find", str(REAL_ROOT / "handoff"), str(REAL_ROOT / "docs" / "coordination"),
                            "-newer", str(marker), "-not", "-path", "*/.pump/*"],
                           capture_output=True, text=True, timeout=600).stdout.split()
    if wrote:
        print(f"WARN 真系統被寫入 {len(wrote)} 個檔（首例 {wrote[0]}）", file=sys.stderr)
    rows = out.read_text(encoding="utf-8").splitlines() if out.exists() else []
    sec = next((float(r.split("|", 1)[1]) for r in rows if r.startswith("SECONDS|")), None)
    # 決策行去掉沙盒路徑（work 目錄不同不影響比對）
    decisions = [r.replace(str(root), "<ROOT>") for r in rows if r.startswith(("PUSH|", "QA|"))]
    counts = {}
    if calls.exists():
        for line in calls.read_text(encoding="utf-8").splitlines():
            c = line.split()[0] if line.split() else ""   # git／python3／herdr（herdr 行只計 herdr）
            counts[c] = counts.get(c, 0) + 1
    # 驅動失敗（rc≠0、缺 SECONDS 行）不算量測結果；compare 對無效結果一律 DIFF（PR-794 review：避免假陽性）
    ok = drv.returncode == 0 and sec is not None
    if not ok:
        print(f"ERROR 驅動失敗 rc={drv.returncode} {(drv.stderr or '')[-300:]}", file=sys.stderr)
    return {"ok": ok, "seconds": sec, "calls": counts, "decisions": decisions}


def compare(a, b):
    """→ 兩份結果的決策逐行相同 → True；秒數與子程序次數不比（次數本來就是要改善的對象）。任一份含無效量測 → False。"""
    da, db = json.loads(Path(a).read_text(encoding="utf-8")), json.loads(Path(b).read_text(encoding="utf-8"))
    if not da["runs"] or len(da["runs"]) != len(db["runs"]):
        return False
    if any(not r.get("ok", False) for r in da["runs"] + db["runs"]):
        return False
    return all(x["decisions"] == y["decisions"] for x, y in zip(da["runs"], db["runs"]))


def main(argv):
    if argv[:1] == ["--compare"]:
        same = compare(argv[1], argv[2])
        print("PARITY SAME" if same else "PARITY DIFF", flush=True)
        return 0 if same else 1
    ap = argparse.ArgumentParser()
    ap.add_argument("--tree", required=True)
    ap.add_argument("--runs", type=int, default=3)
    ap.add_argument("--from", dest="start", default="# 6 驗收")
    ap.add_argument("--to", dest="end", default="# 6b ")
    ap.add_argument("--work", default=str(Path.home() / ".cache" / "oh-my-moda-pump-bench"))
    ap.add_argument("--out", default="")
    a = ap.parse_args(argv)
    runs = []
    for _ in range(a.runs):
        t = time.time()
        r = run_once(a.tree, a.work, a.start, a.end)
        r["wall"] = round(time.time() - t, 2)
        runs.append(r)
        if not r["ok"]:
            print("ERROR 量測失敗（見上方 stderr）", flush=True)
            return 2
        print(f"BENCH {r['seconds']}s calls={json.dumps(r['calls'], sort_keys=True)}", flush=True)
    if a.out:
        Path(a.out).write_text(json.dumps({"tree": a.tree, "runs": runs}, ensure_ascii=False, indent=1), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
