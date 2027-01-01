"""SA-140/144/145：engines、optionalDependencies、validate Runs。"""
import json,os,shutil,subprocess,sys,threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        if 'count_tokens' not in self.path: C['n']+=1; C['seen']|='MARK-SK' in json.dumps(b)
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ok'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
env={'HOME':'/tmp/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
def cc(*a):
    r=subprocess.run([exe,*a],cwd='/tmp/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    return r.returncode,' | '.join(l for l in (r.stdout+r.stderr).split('\n') if l.strip())
def fresh():
    for d in ('/tmp/h','/tmp/w','/tmp/mk'): shutil.rmtree(d,ignore_errors=True)
    os.makedirs('/tmp/h'); os.makedirs('/tmp/w')
def plug(d,name,extra):
    os.makedirs(d+'/.claude-plugin'); os.makedirs(d+'/skills/sk')
    json.dump({'name':name,'version':'1.0.0','description':'d','author':{'name':'a'},**extra},open(d+'/.claude-plugin/plugin.json','w'))
    open(d+'/skills/sk/SKILL.md','w').write('---\nname: sk\ndescription: MARK-SK\n---\nx\n')
def mk(plugins):
    os.makedirs('/tmp/mk/.claude-plugin')
    json.dump({'name':'mk','owner':{'name':'o'},'plugins':[{'name':n,'source':'./'+n} for n in plugins]},open('/tmp/mk/.claude-plugin/marketplace.json','w'))
    for n,x in plugins.items(): plug('/tmp/mk/'+n,n,x)
import glob
def git(d,*a): subprocess.run(['/usr/bin/git','-C',d,'-c','user.name=t','-c','user.email=t@t','-c','init.defaultBranch=main',*a],check=True,capture_output=True,env=env)
def repo(n,x,ver='1.0.0'):
    d=f'/tmp/mk/repos/{n}'; shutil.rmtree(d,ignore_errors=True); plug(d,n,x)
    j=json.load(open(d+'/.claude-plugin/plugin.json')); j['version']=ver; json.dump(j,open(d+'/.claude-plugin/plugin.json','w'))
    git(d,'init','-q'); git(d,'add','.'); git(d,'commit','-qm','x')
def mkg(plugins):
    fresh(); os.makedirs('/tmp/mk/.claude-plugin'); 
    for n,x in plugins.items(): repo(n,x)
    json.dump({'name':'mk','owner':{'name':'o'},'plugins':[{'name':n,'source':{'source':'url','url':f'file:///tmp/mk/repos/{n}'}} for n in plugins]},open('/tmp/mk/.claude-plugin/marketplace.json','w'))
    cc('plugin','marketplace','add','/tmp/mk')
def load():
    C.update(n=0,seen=False); r=cc('-p','go'); return f"rc={r[0]} reqs={C['n']} skill_loaded={C['seen']} {r[1][:250]}"
for v in ['>=2.1.0','>=99.0.0','garbage','>=2.1.359-0','>=2.1.358-beta']:
    mkg({'p':{'engines':{'claude-code':v}}}); r=cc('plugin','install','p@mk'); print(f'## git install {v!r}',r[0],r[1][:400]); print('  list',cc('plugin','list')[1].split('Built-in')[0][:400]); print('  load',load())
mkg({'p':{}}); cc('plugin','install','p@mk'); repo('p',{'engines':{'claude-code':'>=99.0.0'}},'2.0.0'); r=cc('plugin','update','p@mk'); print('## git update 不相容',r[0],r[1][:500]); print('  list',cc('plugin','list')[1].split('Built-in')[0][:400]); print('  load',load())
mkg({'p':{}}); cc('plugin','install','p@mk')
for f in glob.glob('/tmp/h/.claude/plugins/cache/**/plugin.json',recursive=True): d=json.load(open(f)); d['engines']={'claude-code':'>=99.0.0'}; json.dump(d,open(f,'w'))
print('## git 已安裝改超範圍',load()); print('  list',cc('plugin','list')[1].split('Built-in')[0][:500])
mkg({'p':{'engines':{'claude-code':'>=99.0.0'}}}); C.update(n=0,seen=False); r=cc('-p','go','--plugin-dir','/tmp/mk/repos/p'); print('## plugin-dir 超範圍',r[0],C['seen'],r[1][:250])
mkg({'p':{'optionalDependencies':['q']},'q':{'engines':{'claude-code':'>=99.0.0'}}}); r=cc('plugin','install','p@mk'); print('## git opt 不相容',r[0],r[1][:500]); print('  list',cc('plugin','list')[1].split('Built-in')[0][:600])
mkg({'p':{'optionalDependencies':['q']},'q':{'optionalDependencies':['r']},'r':{}}); r=cc('plugin','install','p@mk'); print('## opt 遞移',r[0],r[1][:400])
mkg({'p':{'dependencies':['q']},'q':{'engines':{'claude-code':'>=99.0.0'}}}); r=cc('plugin','install','p@mk'); print('## 必要相依不相容',r[0],r[1][:500]); print('  list',cc('plugin','list')[1].split('Built-in')[0][:400])
os._exit(0)
