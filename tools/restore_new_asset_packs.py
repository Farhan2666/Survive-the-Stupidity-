#!/usr/bin/env python3
"""Reassemble original ZIPs from checked-in blobs and validate without network."""
import argparse
import hashlib
import json
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

def restore(root, output):
    output.mkdir(parents=True, exist_ok=True)
    for item in json.loads((root / 'assets/new_asset_packs.json').read_text(encoding='utf-8')):
        chunks = []
        for part in item['files']:
            b = (root / part['path']).read_bytes()
            sha = hashlib.sha1(b'blob ' + str(len(b)).encode() + b'\0' + b).hexdigest()
            if sha != part['git_blob_sha'] or len(b) != part['bytes']:
                raise ValueError('Blob mismatch: ' + part['path'])
            chunks.append(b)
        data = b''.join(chunks)
        if len(data) != item['bytes'] or hashlib.sha256(data).hexdigest() != item['sha256']:
            raise ValueError('Archive mismatch: ' + item['name'])
        target = output / item['name']
        if target.exists() and target.read_bytes() != data:
            raise FileExistsError(f'Refusing to overwrite different file: {target}')
        target.write_bytes(data)
        with zipfile.ZipFile(target) as z:
            if len(z.namelist()) != item['zip_entries'] or z.testzip() is not None:
                raise ValueError('ZIP validation failed: ' + item['name'])
        print('Verified:', target)

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--output', required=True, type=Path)
    restore(ROOT, p.parse_args().output)

if __name__ == '__main__':
    main()
