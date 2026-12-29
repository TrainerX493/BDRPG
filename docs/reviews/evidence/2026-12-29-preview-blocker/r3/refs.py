from subprocess import check_output
import pathlib,shutil
def get(*args):return check_output(['git',*args]).decode().strip()
base='62f981871d05b71fc0e14fcea9c1c05e1dc4a4b9'
head='cd58a29adb26d87c3d38e7f21173d848a4ebdafc'
trial='2bc12b35bda9fa6c8ab86c7361e5dc35c0f89ed2'
tree='9094077d29d649c4bb120a34dac8e6d2348afd44'
refs=get('ls-remote','origin','refs/heads/master','refs/pull/392/head','refs/pull/392/merge')
print(refs)
actual=dict(row.split()[::-1] for row in refs.splitlines())
assert actual['refs/heads/master']==base and actual['refs/pull/392/head']==head
assert actual.get('refs/pull/392/merge',trial)==trial
assert get('show','-s','--format=%H %T %P','HEAD').split()==[trial,tree,base,head]
assert get('rev-parse',head+'^{tree}')==tree and not get('status','--porcelain')
print(trial,tree,base,head,'clean',shutil.disk_usage('.').free)
