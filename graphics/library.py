"""Search the shared graphics collection and optional machine-local references."""
import argparse
import gzip
import json
import os
from pathlib import Path
import shutil
import tempfile

ROOT = Path(__file__).resolve().parents[1]
LOCAL = ROOT / '.evani/graphics'
LIB = ROOT / 'graphics/library'
SKIP = set('node_modules target dist dist-single build builds binaries venv vendor third_party third-party backups cache deriveddatacache intermediate saved coverage pods __pycache__'.split())
KINDS = {
    'model': 'glb gltf obj mtl fbx blend usd usdz usdc usda dae stl ply vox abc mesh bin drc',
    'image': 'png jpg jpeg webp svg gif bmp tga tif tiff psd avif hdr exr ktx ktx2 dds basis heic ico ora aseprite',
    'shader': 'wgsl usf ush hlsl glsl frag vert metal shader gdshader gdshaderinc compute cginc spv',
    'scene': 'tscn scn tres res uasset umap unity prefab asset mat anim atlas tilemap tmj tmx tsx vdb',
    'type': 'ttf otf woff woff2',
    'motion': 'webm mp4 mov m4v bvh',
    'source-candidate': 'js jsx mjs cjs ts tsx rs py gd cpp cc c h hpp cs swift java kt lua html css json ron toml yaml yml xml scss vue svelte rpy ino',
}
EXT = {x: k for k, xs in KINDS.items() for x in xs.split()}


def files(root, errors, shared=False):
    for base, dirs, names in os.walk(root, onerror=lambda e: errors.append(str(e))):
        dirs[:] = sorted(d for d in dirs if not d.startswith('.') and
                         d.lower() not in SKIP and not (Path(base)/d).is_symlink())
        for name in sorted(names):
            p = Path(base)/name
            kind = EXT.get(p.suffix.lower()[1:])
            if not name.startswith('.') and (shared or kind) and not p.is_symlink():
                yield kind or 'other', p.relative_to(root).as_posix()


def refresh():
    LOCAL.mkdir(parents=True, exist_ok=True)
    errors = []
    roots = json.loads((LOCAL/'roots.json').read_text())
    with tempfile.TemporaryDirectory(dir=LOCAL) as tmp:
        out = Path(tmp)/'index.gz'
        with gzip.open(out, 'wt', encoding='utf8') as f:
            for label, path in roots.items():
                root = Path(path).expanduser().resolve()
                count = 0
                for kind, rel in files(root, errors):
                    f.write(json.dumps([label, kind, str(root/rel)])+'\n')
                    count += 1
                print(label, count)
        if errors:
            raise SystemExit('\n'.join(errors))
        out.replace(LOCAL/'index.gz')


def entries(public):
    errors = []
    tags = {'surfaces/field.mjs': 'road asphalt grass ocean water brick building soil terrain'}
    if (LIB/'kits/index.json').exists():
        for a in json.loads((LIB/'kits/index.json').read_text())['assets']:
            tags['kits/'+a['file']] = ' '.join([a['words'], *a['genres']])
    for kind, path in files(LIB, errors, True):
        yield ['shared', kind, 'graphics/library/'+path, tags.get(path, '')]
    for pattern in ('crates/evani-material-*', 'crates/evani-procedural*', 'assets', 'looks'):
        for root in sorted(ROOT.glob(pattern)):
            for kind, path in files(root, errors):
                yield ['engine reference', kind, str(root.relative_to(ROOT)/path)]
    if errors:
        raise SystemExit('\n'.join(errors))
    for name, key in [('procedural/library','categories'), ('assets/assets','assets'),
                      ('materials/materials','rows'), ('materials/recipes','recipes')]:
        path = 'catalog/'+name+'.json'
        rows = json.loads((ROOT/path).read_text())[key]
        if key == 'categories':
            rows = (a for cat in rows for a in cat['assets'])
        for row in rows:
            if isinstance(row, str):
                row = {'id': row}
            yield [path, *[str(row[k]) for k in ('id','name','status','search_words') if k in row]]
    if public:
        return
    for collection in sorted(LOCAL.glob('*')):
        if collection.is_dir() and not collection.is_symlink() and not collection.name.startswith('tmp'):
            for kind, path in files(collection, errors, True):
                yield ['local collection', kind, str(collection/path)]
    if (LOCAL/'github.gz').exists():
        with gzip.open(LOCAL/'github.gz', 'rt', encoding='utf8') as f:
            for line in f:
                yield ['github reference', *json.loads(line)]
    if (LOCAL/'index.gz').exists():
        with gzip.open(LOCAL/'index.gz','rt',encoding='utf8') as f:
            for line in f:
                yield ['local', *json.loads(line)]


def add(source, destination):
    src = Path(source)
    rel = Path(destination)
    if (rel.is_absolute() or rel.anchor or len(rel.parts)<2 or
            any(part.startswith('.') or part.lower() in SKIP for part in rel.parts)
            or src.is_symlink() or not src.is_file()):
        raise SystemExit('Use a regular file and collection/filename')
    dst = LIB/rel
    if dst.resolve() != dst.absolute():
        raise SystemExit('Use a real directory inside the library')
    dst.parent.mkdir(parents=True, exist_ok=True)
    with src.open('rb') as reader, dst.open('xb') as writer:
        shutil.copyfileobj(reader, writer)
    print(dst)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    commands.add_parser('refresh')
    put = commands.add_parser('add')
    put.add_argument('source')
    put.add_argument('destination')
    find = commands.add_parser('find')
    find.add_argument('words', nargs='*')
    find.add_argument('--public', action='store_true', help='omit local references')
    args = parser.parse_args()
    if os.name == 'posix':
        import signal
        signal.signal(signal.SIGPIPE, signal.SIG_DFL)
    if args.command == 'refresh':
        refresh()
    elif args.command == 'add':
        add(args.source, args.destination)
    else:
        try:
            for row in entries(args.public):
                if all(w.casefold() in ' '.join(row).casefold() for w in args.words):
                    print(*row, sep='\t')
        except BrokenPipeError:
            pass
