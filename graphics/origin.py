"""Verify a Git tree with the trusted checkout's recorder keys. Never execute assets."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
NS = 'evani-ai-output-v1'


def statement(path, data):
    return json.dumps({'path': path, 'sha256': hashlib.sha256(data).hexdigest(),
                       'claim': 'AI-generated output'}, sort_keys=True).encode()


def git(*args):
    return subprocess.check_output(['git', *args])


def verify(tree):
    files = {}
    for entry in git('ls-tree', '-rz', tree, '--', 'graphics/library', 'graphics/receipts').split(b'\0'):
        if not entry:
            continue
        meta, path = entry.split(b'\t', 1)
        mode, kind, oid = meta.split()
        if mode != b'100644' or kind != b'blob':
            raise SystemExit('Only regular asset and receipt files are supported')
        files[path.decode()] = oid.decode()
    receipts = {p for p in files if p.startswith('graphics/receipts/')}
    assets = set(files) - receipts
    expected = set()
    with tempfile.TemporaryDirectory() as tmp:
        sig = Path(tmp)/'receipt'
        for path in sorted(assets):
            msg = statement(path, git('cat-file', 'blob', files[path]))
            receipt = 'graphics/receipts/' + hashlib.sha256(msg).hexdigest() + '.sig'
            if receipt not in receipts:
                raise SystemExit('Missing AI origin receipt for '+repr(path))
            expected.add(receipt)
            sig.write_bytes(git('cat-file', 'blob', files[receipt]))
            subprocess.run(['ssh-keygen', '-Y', 'verify', '-f', str(HERE/'recorders'),
                            '-I', 'ai-recorder', '-n', NS, '-s', str(sig)], input=msg, check=True)
    if expected != receipts:
        raise SystemExit('Unmatched receipt or invalid collection layout')
    print('Verified AI recorder receipts:', len(assets))


if __name__ == '__main__':
    verify(sys.argv[1] if len(sys.argv)>1 else 'HEAD')
