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
        if 'count_tokens' not in self.path and b.get('tools'):
            m=json.dumps(b['messages'])
            if 'first' not in C:
                C['first']=[l for t in [x.get('text','') for mm in b['messages'] if isinstance(mm['content'],list) for x in mm['content']]+[json.dumps(b.get('system'))] for l in t.split('\n') if l.startswith('- ') and 'MARK' in l]
                C['msg']=m
            if C['skill'] and 'tool_result' not in m: call={'skill':C['skill']}
            elif C['skill']: C['after']=m
        blk={'type':'tool_use','id':'t1','name':'Skill','input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call)} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
os.makedirs('/tmp/h'); os.makedirs('/tmp/w')
def plug(d,name,mark):
    os.makedirs(f'{d}/.claude-plugin'); os.makedirs(f'{d}/skills/dup')
    json.dump({'name':name,'version':'1.0.0'},open(f'{d}/.claude-plugin/plugin.json','w'))
    open(f'{d}/skills/dup/SKILL.md','w').write(f'---\nname: dup\ndescription: MARK-{mark}\n---\nBODY-{mark}\n')
plug('/tmp/mk/p1','alpha','A'); plug('/tmp/mk/p2','beta','B')
os.makedirs('/tmp/mk/.claude-plugin'); json.dump({'name':'mk','owner':{'name':'x'},'plugins':[{'name':'alpha','source':'./p1'},{'name':'beta','source':'./p2'}]},open('/tmp/mk/.claude-plugin/marketplace.json','w'))
for c in (['plugin','install','/tmp/mk/p1'],['plugin','install','/tmp/mk/p2'],['plugin','list']):
    r=subprocess.run([exe,*c],cwd='/tmp/w',env={'HOME':'/tmp/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8'},capture_output=True,text=True,timeout=40,stdin=subprocess.DEVNULL); print('SETUP',c,r.returncode,(r.stdout+r.stderr)[-200:])
def run(prompt,skill=None,order=('/tmp/p1','/tmp/p2')):
    C.clear(); C['skill']=skill
    env={'HOME':'/tmp/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','OMMD_BASE_URL':f'http://127.0.0.1:{srv.server_port}','OMMD_API_KEY':'sk-fake-000000000000','OMMD_MODEL':'claude-sonnet-4-5','CLAUDE_CODE_MAX_RETRIES':'1'}
    a=[exe,'-p',prompt,'--permission-mode','bypassPermissions']
    r=subprocess.run(a,cwd='/tmp/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    body=C.get('after') or C.get('msg') or ''
    if prompt=='go' and not skill: print('LIST', sorted(set(__import__('re').findall(r'- [a-z:]*dup[^\\\\\\n"]*',C.get('msg','')+json.dumps(C.get('first'))))))
    print(f"prompt={prompt!r} skill={skill} order={[o[-2:] for o in order]} listing={C.get('first')} BODY-A={'BODY-A' in body} BODY-B={'BODY-B' in body} rc={r.returncode} out={r.stdout[:120]!r} err={r.stderr[:160]!r}",flush=True)
    if skill: print('   result', [s[:200] for s in (C.get('after') or '').split('"tool_result"')[1:2]])
run('go')
for s in ('alpha:dup','beta:dup','dup'): run('go',s)
for p in ('/alpha:dup','/beta:dup','/dup'): run(p)
os._exit(0)
