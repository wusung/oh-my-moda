"""SA-444：標記變數的子行程範圍、env 覆寫、hook 回應內提示行。"""
import json,os,sys,subprocess,threading,time,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; BODIES={}
def H(n): return f'<claude-code-hint v="1" type="plugin" value="{n}@claude-plugins-official" />'
HK={ 'sessctx':{'hookSpecificOutput':{'hookEventName':'SessionStart','additionalContext':'K1\n'+H('sess-ctx')+'\nK1end'}},
 'ups':{'hookSpecificOutput':{'hookEventName':'UserPromptSubmit','additionalContext':'K2\n'+H('ups-ctx')+'\nK2end'}},
 'post':{'hookSpecificOutput':{'hookEventName':'PostToolUse','additionalContext':'K3\n'+H('post-ctx')+'\nK3end','updatedToolOutput':{'stdout':'K4\n'+H('post-upd')+'\nK4end','stderr':'','interrupted':False,'isImage':False}}},
 'deny':{'hookSpecificOutput':{'hookEventName':'PreToolUse','permissionDecision':'deny','permissionDecisionReason':'K5\n'+H('pre-deny')+'\nK5end'}}}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        raw=self.rfile.read(int(self.headers['content-length']))
        if self.path.startswith('/hk/'):
            x=json.dumps(HK[self.path[4:]]).encode(); self.send_response(200); self.send_header('content-type','application/json'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x); return
        b=json.loads(raw); call=None; k=self.path.split('/')[1]
        if 'count_tokens' not in self.path and b.get('tools'):
            BODIES.setdefault(k,[]).append(json.dumps(b['messages'],ensure_ascii=False))
            n=sum(1 for m in b['messages'] if isinstance(m['content'],list) for c in m['content'] if c.get('type')=='tool_result')
            names=[t['name'] for t in b['tools']]
            seq=[('Bash',{'command':'echo "bash CC=${CLAUDECODE-unset} CHILD=${CLAUDE_CODE_CHILD_SESSION-unset}" >> "$PROBE_LOG"; echo Q1'})]
            m=[x for x in names if x.startswith('mcp__')]
            if m: seq.append((m[0],{}))
            if n<len(seq): call=seq[n]
        blk={'type':'tool_use','id':f'toolu_{len(BODIES.get(k,[]))}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
MARK='echo "{} CC=${{CLAUDECODE-unset}} CHILD=${{CLAUDE_CODE_CHILD_SESSION-unset}}" >> "$PROBE_LOG"'
MCP='''import sys,json,os
open(os.environ['PROBE_LOG'],'a').write('mcp CC=%s CHILD=%s\\n'%(os.environ.get('CLAUDECODE','unset'),os.environ.get('CLAUDE_CODE_CHILD_SESSION','unset')))
for l in sys.stdin:
    m=json.loads(l)
    if 'id' not in m: continue
    r={'protocolVersion':'2025-06-18','capabilities':{'tools':{}},'serverInfo':{'name':'p','version':'1'}} if m['method']=='initialize' else {'tools':[{'name':'t','description':'t','inputSchema':{'type':'object','properties':{}}}]} if m['method']=='tools/list' else {'content':[{'type':'text','text':'ok'}]}
    print(json.dumps({'jsonrpc':'2.0','id':m['id'],'result':r}),flush=True)
'''
def setup(k,uenv=None):
    d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; b=d+'/bin'
    for p in (h+'/.claude/skills/mk',w,b): os.makedirs(p)
    open(d+'/mcp.py','w').write(MCP)
    open(b+'/git','w').write('#!/bin/sh\n'+MARK.format('git')+'\nexec /usr/bin/git "$@"\n'); os.chmod(b+'/git',0o755)
    subprocess.run(['/usr/bin/git','init','-q',w],env={'HOME':h})
    open(h+'/.claude/skills/mk/SKILL.md','w').write('---\nname: mk\ndescription: mk\nallowed-tools: Bash(echo:*)\n---\nX !`'+MARK.format('skill-inline')+'` Y\n')
    def hk(t): return [{'matcher':'','hooks':[{'type':'command','command':MARK.format(t)}]}]
    st={'hooks':{e:hk('hook-'+e) for e in ('SessionStart','UserPromptSubmit','PreToolUse','Stop')},'statusLine':{'type':'command','command':MARK.format('statusline')+'; echo SL'},'permissions':{'allow':['Bash','mcp__p__t']}}
    if uenv: st['env']=uenv
    json.dump(st,open(h+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'mcpServers':{'p':{'command':'/usr/bin/python3','args':['-I',d+'/mcp.py'],'env':{'PROBE_LOG':d+'/log'}}},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':b+':/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0','PROBE_LOG':d+'/log'}
    return d,h,w,env
ZERO={'CLAUDECODE':'0','CLAUDE_CODE_CHILD_SESSION':'0'}
OUT={}
def tui(k,uenv=None,flag=None,launch=None):
    d,h,w,env=setup(k,uenv); env.update(launch or {})
    def tm(*a): return subprocess.run(['/usr/bin/tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
    args=[exe]+(['--settings',"'"+json.dumps({'env':flag})+"'"] if flag else [])
    tm('new-session','-d','-x','150','-y','45','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+args)+'; sleep 200')
    time.sleep(10)
    for text in ('hello','/mk','! '+MARK.format('bang')):
        if text.startswith('! '): tm('send-keys','-l','!'); time.sleep(0.5); tm('send-keys','-l',text[2:])
        else: tm('send-keys','-l',text)
        time.sleep(1.5); tm('send-keys','Enter'); time.sleep(8)
    log=open(d+'/log').read().splitlines() if os.path.exists(d+'/log') else []
    OUT[k]=sorted(set(log)); tm('kill-server')
ts=[threading.Thread(target=tui,args=(k,),kwargs=kw) for k,kw in (('base',{}),('userenv',{'uenv':ZERO}),('flagenv',{'flag':ZERO}),('launchenv',{'launch':ZERO}))]
for t in ts: t.start(); time.sleep(0.5)
for t in ts: t.join()
for k in ('base','userenv','flagenv','launchenv'): print('##',k,*OUT.get(k,['(無)']),sep='\n   ',flush=True)
# hook 回應內的提示行
def hooked(k,hooks):
    d,h,w,env=setup(k)
    json.dump({'hooks':hooks,'permissions':{'allow':['Bash','mcp__p__t']}},open(h+'/.claude/settings.json','w'))
    r=subprocess.run([exe,'-p','hello','--output-format','stream-json','--verbose'],cwd=w,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=60)
    body='\n'.join(BODIES.get(k,[]))
    open(d+'/out','w').write(r.stdout)
    markers=sorted(set(re.findall(r'K\d(?!end)',body)))
    print('##',k,'模型收到區塊',markers,'請求內仍有提示行的來源',sorted(set(re.findall(r'value=\\*"([a-z0-9-]+)@',body))),'stream-json 內',sorted(set(re.findall(r'value=\\*"([a-z0-9-]+)@',r.stdout))),flush=True)
def http(n): return [{'hooks':[{'type':'http','url':f'http://127.0.0.1:{srv.server_port}/hk/{n}'}]}]
def cmd(n):
    p=f'/tmp/hk-{n}.json'; json.dump(HK[n],open(p,'w')); return [{'hooks':[{'type':'command','command':'cat '+p}]}]
for kind,f in (('http',http),('cmd-json',cmd)):
    hooked(kind+'-ctx',{'SessionStart':f('sessctx'),'UserPromptSubmit':f('ups'),'PostToolUse':f('post')})
    hooked(kind+'-deny',{'PreToolUse':f('deny')})
def sh(c): return [{'hooks':[{'type':'command','command':c}]}]
open('/tmp/plain.txt','w').write('K6\n'+H('plain-stdout')+'\nK6end\n'); open('/tmp/err.txt','w').write('K7\n'+H('exit2-stderr')+'\nK7end\n')
hooked('cmd-plain',{'UserPromptSubmit':sh('cat /tmp/plain.txt')})
hooked('cmd-exit2',{'PreToolUse':sh('cat /tmp/err.txt >&2; exit 2')})
os._exit(0)
