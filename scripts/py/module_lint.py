#!/usr/bin/env -S python3 -I
"""Rust 模組化 lint（規範正本：AGENTS.md「程式碼結構：模組化」；使用者 2026-12-10）。

用法：module_lint.py [--repo <path>] [--base <git ref>] [--write-baseline] [--report]
  掃描 oh-my-moda/crates/*/src/**/*.rs，量三種指標，與基準檔 scripts/module-baseline.json 比對：
    file   單檔行數上限：main.rs／lib.rs ≤ ENTRY_MAX，其他 ≤ FILE_MAX（測試檔 tests.rs、*/tests/*.rs 同樣適用）
    fn     單一函式行數 ≤ FN_MAX（以 rustfmt 縮排判定：`fn` 起始行到同縮排的 `}`；trait 宣告不計）
    inline src 內新增檔內測試區塊 `#[cfg(test)] mod tests { … }` 超過 INLINE_MAX 行（應改 `mod tests;` 子模組檔）
  整合測試登記（2026-12-27：每個 crate 只編一個測試執行檔 it）：tests/ 最上層不得有 .rs，tests/it/*.rs 都要在 tests/it/main.rs
    有一行 `mod <檔名>;`——沒登記的檔不會編譯、測試靜默漏跑 → FAIL（不進基準）
  基準（棘輪）：基準檔列出既有違規與其目前數值。
    - 不在基準內的新違規 → FAIL
    - 基準內項目超過基準值（變大）→ FAIL
    - 低於基準值或已不違規 → 印 SHRINK（請以 --write-baseline 下修並一起 commit）
  --base：另檢查基準檔本身只能下修（與 <base> 版本比較）：既有項目調高 → FAIL；新增項目只在該類別超出總量不增加時允許（印 BUDGET，
    用於拆函式／拆檔把額度轉給拆出的項目），否則 FAIL。CI 以 merge-base 呼叫。
  --write-baseline：以目前量測重寫基準檔（只寫違規項目），exit 0。
  --report：列出全部違規（含基準內），依超出量排序。
鍵：file＝相對 repo 的路徑；fn＝<路徑>::<函式名>（同檔同名取最大值）；inline＝路徑。
  搬移：fn 換了檔（新鍵）時，若基準有同名、且已不存在的舊鍵，數值不超過舊值 → 視為搬移（印 MOVED，不算新違規）。
輸出：`VIOLATION <類別> <鍵> <數值> > <上限或基準>`、`SHRINK <類別> <鍵> <基準> -> <數值>`；
  最後一行 `MODULE-LINT OK <檔案數>`（exit 0）| `MODULE-LINT FAIL <違規數>`（exit 1）| `MODULE-LINT ERROR <原因>`（exit 2）。
"""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ENTRY_MAX = 200
FILE_MAX = 800
FN_MAX = 100
INLINE_MAX = 30
BASELINE = "scripts/module-baseline.json"
RE_FN = re.compile(r'^(\s*)(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:extern\s+"[^"]*"\s+)?fn\s+(\w+)')
RE_TESTS = re.compile(r"^(\s*)(?:pub(?:\([^)]*\))?\s+)?mod\s+tests\s*\{")


def rs_files(repo):
    base = repo / "oh-my-moda" / "crates"
    return sorted(p for p in base.glob("*/src/**/*.rs") if p.is_file())


def unlisted_tests(repo):
    """→ 違規行：整合測試檔放在 tests/ 最上層，或 tests/it/ 的檔沒有登記在 main.rs。"""
    bad = []
    for tests in sorted((repo / "oh-my-moda" / "crates").glob("*/tests")):
        rel, root = tests.relative_to(repo).as_posix(), tests / "it" / "main.rs"
        bad += [f"VIOLATION tests {rel}/{p.name} 放在最上層會多編一個執行檔（移到 {rel}/it/ 並登記在 main.rs）" for p in sorted(tests.glob("*.rs"))]
        listed = set(re.findall(r"^mod (\w+);", root.read_text(encoding="utf-8"), re.M)) if root.is_file() else set()
        bad += [f"VIOLATION tests {rel}/it/{n}.rs 沒有登記在 {rel}/it/main.rs（加一行 `mod {n};`）"
                for n in sorted({p.stem for p in tests.glob("it/*.rs")} - {"main"} - listed)]
    return bad


