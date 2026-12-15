"""Add supplemental tests to the disposable, test-only adapter package."""
from pathlib import Path
import sys
src = Path(sys.argv[1]).resolve()/'desktop/src/workspace.rs'
assert not src.is_relative_to(Path.cwd())
content=src.read_text()
assert 'fn grade_h_first()' in content and 'fn grade_h_repeat_navigation' not in content
index=content.index('fn h_labels(')
src.write_text(content[:index]+Path(__file__).with_name('target.rs').read_text()+'\n'+content[index:])
