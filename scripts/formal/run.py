#!/usr/bin/env -S python3 -I
"""以 base .cfg 覆寫常數／性質後跑 TLC。

用法：
  run.py <base.cfg> [NAME=VALUE …] [--inv I1,I2] [--live|--no-live] [--trace]
  run.py --suite [base] [mutation] [limit]   跑 README 的全部檢查（不指定＝全部，約 8～10 分鐘）
環境：TLA2TOOLS＝tla2tools.jar 路徑；TLC_HEAP（預設 2g）；TLC_WORKERS（預設 2，上限 2）。
"""
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
JAR = os.environ.get("TLA2TOOLS") or str(Path.home() / ".local/share/tlaplus-v1.8.0/tla2tools.jar")


def build_cfg(base, sets, invs, live):
    out, mode = [], None
    for line in (HERE / base).read_text(encoding="utf-8").splitlines():
        head = line.strip()
        if head in ("INVARIANTS", "PROPERTIES"):
            mode = head
            continue
        if head.startswith("SYMMETRY"):
            mode = None
            if live is not True:
                out.append(line)
            continue
        if mode and line.startswith("  "):
            if mode == "INVARIANTS" and invs is None:
                out.append("INVARIANT " + head)
            if mode == "PROPERTIES" and live is None:
                out.append("PROPERTY " + head)
            continue
        mode = None
        m = re.match(r"\s+(\w+) = ", line)
        if m and m.group(1) in sets:
            line = f"  {m.group(1)} = {sets.pop(m.group(1))}"
        out.append(line)
    if sets:
        sys.exit(f"未知常數：{sorted(sets)}")
    out += [f"INVARIANT {i}" for i in (invs or [])]
    if live is True:
        out.append("PROPERTY ParkedResumes")
    return "\n".join(out) + "\n"


def flat(block):
    """TLC 一個狀態的文字 → {路徑: 值}。"""
    text = " ".join(block.split())
    tok = re.findall(r'"[^"]*"|\|->|:>|@@|/\\|[\[\](){},=]|[\w.\-]+', text)
    out, i = {}, 0

    def value(path):
        nonlocal i
        t = tok[i]
        if t == "[":
            i += 1
            while tok[i] != "]":
                k = tok[i]
                i += 2
                value(f"{path}.{k}")
                if tok[i] == ",":
                    i += 1
            i += 1
        elif t == "(":
            i += 1
            while tok[i] != ")":
                k = tok[i]
                i += 2
                value(f"{path}.{k}")
                if tok[i] == "@@":
                    i += 1
            i += 1
        elif t == "{":
            items = []
            i += 1
            while tok[i] != "}":
                items.append(tok[i])
                i += 1
            i += 1
            out[path] = "{" + " ".join(items) + "}"
        else:
            out[path] = t
            i += 1

    while i < len(tok):
        if tok[i] == "/\\":
            i += 1
        name = tok[i]
        i += 2
        value(name)
    return out


def diffs(o):
    """反例 → 每步只印改變的欄位。"""
    prev, lines = {}, []
    for m in re.finditer(r"(?ms)^(State (\d+): [^\n]*|Back to state [^\n]*|State (\d+): Stuttering)\n?(.*?)(?=^State |^Back to |^\d+ states generated|\Z)", o):
        head, body = m.group(1), m.group(4)
        if "/\\" not in body:
            lines.append(head)
            continue
        cur = flat(body.strip())
        ch = [f"{k}={v}" for k, v in cur.items() if prev.get(k) != v and prev]
        lines.append(f"{head.split(':')[0]}: " + (", ".join(ch) if prev else "(初始)"))
        prev = cur
    return "\n".join(lines)


def run(base, sets=None, invs=None, live=None, trace=False, label=""):
    with tempfile.TemporaryDirectory(dir=os.environ.get("TMPDIR")) as d:
        d = Path(d)
        (d / "SweLifecycle.tla").write_text((HERE / "SweLifecycle.tla").read_text(encoding="utf-8"), encoding="utf-8")
        (d / "SweLifecycle.cfg").write_text(build_cfg(base, dict(sets or {}), invs, live), encoding="utf-8")
        cmd = ["nice", "-n", "10", "java", f"-Xmx{os.environ.get('TLC_HEAP', '2g')}", "-XX:+UseSerialGC", "-cp", JAR,
               "tlc2.TLC", "-workers", str(min(2, int(os.environ.get("TLC_WORKERS", "2")))),
               "-metadir", str(d / "states"), "SweLifecycle"]
        t0 = time.time()
        p = subprocess.run(cmd, cwd=d, capture_output=True, text=True, check=False)
    o = p.stdout + p.stderr
    st = re.findall(r"([\d,]+) states generated, ([\d,]+) distinct states found", o)
    viol = re.search(r"Invariant (\w+) is violated", o)
    if os.environ.get("TLC_DUMP"):
        Path(os.environ["TLC_DUMP"]).write_text(o, encoding="utf-8")
    if viol:
        res = f"VIOLATED {viol.group(1)}"
    elif re.search(r"Temporal propert(y \w+ (is|was)|ies were) violated", o):
        res = "VIOLATED ParkedResumes"
    elif "No error has been found" in o:
        res = "PASS"
    else:
        res = "ERROR"
    gen, dist = st[-1] if st else ("?", "?")
    print(f"{label or base}: {res}  generated={gen} distinct={dist} {time.time() - t0:.0f}s", flush=True)
    if res == "ERROR":
        print(o[-3000:])
    if trace and res.startswith("VIOLATED"):
        print(diffs(o))
    return res


