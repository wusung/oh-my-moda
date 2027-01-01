"""D-396：兩個外掛有同名技能。"""
import json,os,subprocess,sys,threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        call=None
        if 'count_tokens' not in self.path:
            m=json.dumps(b['messages']); C.setdefault('reqs',[]).append(json.dumps(b.get('system'))+m)
            first=json.dumps(b['messages'][0]); child='AGENTSYS' in json.dumps(b.get('system'))
            if C.get('sub') and not child and b.get('tools') and 'tool_result' not in m: call={'description':'d','prompt':'CHILD','subagent_type':'ag'}; name='Agent'
        if 'count_tokens' not in self.path and b.get('tools') and not C.get('sub'):
            if 'first' not in C:
                C['first']=[l for t in [x.get('text','') for mm in b['messages'] if isinstance(mm['content'],list) for x in mm['content']]+[json.dumps(b.get('system'))] for l in t.split('\n') if l.startswith('- ') and 'MARK' in l]
                C['msg']=m
            if C['skill'] and 'tool_result' not in m: call={'skill':C['skill']}
            elif C['skill']: C['after']=m
        blk={'type':'tool_use','id':'t1','name':'Agent' if C.get('sub') else 'Skill','input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call)} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
os.makedirs('/tmp/h'); os.makedirs('/tmp/w')
import shutil
def setup(fmA='',fmB='',user=False,agent=False,hook=False):
    for d in ('/tmp/p1','/tmp/p2','/tmp/h','/tmp/w'): shutil.rmtree(d,ignore_errors=True)
    os.makedirs('/tmp/h/.claude'); os.makedirs('/tmp/w/.claude/agents')
    for d,name,mark,fm in (('/tmp/p1','alpha','A',fmA),('/tmp/p2','beta','B',fmB)):
        os.makedirs(f'{d}/.claude-plugin'); os.makedirs(f'{d}/skills/dup')
        json.dump({'name':name,'version':'1.0.0'},open(f'{d}/.claude-plugin/plugin.json','w'))
        open(f'{d}/skills/dup/SKILL.md','w').write(f'---\nname: dup\ndescription: MARK-{mark}\n{fm}---\nBODY-{mark}\n')
    open('/tmp/w/.claude/agents/ag.md','w').write('---\nname: ag\ndescription: d\nskills: [dup]\n---\nAGENTSYS\n')
    if user: os.makedirs('/tmp/h/.claude/skills/dup'); open('/tmp/h/.claude/skills/dup/SKILL.md','w').write('---\nname: dup\ndescription: MARK-U\n---\nBODY-U\n')
    if hook: json.dump({'hooks':{'PreToolUse':[{'matcher':'Skill','hooks':[{'type':'command','command':'cat >>/tmp/w/hook.log'}]}]}},open('/tmp/h/.claude/settings.json','w'))
def run(tag,prompt,skill=None,order=('/tmp/p1','/tmp/p2'),sub=False,extra=(),**kw):
    setup(**kw); C.clear(); C.update(skill=skill,sub=sub,reqs=[])
    env={'HOME':'/tmp/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    a=[exe,'-p',prompt,*extra]
    for o in order: a+=['--plugin-dir',o]
    r=subprocess.run(a,cwd='/tmp/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    al=''.join(C['reqs']); import re
    res=re.findall(r'(?:tool_use_error>|Launching skill: )[^<"]{0,200}',al)
    body=sorted(set(re.findall(r'BODY-[ABU]',al)))
    child=[sorted(set(re.findall(r'BODY-[ABU]',x))) for x in C['reqs'] if 'AGENTSYS' in x][:1]
    h=open('/tmp/w/hook.log').read() if os.path.exists('/tmp/w/hook.log') else ''
    print(f"{tag:24} body={body} child={child} res={res[:1]} hook_skill={re.findall(r'\"tool_input\":\{[^}]*\}',h)[:1]} rc={r.returncode} out={r.stdout.strip()[:160]!r} err={r.stderr.strip()[:200]!r}",flush=True)
R=('/tmp/p2','/tmp/p1'); A=('--permission-mode','bypassPermissions')
run('tool-bare-rev','go','dup',order=R,extra=A)
run('tool-bare-dmi-first','go','dup',extra=A,fmA='disable-model-invocation: true\n')
run('tool-bare-dmi-second','go','dup',extra=A,fmB='disable-model-invocation: true\n')
run('subagent-bare','GOMAIN',sub=True,extra=A)
run('typed-user-mix','/dup',extra=A,user=True)
run('tool-user-mix','go','dup',extra=A,user=True)
run('typed-first-noninv','/dup',extra=A,fmA='user-invocable: false\n')
run('typed-second-noninv','/dup',extra=A,fmB='user-invocable: false\n')
run('typed-deny-bare','/dup',extra=('--disallowedTools','Skill(dup)'))
run('typed-deny-full','/alpha:dup',extra=('--disallowedTools','Skill(alpha:dup)'))
run('tool-deny-ctl','go','alpha:dup',extra=('--disallowedTools','Skill(dup)'))
run('hook-full','go','alpha:dup',extra=A,hook=True)
run('hook-bare-unique','go','dup',order=('/tmp/p1',),extra=A,hook=True)
run('bare-typed-full','/beta:dup',extra=('--bare',))
run('bare-typed-bare','/dup',extra=('--bare',))
os._exit(0)
