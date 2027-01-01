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
def run(call,ifs,event='PreToolUse',mcp=False,raw=None):
    with L: N[0]+=1; tag=str(N[0])
    base=f'/tmp/{tag}'; h=base+'/h'; w=base+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w+'/src'); C[tag]={'call':call}
    for f in ('a.txt','src/b.rs'): open(f'{w}/{f}','w').write('x\n')
    hooks=[dict({'type':'command','command':f'echo {i} >>{base}/log'},**({'if':v} if v!='__none__' else {})) for i,v in enumerate(ifs)]
    json.dump({'hooks':{event:[{'hooks':hooks}]}},open(h+'/.claude/settings.json','w'))
    json.dump({'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/t/{tag}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
    a=[exe,'-p','go','--permission-mode','bypassPermissions','--debug-file',base+'/dbg']
    if mcp:
        open(base+'/mcp.py','w').write(MCP); a+=['--mcp-config',json.dumps({'mcpServers':{'srv':{'command':'/usr/bin/python3','args':['-I',base+'/mcp.py']}}}),'--strict-mcp-config']
    r=subprocess.run(a,cwd=w,env=env,capture_output=True,timeout=90,stdin=subprocess.DEVNULL,text=True)
    fired={int(x) for x in open(base+'/log').read().split()} if os.path.exists(base+'/log') else set()
    warn=[re.sub(r'^\S+ ','',l)[:220] for l in open(base+'/dbg',errors='replace') if re.search(r'\bif\b.{0,40}(condition|rule|invalid)|[Hh]ook.{0,40}(if\b|condition)|`if`|"if"|parse.{0,30}hook|too complex|pars(e|ing) (the )?command',l)] if os.path.exists(base+'/dbg') else []
    return fired,(r.stderr+('' if r.stdout.strip()=='ok' else ' OUT:'+r.stdout)).strip()[:300],warn[:4]
P=['__none__','Bash','Bash(*)','Bash(npm test)','Bash(npm test *)','Bash(npm *)','Bash(npm:*)','Bash(echo *)','Bash(cd *)','Bash(zzz *)']
CMDS=['npm test','npm test --x','echo hi','cd /tmp && npm test','FOO=1 npm test','FOO=$(date) npm test','timeout 5 npm test','nohup npm test','env npm test','nice npm test','xargs npm test','bash -c "npm test"','sh -c "npm test"','eval "npm test"','echo $(npm test)','echo `npm test`','cat <(npm test)','npm test | cat','echo a; npm test','(npm test)','{ npm test; }','if true; then npm test; fi','for i in 1; do npm test; done','f(){ npm test; }; f','echo "npm test"','$CMD test','/usr/bin/npm test','"npm" test','n\\pm test','npm  test','npm test &','npm test > o.txt','cat <<E\nnpm test\nE','npm test "unterminated','echo ${','echo hi && (','npm test ;; x','echo '+'a'*12000,' && '.join(['echo a']*60)+' && npm test','# only comment','']
with F.ThreadPoolExecutor(8) as ex:
    print('PATTERNS',{i:p for i,p in enumerate(P)})
    for c,res in zip(CMDS,ex.map(lambda c:run(('Bash',{'command':c}),P),CMDS)):
        f,e,w=res; print(f'CMD {c[:70]!r:74} fired={sorted(f)} {e[:120]} {w if w else ""}',flush=True)
    BAD=['Bash(','Bash)','Bash()','bash(npm *)','BASH','NoSuchTool(x)','NoSuchTool','','   ','npm *','Bash(npm *) || Bash(echo *)','Bash(npm *)|Bash(echo *)','Bash(npm *), Bash(echo *)','*','mcp__nope','Read','Edit(*.txt)',5,True,None,['Bash(npm *)'],{'a':1}]
    for v,res in zip(BAD,ex.map(lambda v:(run(('Bash',{'command':'npm test'}),[v,'__none__']),run(('Bash',{'command':'echo hi'}),[v,'__none__'])),BAD)):
        print(f'BAD {v!r:34} npm={sorted(res[0][0])} echo={sorted(res[1][0])} {res[0][1][:200]} {res[0][2]}',flush=True)
    w='/tmp/{}/w'
    FP=['Read','Read(*)','Read(*.txt)','Read(a.txt)','Read(./a.txt)','Read(src/**)','Read(*.rs)','Edit(*.txt)','Write(*.txt)','Edit(src/**)','Read(//tmp/*/w/a.txt)','Read(/a.txt)','Read(~/a.txt)']
    print('FILEPATTERNS',{i:p for i,p in enumerate(FP)})
    def ft(t):
        name,rel=t; tag=str(N[0]+1)
        with L: pass
        return name,rel
    for name,rel,extra in (('Read','a.txt',{}),('Read','src/b.rs',{}),('Write','n.txt',{'content':'y'}),('Write','src/n.rs',{'content':'y'}),('Edit','a.txt',{'old_string':'x','new_string':'y'})):
        with L: nxt=N[0]+1
        f,e,wn=run((name,{'file_path':f'/tmp/{nxt}/w/{rel}',**extra}),FP); print(f'FILE {name} {rel} fired={sorted(f)} {e[:100]} {wn if wn else ""}',flush=True)
    MP=['mcp__srv__do','mcp__srv','mcp__srv__*','mcp__srv__do(*)','mcp__srv__do(x:1)','mcp__*','mcp__srv__d*','mcp__other','Bash']
    f,e,wn=run(('mcp__srv__do',{'x':'1'}),MP,mcp=True); print('MCPPATTERNS',{i:p for i,p in enumerate(MP)}); print('MCP fired=',sorted(f),e[:200],wn)
    for n,call,pats in (('webfetch',('WebFetch',{'url':'https://example.com/a','prompt':'p'}),['WebFetch','WebFetch(domain:example.com)','WebFetch(domain:other.com)','WebFetch(https://example.com/a)']),('skill',('Skill',{'skill':'dataviz'}),['Skill','Skill(dataviz)','Skill(other)']),('agent',('Agent',{'description':'d','prompt':'p','subagent_type':'general-purpose'}),['Agent','Agent(general-purpose)','Agent(Explore)','Task'])):
        f,e,wn=run(call,pats); print('OTHER',n,{i:p for i,p in enumerate(pats)},'fired=',sorted(f),e[:200],flush=True)
    for ev,call in (('PreToolUse','npm test'),('PostToolUse','echo hi'),('PostToolUseFailure','false'),('PermissionRequest','touch z'),('PermissionDenied','touch z'),('UserPromptSubmit',None),('Stop',None),('SessionStart',None),('SessionEnd',None),('Notification',None),('SubagentStop',None)):
        f,e,wn=run(('Bash',{'command':call}) if call else None,['__none__','Bash(*)','Bash(zzz *)','zzz',''],event=ev); print(f'EVENT {ev:20} fired={sorted(f)} {e[:150]} {wn if wn else ""}',flush=True)
os._exit(0)
