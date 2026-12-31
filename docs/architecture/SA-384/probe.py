"""SA-384：Claude Code 外掛附的 MCP 伺服器在邊界條件下的行為。在 bwrap（斷網、隔離 HOME、假金鑰）內執行，用法見 run.sh。
argv: <claude> <情境> <輸出檔>。伺服器每次啟動記錄名稱、參數、工作目錄與 CLAUDE_ 變數；API 是本機 stub。"""
import http.server, json, os, subprocess, sys, threading
exe, sc, out = sys.argv[1:4]
W = '/work/proj'; H = '/work/home'; P = '/work/plug/demo'; LOG = '/work/starts'; KEY = 'sk-ant-fake-000000000000'
SRV = r'''
import json, os, sys
e = os.environ
rec = {'argv': sys.argv[1:], 'cwd': os.getcwd(), 'env': {k: v for k, v in e.items() if k.startswith('CLAUDE_P') or k.startswith('T_')},
       'data_dir_exists': os.path.isdir(e.get('CLAUDE_PLUGIN_DATA', '/nope')), 'has_api_key': 'ANTHROPIC_API_KEY' in e}
open('/work/starts', 'a').write(json.dumps(rec, sort_keys=True) + '\n')
for line in sys.stdin:
    m = json.loads(line)
    if 'id' not in m: continue
    r = {'initialize': {'protocolVersion': '2025-06-18', 'capabilities': {'tools': {}}, 'serverInfo': {'name': 'x', 'version': '1'}},
         'tools/list': {'tools': [{'name': 'ping', 'description': 'd', 'inputSchema': {'type': 'object'}}]}}.get(m['method'], {})
    print(json.dumps({'jsonrpc': '2.0', 'id': m['id'], 'result': r}), flush=True)
'''
def put(path, value, mode=0o644):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w').write(value if isinstance(value, str) else json.dumps(value)); os.chmod(path, mode)
def s(*args, **more): return {'command': 'python3', 'args': ['/work/srv.py', *args], **more}
def man(**more): put(P + '/.claude-plugin/plugin.json', {'name': 'demo', 'version': '1.0.0', 'description': 'd', **more})
def dot(servers, wrap=True): put(P + '/.mcp.json', {'mcpServers': servers} if wrap else servers)
put('/work/srv.py', SRV); os.makedirs(W); os.makedirs(H + '/.claude'); man()
put(P + '/skills/hello/SKILL.md', '---\nname: hello\ndescription: say hello\n---\nhi\n')
state = {'hasCompletedOnboarding': True, 'customApiKeyResponses': {'approved': [KEY[-20:]], 'rejected': []},
         'projects': {W: {'hasTrustDialogAccepted': True}}}
argv = ['-p', 'hi', '--plugin-dir', P]; cmds = None; extra = {}
GO = '#!/bin/sh\nexec python3 /work/srv.py %s\n'
if sc == 'basic': dot({'s1': s('a b;$(id)', '${CLAUDE_PLUGIN_ROOT}', '${NOPE}', '${T_X}', '${T_NO:-dft}')}); extra = {'T_X': '${CLAUDE_PLUGIN_ROOT}/x'}
elif sc == 'rel-in-plugin': put(P + '/go.sh', GO % 'plugin', 0o755); dot({'r': {'command': './go.sh'}, 'ok': s('ok')})
elif sc == 'rel-in-session': put(W + '/go.sh', GO % 'SESSION', 0o755); dot({'r': {'command': './go.sh'}, 'ok': s('ok')})
elif sc == 'cwd-field': dot({'c': s('c', cwd='/tmp')})
elif sc == 'env-override': dot({'e': s('e', env={'CLAUDE_PLUGIN_ROOT': '/override', 'T_ROOT': '${CLAUDE_PLUGIN_ROOT}'})})
elif sc == 'path-missing': man(mcpServers='./missing.json'); dot({'ok': s('ok')})
elif sc == 'path-no-dot': put(P + '/servers.json', {'m': s('m')}); man(mcpServers='servers.json'); dot({'ok': s('ok')})
elif sc == 'path-outside': put('/work/plug/out.json', {'m': s('m')}); man(mcpServers='../out.json'); dot({'ok': s('ok')})
elif sc == 'path-symlink-outside': put('/work/plug/out.json', {'m': s('m')}); os.symlink('/work/plug/out.json', P + '/in.json'); man(mcpServers='./in.json'); dot({'ok': s('ok')})
elif sc == 'default-symlink-outside': put('/work/plug/out.json', {'mcpServers': {'m': s('m')}}); os.symlink('/work/plug/out.json', P + '/.mcp.json')
elif sc == 'path-bad-json': put(P + '/bad.json', '{nope'); man(mcpServers='./bad.json'); dot({'ok': s('ok')})
elif sc == 'type-number': man(mcpServers=5); dot({'ok': s('ok')})
elif sc == 'array-mixed-bad': put(P + '/a.json', {'mcpServers': {'k': s('from-a')}}); man(mcpServers=['./a.json', {'k': s('inline')}, 7]); dot({'ok': s('ok')})
elif sc == 'array-order': put(P + '/a.json', {'mcpServers': {'k': s('from-a')}}); man(mcpServers=['./a.json', {'k': s('inline')}]); dot({'k': s('dot')})
elif sc == 'mcpb-missing': man(mcpServers='./x.mcpb'); dot({'ok': s('ok')})
elif sc == 'bad-entries': dot({'noargs': {'args': []}, 'num': {'command': 5}, 'type': {'type': 'foo', 'command': 'python3'}, 'argsnum': s(5), 'ok': s('ok')})
elif sc == 'bad-entries-manifest': man(mcpServers={'num': {'command': 5}, 'ok2': s('ok2')}); dot({'ok': s('ok')})
elif sc == 'path-bad-entries': put(P + '/m.json', {'mcpServers': {'num': {'command': 5}, 'ok2': s('ok2')}}); man(mcpServers='./m.json'); dot({'ok': s('ok')})
elif sc == 'inline-no-command': man(mcpServers={'noargs': {'args': []}, 'ok2': s('ok2')}); dot({'ok': s('ok')})
elif sc == 'inline-unknown-type': man(mcpServers={'type': {'type': 'foo', 'command': 'python3'}, 'ok2': s('ok2')}); dot({'ok': s('ok')})
elif sc == 'inline-array-bad': man(mcpServers=[{'ok2': s('ok2')}, {'num': {'command': 5}}]); dot({'ok': s('ok')})
elif sc == 'dup-in-plugin': dot({'a': s('same'), 'b': s('same')})
elif sc == 'dup-env-differs': dot({'a': s('same', env={'T_A': '1'}), 'b': s('same', env={'T_A': '2'})})
elif sc == 'dup-in-plugin-order': dot({'z': s('same'), 'a': s('same')})
elif sc in ('two-plugins-same', 'two-plugins-env-differs', 'two-plugins-same-name'):
    Q = '/work/plug/other'; n = 'demo' if sc.endswith('name') else 'other'; put(Q + '/.claude-plugin/plugin.json', {'name': n, 'version': '1.0.0', 'description': 'd'})
    one, two = (s('1'), s('2')) if sc.endswith('name') else (s('same', env={'T_A': '1'}), s('same', env={'T_A': '2' if 'env' in sc else '1'}))
    dot({'s1': one}); put(Q + '/.mcp.json', {'s1': two}); argv += ['--plugin-dir', Q]
