"""SA-370 第 3 張 PR 的試算：在 SA-369 的規則上加入 Anthropic 協定與模型層的 api、baseURL。
用法：python3 -I catalog_probe.py <api.json> <approved.json> [輸出 jsonl]。不連網。"""
import collections, gzip, json, sys, time, urllib.parse as U
RESP = {'@ai-sdk/openai', '@ai-sdk/xai'}
CHAT = {'@ai-sdk/openai-compatible', '@ai-sdk/groq', '@ai-sdk/mistral', '@ai-sdk/cerebras', '@ai-sdk/deepinfra', '@ai-sdk/togetherai',
        '@openrouter/ai-sdk-provider', 'venice-ai-sdk-provider', '@ai-sdk/gateway', '@aihubmix/ai-sdk-provider',
        '@saladtechnologies-oss/ai-sdk-provider', '@ai-sdk/google', '@ai-sdk/cohere', '@ai-sdk/alibaba'}
def api(npm, shape):
    if npm == '@ai-sdk/anthropic': return 'anthropic-messages'
    if shape: return {'completions': 'chat-completions', 'responses': 'responses'}[shape]
    if npm in RESP: return 'responses'
    return 'chat-completions' if npm in CHAT else None
def convert(m):
    lim = m['limit']; ctx = [x for x in (lim.get('context'), lim.get('input')) if x]
    r = {'id': m['id']}
    if m['name'] != m['id']: r['name'] = m['name']
    if ctx: r['context'] = min(ctx)
    if lim.get('output'): r['output'] = lim['output']
    if 'image' in m['modalities']['input']: r['image'] = True
    if m['reasoning']: r['effort'] = [v for o in m.get('reasoning_options') or [] if o['type'] == 'effort' for v in o['values'] if v in ('low', 'medium', 'high', 'xhigh', 'max')]
    c = m.get('cost') or {}
    price = lambda c: [c['input'], c['output'], c.get('cache_read'), c.get('cache_write')]
    if 'input' in c and 'output' in c:
        r['price'] = price(c)
        if c.get('tiers'): r['tiers'] = sorted([t['tier']['size'], *price(t)] for t in c['tiers'])
    return r
def main(src, approved, out=None):
    raw = json.load(open(src)); a = json.load(open(approved)); why = collections.Counter(); lines = []; apis = collections.Counter(); empty = []; mixed = collections.Counter(); owners = set()
    unknown = sorted(set(raw) - {r['id'] for r in a['providers']} - {r['id'] for r in a['excluded']})
    for r in a['providers']:
        p = raw.get(r['id'], {}); extra = set(p.get('env', [])) - set(r['env']) - set(r.get('ignoredEnv', []))
        assert not extra, (r['id'], extra)
        base = (r.get('baseURL') or p['api']).rstrip('/'); kind = api(p.get('npm', '@ai-sdk/openai-compatible'), None); models = []
        for _, m in sorted(p.get('models', {}).items()) if r['group'] != 'local' else []:
            o = m.get('provider') or {}; url = (o.get('api') or base).rstrip('/')
            for name, bad in (('no-tool', not m['tool_call']), ('no-text', 'text' not in m['modalities']['output']), ('deprecated', m.get('status') == 'deprecated'),
                              ('other-host', U.urlsplit(url)[:2] != U.urlsplit(base)[:2]), ('unknown-api', kind is None or api(o.get('npm') or p['npm'], o.get('shape')) is None)):
                if bad: why[name] += 1; break
            else:
                row = convert(m); own = api(o.get('npm') or p.get('npm'), o.get('shape'))
                if own != kind: row['api'] = own; mixed[f'{kind} -> {own}'] += 1
                if url != base: row['baseURL'] = url; mixed['另一路徑'] += 1
                if row.get('api') or row.get('baseURL'): owners.add(r['id'])
                if own == 'anthropic-messages':
                    kinds = {x['type'] for x in m.get('reasoning_options') or []}
                    if m['reasoning'] and 'budget_tokens' in kinds: row['thinking'] = 'budget'
                    if m['reasoning']: mixed['thinking ' + ('budget' if 'budget_tokens' in kinds else 'adaptive（有 effort）' if 'effort' in kinds else 'adaptive（型錄沒有 effort 或預算）')] += 1
                models.append(row)
        if not models and r['group'] != 'local': empty.append(r['id']); continue
        apis[kind] += 1
        e = {'id': r['id'], 'name': r.get('name') or p['name'], 'group': r['group'], 'verified': r['verified'], 'baseURL': base, 'api': kind, 'doc': r.get('doc') or p['doc'], 'env': r['env'], 'models': models}
        lines.append(json.dumps(e, ensure_ascii=False, separators=(',', ':')))
    text = '\n'.join(lines) + '\n'; data = text.encode(); t = time.time(); [json.loads(x) for x in lines]
    print('未核准', unknown); print('供應商', len(lines), dict(apis)); print('模型', text.count('{"id":') - len(lines)); print('略過', dict(why)); print('模型層', dict(mixed)); print('有模型層設定的供應商', len(owners), sorted(owners));
    print('Anthropic 供應商', [json.loads(x)['id'] for x in lines if json.loads(x)['api'] == 'anthropic-messages']); print('沒有模型而不列入', empty)
    print(f'原始 {len(data)} bytes，gzip -9 {len(gzip.compress(data, 9, mtime=0))} bytes')
    if out: open(out, 'w').write(text)
main(*sys.argv[1:])
