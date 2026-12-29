from review import *
trial=g.CACHE/'worktrees/review-i329-e36f118e-trial'
base=g.CACHE/'worktrees/review-i329-e36f118e-before'
def binary(src):
    return src/'desktop/target/release/bdrpg-editor'
def record(label,src,rev):
    assert s.check_output(['git','rev-parse','HEAD'],cwd=src,text=True).strip()==rev
    assert not s.check_output(['git','status','--porcelain'],cwd=src)
    digest=sha(binary(src))
    g.log(o,f'{label} {rev} clean binary {digest} {binary(src)}')
    (o/(label+'.sha256')).write_text(digest+'  '+str(binary(src))+'\n')
    return digest
def worktree(label,path,rev):
    g.execute(o,label,['git','worktree','add','--detach',str(path),rev],w,g.env())
    assert not (path/'desktop/target').exists()
    assert not s.check_output(['git','status','--porcelain'],cwd=path)
    assert s.check_output(['git','rev-parse','HEAD'],cwd=path,text=True).strip()==rev
def verify_hashes(label):
    data=json.loads((o/'native-scaffold/settings.json').read_text())
    for role,path,rev in [('trial',trial,t),('base',base,b)]:
        assert data['binary_sha256'][role]==record(label+'-'+role,path,rev)
    assert sha(o/'native-scaffold/fixture/project.json')=='7c99eb4f9f19331051567d5ae7ae3373aee9d92d22349aa31b1eb4a2c3608775'
    refs(label+'-refs')
if __name__=='__main__':
    refs('release-start')
    worktree('trial-worktree',trial,t)
    g.release(o,'trial-release',trial)
    digest=record('trial-build',trial,t)
    g.verify_desktop(o,'verify-desktop',trial)
    assert digest==record('trial-verified',trial,t)
    refs('before-base')
    worktree('base-worktree',base,b)
    target=base/'desktop/target'
    target.mkdir()
    clone('base-seed',trial/'desktop/target/release',target/'release')
    g.execute(o,'base-clean',['rustup','run',g.PIN,'cargo','clean','--locked','--offline','--release','-p','bdrpg-editor'],base/'desktop',g.env(),guard=True,check_slot=True)
    g.release(o,'base-release',base)
    assert 'Compiling bdrpg-editor' in (o/'base-release.log').read_text()
    old=record('base-build',base,b)
    cfg=o/'native-scaffold'
    settings=json.loads((cfg/'settings.example.json').read_text())
    settings['binary_sha256']={'trial':digest,'base':old}
    (cfg/'settings.json').write_text(json.dumps(settings,indent=2))
    verify_hashes('before-native')