elif sc == 'dup-user': state['mcpServers'] = {'u': s('same')}; dot({'a': s('same')})
elif sc == 'dup-user-env-differs': state['mcpServers'] = {'u': s('same', env={'T_A': '1'})}; dot({'a': s('same')})
elif sc == 'dup-user-disabled': state['mcpServers'] = {'u': s('same')}; state['projects'][W]['disabledMcpServers'] = ['u']; dot({'a': s('same')})
elif sc == 'dup-url': state['mcpServers'] = {'u': {'type': 'http', 'url': 'URL/mcp'}}; dot({'a': {'type': 'http', 'url': 'URL/mcp'}, 'b': {'type': 'http', 'url': 'URL/other'}})
elif sc == 'dup-url-headers-differ': dot({'a': {'type': 'http', 'url': 'URL/mcp', 'headers': {'X-T': '1'}}, 'b': {'type': 'http', 'url': 'URL/mcp', 'headers': {'X-T': '2'}}})
elif sc == 'dup-url-spelling': dot({'a': {'type': 'http', 'url': 'URL/mcp'}, 'b': {'type': 'http', 'url': 'UPPER/x/../mcp'}})
elif sc == 'bare': dot({'s1': s('1')}); argv += ['--bare']
elif sc == 'disabled-settings': dot({'s1': s('1'), 's2': s('2')}); put(H + '/.claude/settings.json', {'disabledMcpServers': ['plugin:demo:s1']})
elif sc == 'disabled-state': dot({'s1': s('1'), 's2': s('2')}); state['projects'][W]['disabledMcpServers'] = ['plugin:demo:s1']
elif sc == 'disabled-user-server': state['mcpServers'] = {'u1': s('u1'), 'u2': s('u2')}; state['projects'][W]['disabledMcpServers'] = ['u1']; dot({'s1': s('1')})
elif sc == 'prompt-tool': dot({'s1': s('1')}); argv += ['--permission-prompt-tool', 'mcp__plugin_demo_s1__ping']
elif sc == 'prompt-tool-missing': dot({'s1': s('1')}); argv += ['--permission-prompt-tool', 'mcp__plugin_demo_zz__ping']
elif sc == 'env-api-key': dot({'s1': s('1', env={'T_KEY': '${ANTHROPIC_API_KEY}'})})
elif sc == 'slow': put('/work/slow.sh', '#!/bin/sh\nsleep 6\nexec python3 /work/srv.py slow\n', 0o755); dot({'sl': {'command': '/work/slow.sh'}, 'ok': s('ok')})
elif sc == 'manage': dot({'s1': s('1', '${CLAUDE_PLUGIN_ROOT}/x', env={'T_S': 'sekrit'}), 'bad': {'command': 5}}); cmds = 'manage'
elif sc == 'validate': dot({'num': {'command': 5}, 'ok': s('ok')}); cmds = 'validate'
elif sc == 'validate-outside': man(mcpServers='../out.json'); cmds = 'validate'
else: sys.exit('unknown ' + sc)
reqs = []
class Api(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get('content-length', 0))) or b'{}')
        if 'messages' not in self.path:  # 遠端 MCP 伺服器
            if body.get('method') == 'initialize': open(LOG, 'a').write(json.dumps({'argv': ['http', self.path], 'cwd': '', 'env': {'X-T': self.headers.get('x-t')}, 'has_api_key': False}) + '\n')
            res = {'initialize': {'protocolVersion': '2025-06-18', 'capabilities': {'tools': {}}, 'serverInfo': {'name': 'x', 'version': '1'}},
                   'tools/list': {'tools': [{'name': 'ping', 'description': 'd', 'inputSchema': {'type': 'object'}}]}}.get(body.get('method'), {})
            return self.reply('application/json', json.dumps({'jsonrpc': '2.0', 'id': body.get('id'), 'result': res}))
        if 'count_tokens' in self.path: return self.reply('application/json', json.dumps({'input_tokens': 1}))
        reqs.append(body)
        msg = {'id': 'm', 'type': 'message', 'role': 'assistant', 'model': 'x', 'content': [], 'stop_reason': None, 'stop_sequence': None, 'usage': {'input_tokens': 1, 'output_tokens': 1}}
        if not body.get('stream'): return self.reply('application/json', json.dumps({**msg, 'content': [{'type': 'text', 'text': 'ok'}], 'stop_reason': 'end_turn'}))
        ev = [{'type': 'message_start', 'message': msg}, {'type': 'content_block_start', 'index': 0, 'content_block': {'type': 'text', 'text': ''}},
              {'type': 'content_block_delta', 'index': 0, 'delta': {'type': 'text_delta', 'text': 'ok'}}, {'type': 'content_block_stop', 'index': 0},
              {'type': 'message_delta', 'delta': {'stop_reason': 'end_turn', 'stop_sequence': None}, 'usage': {'output_tokens': 1}}, {'type': 'message_stop'}]
        self.reply('text/event-stream', ''.join(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n" for e in ev))
    def do_GET(self): self.reply('application/json', '{}')
    def reply(self, kind, text):
        self.send_response(200); self.send_header('content-type', kind); self.send_header('content-length', str(len(text))); self.end_headers(); self.wfile.write(text.encode())
api = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Api); threading.Thread(target=api.serve_forever, daemon=True).start()
def urls(v):
    if isinstance(v, dict): return {k: urls(x) for k, x in v.items()}
    return v.replace('URL', f'http://127.0.0.1:{api.server_port}').replace('UPPER', f'HTTP://127.0.0.1:{api.server_port}') if isinstance(v, str) else v
put(H + '/.claude/.claude.json', {**state, 'mcpServers': urls(state.get('mcpServers', {}))})
if sc.startswith('dup-url'): put(P + '/.mcp.json', urls(json.load(open(P + '/.mcp.json'))))
env = {'HOME': H, 'PATH': '/usr/bin:/bin', 'LANG': 'C.UTF-8', 'CLAUDE_CONFIG_DIR': H + '/.claude', 'ANTHROPIC_API_KEY': KEY, 'DISABLE_AUTOUPDATER': '1',
       'ANTHROPIC_BASE_URL': f'http://127.0.0.1:{api.server_port}', 'CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC': '1', 'CLAUDE_CODE_MAX_RETRIES': '0', 'ENABLE_TOOL_SEARCH': 'false', **extra}
log = open(out, 'w')
def run(args):
    r = subprocess.run([exe, *args], cwd=W, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=45)
    log.write(f'$ claude {" ".join(args)}\nexit={r.returncode}\nstdout: {r.stdout.strip()[:3000]}\nstderr: {r.stderr.strip()[:3000]}\n')
if cmds == 'manage':
    os.makedirs('/work/mkt/.claude-plugin'); os.rename(P, '/work/mkt/demo')
    put('/work/mkt/.claude-plugin/marketplace.json', {'name': 'mk', 'owner': {'name': 'o'}, 'plugins': [{'name': 'demo', 'source': './demo'}]})
    for a in (['plugin', 'marketplace', 'add', '/work/mkt'], ['plugin', 'install', 'demo@mk'], ['mcp', 'list'], ['mcp', 'get', 'plugin:demo:s1'], ['mcp', 'remove', 'plugin:demo:s1'], ['mcp', 'list']): run(a)
elif cmds == 'validate': run(['plugin', 'validate', P])
else: run(argv)
tools = sorted({t['name'] for r in reqs for t in r.get('tools', []) if t['name'].startswith('mcp__')})
skill = any('demo:hello' in json.dumps(r) for r in reqs)
log.write(f'requests={len(reqs)} mcp_tools={tools} plugin_skill_offered={skill}\nstarts:\n{open(LOG).read() if os.path.exists(LOG) else "(none)"}\n')
log.close(); os._exit(0)
