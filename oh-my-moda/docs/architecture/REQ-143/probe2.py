"""frontmatter 布林寫法與 context: fork 背景行為。bwrap 斷網、假 HOME、loopback stub。"""
import json,os,re,subprocess,sys,threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); tag=self.path.split('/')[2]; c=C[tag]; call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            s=json.dumps(b['messages'],ensure_ascii=False); c['reqs'].append(b)
            sub='FORKBODY' in json.dumps(b['messages'][0],ensure_ascii=False)
            if c['call'] and not sub and '"tool_result"' not in s: call=c['call']
        blk={'type':'tool_use','id':'t1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); srv.daemon_threads=True; threading.Thread(target=srv.serve_forever,daemon=True).start()
def go(tag,skills,prompt,call=None,args=()):
    base=f'/tmp/{tag}'; h=base+'/h'; w=base+'/w'; os.makedirs(w); C[tag]={'call':call,'reqs':[]}
    for n,(fm,body) in skills.items():
        os.makedirs(f'{h}/.claude/skills/{n}'); open(f'{h}/.claude/skills/{n}/SKILL.md','w').write(f'---\nname: {n}\ndescription: DESC-{n}\n{fm}\n---\n{body}\n')
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/t/{tag}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    r=subprocess.run([exe,'-p',prompt,'--output-format','stream-json','--verbose','--debug-file',base+'/dbg',*args],cwd=w,env=env,capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL)
    ms=[json.loads(l) for l in r.stdout.splitlines() if l.startswith('{')]
    dbg=open(base+'/dbg',errors='replace').read()
    return ms,C[tag]['reqs'],r,dbg
VALS=['true','True','TRUE','"true"',"'true'",'yes','Yes','YES','"yes"','on','On','1','"1"','false','False','FALSE','"false"','no','No','NO','off','OFF','0','"0"','maybe','y','n','2','','null','~','" true "','[true]','true # c','tRue','yEs']
import time,shlex
def T(*a,env=None): return subprocess.run(['/usr/bin/tmux','-S','/tmp/tm',*a],capture_output=True,text=True,env=env).stdout
i=0
for label,fm,extra in (('未宣告','',{}),('true','background: true',{}),('false','background: false',{}),('no','background: no',{}),('off','background: off',{}),('0','background: 0',{}),('"false"','background: "false"',{}),('maybe','background: maybe',{}),('空值','background:',{}),('yes','background: yes',{}),('未宣告＋DISABLE_BACKGROUND_TASKS=1','',{'CLAUDE_CODE_DISABLE_BACKGROUND_TASKS':'1'})):
    i+=1; tag=f't{i}'; base=f'/tmp/{tag}'; h=base+'/h'; w=base+'/w'; os.makedirs(w); os.makedirs(h+'/.claude/skills/fk'); C[tag]={'call':('Skill',{'skill':'fk'}),'reqs':[]}
    open(h+'/.claude/skills/fk/SKILL.md','w').write(f'---\nname: fk\ndescription: d\ncontext: fork\n{fm}\n---\nFORKBODY\n')
    json.dump({'hasCompletedOnboarding':True,'projects':{w:{'hasTrustDialogAccepted':True}},'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/t/{tag}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0',**extra}
    T('kill-server'); T('new-session','-d','-s','s','-x','200','-y','50','-c',w,shlex.join([exe,'--permission-mode','default','--allowedTools','Skill(fk)']),env=env); time.sleep(4)
    T('send-keys','-t','s','-l','go'); time.sleep(1); T('send-keys','-t','s','Enter'); time.sleep(6)
    res=next((x.get('content') for r in C[tag]['reqs'] for m in r['messages'] if isinstance(m['content'],list) for x in m['content'] if x.get('type')=='tool_result'),None)
    notif=any('<task-notification>' in json.dumps(r['messages']) for r in C[tag]['reqs'])
    print(f'{label!r}: tool_result={str(res)[:220]!r} 之後有 task-notification={notif}',flush=True)
    if res is None: print('\n'.join(l for l in T('capture-pane','-p','-t','s').splitlines() if l.strip())[-900:])
os._exit(0)
