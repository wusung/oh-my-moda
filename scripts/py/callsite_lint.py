#!/usr/bin/env -S python3 -I
"""受管呼叫的位置檢查（CI lint job）：安全相關的啟動／寫入等呼叫只能出現在清單列的位置（設計：docs/architecture/POLICY-ENTRY-AUDIT/callsites.md）。

用法：callsite_lint.py [--repo <path>] [--rules <json>] [--report]（預設 repo＝本腳本所在 repo，規則檔＝scripts/callsites.json）
清單新增項目必須寫理由，審查時由 lead 確認。
規則檔：{規則: {"pattern": 正則, "why": 說明, "allow": {"<crate>/<src 內路徑>": [次數, "理由"]}}}
每個檔案的呼叫次數必須等於清單：多了是新入口，少了要下修清單。
不計：註解、字串內容、測試（tests.rs、*_tests.rs、tests/、#[cfg(test)] 之後同縮排的項目）。
輸出：`VIOLATION callsite <規則> <檔>:<行> …`、`SHRINK callsite …`；最後一行 `CALLSITE-LINT OK|FAIL <數量>`。
"""
import argparse, json, re, sys
from pathlib import Path

STRING = re.compile(r'"(?:\\.|[^"\\])*"')
ITEM_END = re.compile(r'^(\s*)[}\])]+[;,]?\s*$')

def code_lines(text):
    """→ [(行號, 去除註解、字串與測試後的程式)]"""
    out, skip, pending = [], None, False
    for n, raw in enumerate(text.splitlines(), 1):
        line = STRING.sub('""', raw).split("//")[0].rstrip()
        indent = len(raw) - len(raw.lstrip())
        if skip is not None:
            m = ITEM_END.match(line)
            if m and len(m.group(1)) == skip: skip = None
            continue
        if re.match(r"\s*#\[(cfg\(test\)|(tokio::)?test\b)", line): pending = True; continue
        if pending:
            if not line.strip() or line.lstrip().startswith("#["): continue
            pending = False
            if not line.endswith((";", "}")): skip = indent
            continue
        out.append((n, line))
    return out

def is_test(rel): return rel.name == "tests.rs" or rel.stem.endswith("_tests") or "tests" in rel.parts

def scan(repo, rules):
    found = {r: {} for r in rules}
    for p in sorted((repo / "oh-my-moda/crates").glob("*/src/**/*.rs")):
        rel = p.relative_to(repo / "oh-my-moda/crates")
        if is_test(rel): continue
        key = rel.as_posix().removeprefix("oh-my-moda-").replace("/src/", "/", 1)
        for n, line in code_lines(p.read_text(encoding="utf-8")):
            for r, rule in rules.items():
                for _ in re.finditer(rule["pattern"], line): found[r].setdefault(key, []).append(n)
    return found

def main():
    here = Path(__file__).resolve().parent; ap = argparse.ArgumentParser()
    ap.add_argument("--repo", type=Path, default=here.parents[1]); ap.add_argument("--rules", type=Path, default=here.parent / "callsites.json"); ap.add_argument("--report", action="store_true")
    a = ap.parse_args(); rules = json.loads(a.rules.read_text(encoding="utf-8")); bad = 0
    for r, files in scan(a.repo, rules).items():
        allow = rules[r]["allow"]
        for f in sorted(files.keys() | allow.keys()):
            lines, limit = files.get(f, []), allow.get(f, [0])[0]
            if a.report: print(f"{r}\t{f}\t{len(lines)}\t{','.join(map(str, lines))}")
            if len(lines) > limit: bad += 1; print(f"VIOLATION callsite {r} {f}:{lines[-1]} {len(lines)} 次 > 清單 {limit}（{rules[r]['why']}）")
            elif len(lines) < limit: bad += 1; print(f"SHRINK callsite {r} {f} {limit} -> {len(lines)}（請下修清單）")
    print(f"CALLSITE-LINT {'FAIL' if bad else 'OK'} {bad or sum(len(r['allow']) for r in rules.values())}"); return bool(bad)

if __name__ == "__main__": sys.exit(main())
