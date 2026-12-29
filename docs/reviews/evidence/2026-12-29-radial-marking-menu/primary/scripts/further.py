from review import *
def follow():
    f="desktop/src/workspace/tests/selection.rs"
    original=(w/f).read_text()
    src,target=specimen("follow",{f:[(original,original+"\n"+(d/"follow.rs").read_text())]})
    g.cargo(d,"follow-tests",src,target,["test","--locked","--offline","review_","--","--nocapture","--test-threads=1"],expect=(0,101))
    print((d/"follow-tests.log").read_text()[-1200:])
if __name__=="__main__":
    try:follow()
    finally:receipt()
