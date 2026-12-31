import sys; sys.path.insert(0,'/tmp/probe'); from lib import *
D=['--dangerously-skip-permissions']
print('managed=',open('/etc/claude-code/managed-settings.json').read())
c=Case('managed'); c.start(D); print('dialog=',any('Yes, I accept' in l for l in c.screen()),'|',short(c,3),'| user settings',c.settings()); c.kill()
r=c.run(['--bg',*D,'hi'],timeout=60); print('--bg rc=',r[0],r[1][:120].replace('\n',' '),r[2][:200])
os._exit(0)
