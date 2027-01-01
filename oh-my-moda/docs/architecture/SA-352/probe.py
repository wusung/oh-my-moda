import json,os,shlex,subprocess,sys,threading,time,re,shutil,glob
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        if 'count_tokens' not in self.path: C.setdefault('reqs',[]).append(b)
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ok'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
H,W='/tmp/h','/tmp/w'
def setup(mode='n',server='s',settings=None,plugin=False,agent=False):
    for d in (H,W,'/tmp/pl'): shutil.rmtree(d,ignore_errors=True)
    os.makedirs(H+'/.claude'); os.makedirs(W+'/.claude/agents'); open(W+'/a.txt','w').write('ATFILE-CONTENT\n')
    st=settings or {}; st.setdefault('hooks',{})['UserPromptSubmit']=[{'hooks':[{'type':'command','command':'cat >>/tmp/w/ups.log; echo >>/tmp/w/ups.log'}]}]
    st['hooks']['UserPromptExpansion']=[{'hooks':[{'type':'command','command':'cat >>/tmp/w/upe.log; echo >>/tmp/w/upe.log'}]}]
    json.dump(st,open(H+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'theme':'dark','customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]],'rejected':[]},'projects':{W:{'hasTrustDialogAccepted':True}}},open(H+'/.claude.json','w'))
    cfg={'mcpServers':{server:{'command':'/usr/bin/python3','args':['-I','-u','/tmp/fx.py',mode,'/tmp/w/mcp.log']}}}
    if plugin:
        os.makedirs('/tmp/pl/.claude-plugin'); json.dump({'name':'plg','version':'1.0.0'},open('/tmp/pl/.claude-plugin/plugin.json','w')); json.dump(cfg,open('/tmp/pl/.mcp.json','w'))
    json.dump(cfg,open(H+'/mcp.json','w'))
    if agent: open(W+'/.claude/agents/ag.md','w').write('---\nname: ag\ndescription: d\ninitialPrompt: /mcp__s__p IP\n---\nsys\n')
ENV=lambda extra:{'HOME':H,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false',**extra}
def read(p): return open(p).read() if os.path.exists(p) else ''
def user_blocks():
    for b in C.get('reqs',[]):
        if any('tools' in b for _ in [0]) :
            out=[]
            for m in b['messages']:
                c=m['content']; c=[{'type':'text','text':c}] if isinstance(c,str) else c
                for x in c:
                    t=x.get('text') if x.get('type')=='text' else '['+x.get('type')+']'
                    if t and not t.startswith('<system-reminder>\nAs you answer') and not t.startswith('The following') and len([1 for k in ('claudeMd','# Environment') if k in t])==0: out.append((m['role'],t))
            return out
    return []
def run(tag,prompt,args=(),mode='n',server='s',plugin=False,extra={},show=True,cfg=True,**kw):
    setup(mode,server,plugin=plugin,**kw); C.clear()
    a=[exe,'-p',prompt,*args]+(['--plugin-dir','/tmp/pl'] if plugin else ['--mcp-config',H+'/mcp.json','--strict-mcp-config'] if cfg else [])
    r=subprocess.run(a,cwd=W,env=ENV(extra),capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    gets=[json.loads(l)['params'] for l in read(W+'/mcp.log').split('\n') if 'prompts/get' in l]
    ups=[json.loads(l).get('prompt') for l in read(W+'/ups.log').split('\n') if l.strip()]
    upe=[{k:v for k,v in json.loads(l).items() if k in('command_name','command_args','command_source','expansion_type','prompt')} for l in read(W+'/upe.log').split('\n') if l.strip()]
    print(f"## {tag}: {prompt!r} {list(args)} rc={r.returncode} reqs={len(C.get('reqs',[]))} get={json.dumps(gets,ensure_ascii=False)[:160]} pwn={os.path.exists('/tmp/pwn')}\n   out={r.stdout[:300]!r} err={r.stderr[:240]!r}\n   UPS={ups} UPE={upe}",flush=True)
    if show:
        for role,t in user_blocks()[-6:]: print(f'   MSG {role}: len={len(t)} {t[:500]!r}',flush=True)
def tui(tag,keys,mode='n',args=(),extra={},**kw):
    setup(mode,**kw); C.clear(); env=ENV(extra)
    def tm(*a): return subprocess.run(['tmux','-u','-S','/tmp/t.sock','-f','/dev/null',*a],env=env,capture_output=True,text=True).stdout
    a=[exe,*args,'--mcp-config',H+'/mcp.json','--strict-mcp-config']
    tm('new-session','-d','-x','150','-y','45','-c',W,shlex.join(['env','-i',*[f'{k}={v}' for k,v in env.items()],*a]))
    time.sleep(0.8 if mode=='slow' else 6)
    print(f'## TUI {tag} {keys!r}')
    for k in keys:
        if k.startswith('='): tm('send-keys','-l',k[1:])
        elif k=='SNAP': print('\n'.join('   |'+l.rstrip()[:140] for l in tm('capture-pane','-p').split('\n') if l.strip()),flush=True); continue
        elif k.startswith('W'): time.sleep(int(k[1:])); continue
        else: tm('send-keys',k)
        time.sleep(1.5)
    print('   reqs',len(C.get('reqs',[])),'mcpget',read(W+'/mcp.log').count('prompts/get'))
    for b in C.get('reqs',[]): print('     req tools=%d last=%r'%(len(b.get('tools',[])),json.dumps(b['messages'],ensure_ascii=False)[-700:] if not b.get('tools') else [x.get('text','')[:200] for m in b['messages'] if m['role']=='user' for x in (m['content'] if isinstance(m['content'],list) else [{'text':m['content']}])][-3:]))
    tm('kill-server')
exec(open('/tmp/cases.py').read())
os._exit(0)