def base_of(scen, prop):
    return "live_park.cfg" if prop == "live" else f"fixed_{scen}.cfg"


def suite(parts=("base", "mutation", "limit")):
    bad = 0

    def expect(want, *a, **kw):
        nonlocal bad
        got = run(*a, **kw)
        if not got.startswith(want):
            bad += 1
            print(f"  !! 預期 {want}")

    if "base" in parts:
        print("== 基準（現行防護全開） ==")
        for s in ("park", "reassign", "cap4"):
            expect("PASS", f"fixed_{s}.cfg", label=f"fixed {s}")
        for s in ("park", "reassign"):
            expect("PASS", f"fixed_{s}.cfg", {"F_AtomicClose": "FALSE"}, invs=["NoCloseWorking"], live=False, label=f"{s} 非原子關閉 NoCloseWorking")
        expect("PASS", "live_park.cfg", label="fixed liveness ParkedResumes")
    if "mutation" in parts:
        print("== mutation：拿掉一個現行防護，必須出現反例 ==")
    for guard, scen, prop in MUTATIONS if "mutation" in parts else []:
        expect("VIOLATED", base_of(scen, prop), {g: "FALSE" for g in guard.split()}, invs=[] if prop == "live" else [prop],
               live=None if prop == "live" else False, label=f"mutation {guard} -> {prop} ({scen})")
    if "limit" in parts:
        print("== 已接受的限制：仍有反例（README「已接受的限制」） ==")
    for sets, scen, prop in LIMITS if "limit" in parts else []:
        expect("VIOLATED", base_of(scen, prop), dict(sets), invs=[] if prop == "live" else [prop],
               live=None if prop == "live" else False, label=f"limit {sets} -> {prop} ({scen})")
    print(f"SUITE {'OK' if not bad else f'FAIL {bad}'}")
    return 1 if bad else 0


MUTATIONS = [
    ("G_Cap", "cap4", "CapRespected"),
    ("G_AtomicCap", "cap4", "CapRespected"),
    ("G_LeadReserve", "cap4", "ReserveKept"),
    ("G_Dedupe G_DedupeSeesJob", "park", "NoDoubleHold"),
    ("G_DedupeSeesJob", "reassign", "NoDoubleHold"),
    ("G_Busy", "park", "NoCloseBg"),
    ("G_DecideGuarded", "reassign", "NoCloseBg"),
    ("G_Reassign", "reassign", "NoCloseReassigned"),
    ("G_Status G_FreshStatus", "park", "NoCloseWorking"),
    ("G_FreshStatus F_AtomicClose", "park", "NoCloseWorking"),
    ("G_ParkHold", "park", "NoRepushParked"),
    ("G_DispatchParkAware", "park", "NoRedispatchParked"),
    ("G_ResumeAfterClose", "park", "NoDoubleHold"),
    ("G_Scan", "park", "live"),
    ("G_ScanHeadAware", "park", "live"),
]
LIMITS = [
    ({"F_AtomicClose": "FALSE"}, "reassign", "NoCloseReassigned"),
    ({"DeferCapExpires": "TRUE"}, "park", "NoCloseBg"),
]


def main(argv):
    if argv[:1] == ["--suite"]:
        return suite(argv[1:] or ("base", "mutation", "limit"))
    if not argv:
        print(__doc__)
        return 2
    base, rest = argv[0], argv[1:]
    sets, invs, live, trace = {}, None, None, False
    i = 0
    while i < len(rest):
        a = rest[i]
        if a == "--inv":
            i += 1
            invs = [x for x in rest[i].split(",") if x]
        elif a == "--live":
            live = True
        elif a == "--no-live":
            live = False
        elif a == "--trace":
            trace = True
        else:
            k, v = a.split("=", 1)
            sets[k] = v
        i += 1
    return 0 if run(base, sets, invs, live, trace) == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