def crate_of(rel):
    parts = rel.split("/")
    return parts[2] if len(parts) > 2 else ""


def file_limit(path):
    return ENTRY_MAX if path.name in ("main.rs", "lib.rs") else FILE_MAX


def fn_lengths(lines):
    """回傳 [(名稱, 行數)]。只算有本體的 fn：簽名到第一個以 { 或 ; 結尾的行，; → 宣告略過。"""
    out = []
    for i, line in enumerate(lines):
        m = RE_FN.match(line)
        if not m:
            continue
        indent, name = m.group(1), m.group(2)
        j = i
        while j < len(lines):
            s = lines[j].split("//")[0].rstrip()
            if s.endswith("{") or s.endswith(";") or s.endswith("}"):
                break
            j += 1
        if j >= len(lines):
            continue
        s = lines[j].split("//")[0].rstrip()
        if s.endswith(";"):
            continue
        if s.endswith("}") and s.count("{") and s.count("{") == s.count("}"):
            out.append((name, j - i + 1))   # 單行 fn
            continue
        end = indent + "}"
        k = j + 1
        while k < len(lines) and lines[k].rstrip() != end:
            k += 1
        if k < len(lines):
            out.append((name, k - i + 1))
    return out


def inline_tests(lines):
    """檔內 `#[cfg(test)] mod tests {` 區塊行數（多個取最大），沒有回 0。"""
    best = 0
    for i, line in enumerate(lines):
        m = RE_TESTS.match(line)
        if not m or i == 0 or "cfg(test)" not in lines[i - 1]:
            continue
        end = m.group(1) + "}"
        k = i + 1
        while k < len(lines) and lines[k].rstrip() != end:
            k += 1
        best = max(best, k - i + 1)
    return best


def measure(repo):
    """回傳 {類別: {鍵: 數值}}（只含違規）與掃描檔數。"""
    v = {"file": {}, "fn": {}, "inline": {}}
    files = rs_files(repo)
    for p in files:
        rel = p.relative_to(repo).as_posix()
        lines = p.read_text(encoding="utf-8", errors="replace").splitlines()
        if len(lines) > file_limit(p):
            v["file"][rel] = len(lines)
        n = inline_tests(lines)
        if n > INLINE_MAX:
            v["inline"][rel] = n
        for name, ln in fn_lengths(lines):
            if ln > FN_MAX:
                key = f"{rel}::{name}"
                v["fn"][key] = max(ln, v["fn"].get(key, 0))
    return v, len(files)


def limit_for(kind, key):
    if kind == "file":
        return ENTRY_MAX if key.endswith(("/main.rs", "/lib.rs")) else FILE_MAX
    return FN_MAX if kind == "fn" else INLINE_MAX


def load_json(text):
    data = json.loads(text) if text.strip() else {}
    return {k: dict(data.get(k, {})) for k in ("file", "fn", "inline")}


def moved_from(kind, key, val, old, cur, used):
    """fn 搬移：old 中同名、已不在 cur、值 >= val 且未被配對的鍵；沒有回 None。"""
    if kind != "fn":
        return None
    name = key.rsplit("::", 1)[-1]
    for k in sorted(old, key=lambda k: old[k]):
        if k not in cur and k not in used and k.rsplit("::", 1)[-1] == name and old[k] >= val:
            used.add(k)
            return k
    return None


def compare(cur, base):
    """回傳 (違規行, 下修行)。"""
    bad, shrink = [], []
    for kind in ("file", "fn", "inline"):
        b = base.get(kind, {})
        used = set()
        for key, val in sorted(cur[kind].items()):
            src = None if key in b else moved_from(kind, key, val, b, cur[kind], used)
            if src:
                shrink.append(f"MOVED {kind} {src} -> {key} {val}（請 --write-baseline 更新基準）")
            elif key not in b:
                bad.append(f"VIOLATION {kind} {key} {val} > {limit_for(kind, key)}")
            elif val > b[key]:
                bad.append(f"VIOLATION {kind} {key} {val} > 基準 {b[key]}")
            elif val < b[key]:
                shrink.append(f"SHRINK {kind} {key} {b[key]} -> {val}")
        for key, val in sorted(b.items()):
            if key not in cur[kind] and key not in used:
                shrink.append(f"SHRINK {kind} {key} {val} -> 已符合")
    return bad, shrink


