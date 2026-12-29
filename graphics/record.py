"""Local recorder for a literal Codex heredoc. Keep session logs and keys private."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from origin import HERE, NS, statement

def witnessed(log, data):
    with log.open() as stream:
        for line in stream:
            event = json.loads(line)
            p = event.get('payload', {})
            if event.get('type') != 'response_item' or p.get('type') != 'custom_tool_call' or p.get('name') != 'exec':
                continue
            text = p.get('input', '')
            for section in text.split("<<'ASSET'\n")[1:]:
                body, marker, _ = section.partition('\nASSET\n')
                if marker and (body+'\n').encode() == data:
                    return True
    return False


def record(asset, log, key):
    path = asset.resolve().relative_to(HERE.parent).as_posix()
    if not path.startswith('graphics/library/') or not asset.is_file() or asset.is_symlink():
        raise SystemExit('Expected a library file')
    data = asset.read_bytes()
    if not data.strip() or not witnessed(log, data):
        raise SystemExit('No exact output in this recorder session')
    msg = statement(path, data)
    sig = subprocess.check_output(['ssh-keygen','-Y','sign','-f',str(key),'-n',NS],input=msg)
    (HERE/'receipts').mkdir(exist_ok=True)
    (HERE/'receipts'/(hashlib.sha256(msg).hexdigest()+'.sig')).write_bytes(sig)


if __name__ == '__main__':
    record(*(Path(x) for x in sys.argv[1:]))
