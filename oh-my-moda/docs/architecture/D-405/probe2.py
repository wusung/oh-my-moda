"""hook 的 if：哪些呼叫會觸發。bwrap 內、假 HOME、loopback stub、bypassPermissions。"""
import json,os,re,subprocess,sys,threading,concurrent.futures as F
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        tag=self.path.split('/')[2]; c=C[tag]; call=None
        if 'count_tokens' not in self.path and b.get('tools') and c['call'] and 'tool_result' not in json.dumps(b['messages']) and any(t['name']==c['call'][0] for t in b['tools']): call=c['call']
        blk={'type':'tool_use','id':'t1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); srv.daemon_threads=True; threading.Thread(target=srv.serve_forever,daemon=True).start()
MCP='''import json,sys
for l in sys.stdin:
    m=json.loads(l)
    if 'id' not in m: continue
    r={'initialize':{'protocolVersion':'2025-06-18','capabilities':{'tools':{}},'serverInfo':{'name':'srv','version':'1'}},'tools/list':{'tools':[{'name':'do','description':'d','inputSchema':{'type':'object','properties':{'x':{'type':'string'}}}}]},'tools/call':{'content':[{'type':'text','text':'ok'}]}}.get(m['method'],{})
    print(json.dumps({'jsonrpc':'2.0','id':m['id'],'result':r}),flush=True)
'''
N=[0]; L=threading.Lock()
def run(call,ifs,event='PreToolUse',mcp=False,raw=None,mode='bypassPermissions',extra=()):
    with L: N[0]+=1; tag=str(N[0])
    base=f'/tmp/{tag}'; h=base+'/h'; w=base+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w+'/src'); C[tag]={'call':call}
    for f in ('a.txt','src/b.rs'): open(f'{w}/{f}','w').write('x\n')
    hooks=[dict({'type':'command','command':f'echo {i} >>{base}/log'},**({'if':v} if v!='__none__' else {})) for i,v in enumerate(ifs)]
    json.dump({'hooks':{event:[{'hooks':hooks}]}},open(h+'/.claude/settings.json','w'))
    json.dump({'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/t/{tag}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
    a=[exe,'-p','go','--permission-mode',mode,*extra,'--debug-file',base+'/dbg']
    if mcp:
        open(base+'/mcp.py','w').write(MCP); a+=['--mcp-config',json.dumps({'mcpServers':{'srv':{'command':'/usr/bin/python3','args':['-I',base+'/mcp.py']}}}),'--strict-mcp-config']
    r=subprocess.run(a,cwd=w,env=env,capture_output=True,timeout=90,stdin=subprocess.DEVNULL,text=True)
    fired={int(x) for x in open(base+'/log').read().split()} if os.path.exists(base+'/log') else set()
    warn=[re.sub(r'^\S+ ','',l)[:220] for l in open(base+'/dbg',errors='replace') if re.search(r'\bif\b.{0,40}(condition|rule|invalid)|[Hh]ook.{0,40}(if\b|condition)|`if`|"if"|parse.{0,30}hook|too complex|pars(e|ing) (the )?command',l)] if os.path.exists(base+'/dbg') else []
    return fired,(r.stderr+('' if r.stdout.strip()=='ok' else ' OUT:'+r.stdout)).strip()[:300],warn[:4]
P=['__none__','Bash','Bash(*)','Bash(npm test)','Bash(npm test *)','Bash(npm *)','Bash(npm:*)','Bash(echo *)','Bash(cd *)','Bash(zzz *)']
CMDS=['npm test','npm test --x','echo hi','cd /tmp && npm test','FOO=1 npm test','FOO=$(date) npm test','timeout 5 npm test','nohup npm test','env npm test','nice npm test','xargs npm test','bash -c "npm test"','sh -c "npm test"','eval "npm test"','echo $(npm test)','echo `npm test`','cat <(npm test)','npm test | cat','echo a; npm test','(npm test)','{ npm test; }','if true; then npm test; fi','for i in 1; do npm test; done','f(){ npm test; }; f','echo "npm test"','$CMD test','/usr/bin/npm test','"npm" test','n\\pm test','npm  test','npm test &','npm test > o.txt','cat <<E\nnpm test\nE','npm test "unterminated','echo ${','echo hi && (','npm test ;; x','echo '+'a'*12000,' && '.join(['echo a']*60)+' && npm test','# only comment','']
I=['__none__','Bash(*)','Bash(touch *)','Bash(zzz *)']
for ev,mode,call,extra in (('PermissionRequest','default',('Bash',{'command':'touch z'}),()),('PermissionDenied','auto',('Bash',{'command':'touch z'}),()),('PermissionDenied','default',('Bash',{'command':'touch z'}),('--disallowedTools','Bash(touch *)')),('SubagentStop','bypassPermissions',('Agent',{'description':'d','prompt':'p','subagent_type':'general-purpose'}),()),('SubagentStart','bypassPermissions',('Agent',{'description':'d','prompt':'p','subagent_type':'general-purpose'}),())):
    f,e,wn=run(call,I,event=ev,mode=mode,extra=extra); print(f'EVENT {ev} {mode} {I} fired={sorted(f)} {e[:120]} {wn[:2]}',flush=True)
def hb():
    base='/tmp/hb'; h=base+'/h'; w=base+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w); C['hb']={'call':('Bash',{'command':'echo hi'})}
    json.dump({'hooks':{'PreToolUse':[{'hooks':[{'type':'command','command':'sleep 33'}]}]}},open(h+'/.claude/settings.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/t/hb','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    r=subprocess.run([exe,'-p','go','--output-format','stream-json','--verbose','--allowedTools','Bash(echo:*)'],cwd=w,env=env,capture_output=True,timeout=90,stdin=subprocess.DEVNULL,text=True)
    print('HB without --include-hook-events:',[l[:220] for l in r.stdout.splitlines() if 'tool_progress' in l or 'hook_' in l],flush=True)
hb()
os._exit(0)