def excess(kind, m):
    """該類別超出上限的總量（棘輪額度）。"""
    return sum(max(0, v - limit_for(kind, k)) for k, v in m.items())


def baseline_growth(new, old):
    """基準檔只能下修：既有項目調高 → 違規；新增項目只在「該類別超出總量不增加」時允許
    （拆函式／拆檔：大項目縮小釋出的額度可轉給拆出的新項目，例：async_main 2589→782 拆出 commands/default.rs::run 318）。"""
    bad = []
    for kind in ("file", "fn", "inline"):
        nk, ok, used = new.get(kind, {}), old.get(kind, {}), set()
        added = []
        for key, val in sorted(nk.items()):
            o = ok.get(key)
            if o is None and moved_from(kind, key, val, ok, nk, used):
                continue
            if o is None:
                added.append(key)
            elif val > o:
                bad.append(f"VIOLATION baseline {kind} {key} 基準由 {o} 調高為 {val}")
        if added and excess(kind, nk) > excess(kind, ok):
            for key in added:
                bad.append(f"VIOLATION baseline {kind} {key} 新增基準項目，且 {kind} 超出總量由 {excess(kind, ok)} 增為 {excess(kind, nk)}（新違規不得寫進基準，請拆模組）")
        elif added:
            for key in added:
                print(f"BUDGET {kind} {key} 新增基準項目（{kind} 超出總量 {excess(kind, ok)} -> {excess(kind, nk)}，未增加）")
    return bad


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default=str(Path(__file__).resolve().parents[2]))
    ap.add_argument("--base")
    ap.add_argument("--write-baseline", action="store_true")
    ap.add_argument("--report", action="store_true")
    a = ap.parse_args(argv)
    repo = Path(a.repo)
    if not (repo / "oh-my-moda" / "crates").is_dir():
        print(f"MODULE-LINT ERROR 找不到 {repo}/oh-my-moda/crates")
        return 2
    cur, n = measure(repo)
    bpath = repo / BASELINE
    if a.write_baseline:
        bpath.write_text(json.dumps(cur, ensure_ascii=False, indent=1, sort_keys=True) + "\n", encoding="utf-8")
        print(f"MODULE-LINT BASELINE {sum(len(x) for x in cur.values())} 項 → {BASELINE}")
        return 0
    if a.report:
        rows = [(val - limit_for(k, key), k, key, val) for k in cur for key, val in cur[k].items()]
        for over, k, key, val in sorted(rows, reverse=True):
            print(f"{k}\t{key}\t{val}\t上限 {limit_for(k, key)}\t超出 {over}")
    try:
        base = load_json(bpath.read_text(encoding="utf-8")) if bpath.exists() else load_json("")
    except (OSError, ValueError) as e:
        print(f"MODULE-LINT ERROR 基準檔無法讀取：{e}")
        return 2
    bad, shrink = compare(cur, base)
    bad += unlisted_tests(repo)
    if a.base:
        r = subprocess.run(["git", "-C", str(repo), "show", f"{a.base}:{BASELINE}"], capture_output=True, text=True)
        if r.returncode == 0:
            try:
                bad += baseline_growth(base, load_json(r.stdout))
            except ValueError as e:
                print(f"MODULE-LINT ERROR {a.base} 的基準檔無法解析：{e}")
                return 2
    for line in bad + shrink:
        print(line)
    if bad:
        print("修法：把超出的檔案或函式拆成子模組（AGENTS.md「程式碼結構：模組化」）；純搬移另開 PR。")
        print(f"MODULE-LINT FAIL {len(bad)}")
        return 1
    print(f"MODULE-LINT OK {n}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
