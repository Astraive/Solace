"""Original independent selected known fixture/oracle bytes. No product codec."""
import hashlib
import json
from pathlib import Path
import runpy
import struct

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
REF = 'reference-v1.json'
CHUNK = 1_048_576
PINS = {
    'tests/fixtures/wasm/compact-v1/provenance.json',
    'tests/fixtures/wasm/compact-v1/fixture_recipe.py',
    'tests/fixtures/wasm/exchange-v1/provenance.json',
    'tests/fixtures/wasm/exchange-v1/fixture_recipe.py',
    'tests/fixtures/wasm/exchange-v1/qualification-v1.json',
    'docs/architecture/contracts/wasm-boundary.md',
    'docs/architecture/contracts/wasm-exchange.md',
}


def require(condition, label):
    if not condition:
        raise ValueError(label)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def unique(pairs):
    result = {}
    for k, v in pairs:
        require(k not in result, 'duplicate-key')
        result[k] = v
    return result


def parse(data):
    return json.loads(data, object_pairs_hook=unique,
                      parse_constant=lambda _: (_ for _ in ()).throw(ValueError('nonfinite')))


def load_reference():
    return parse((HERE / REF).read_bytes())


def file(path):
    require(path in PINS, 'unexpected-source')
    candidate = ROOT
    for component in path.split('/'):
        candidate = candidate / component
        require(not candidate.is_symlink(), 'symlink-source')
    require(candidate.is_file() and ROOT.resolve() in candidate.resolve().parents, 'source-path')
    require(candidate.stat().st_size <= 131072, 'source-bound')
    return candidate.read_bytes()


def pin(data, row, byte_key='bytes', hash_key='sha256'):
    require(len(data) == row[byte_key] and sha(data) == row[hash_key], 'fixture-pin')


def identity(value):
    raw = value.encode('utf-8')
    require(0 < len(raw) <= 256, 'identity')
    return struct.pack('<H', len(raw)) + raw


def snapshot(portable, stamp, revision):
    doc = parse(portable)
    roots = doc['rootChildIds']
    require(roots == [row['blockId'] for row in doc['blocks']], 'root-order')
    header = (struct.pack('<Q', stamp) + identity(doc['documentId'])
              + identity(doc['schema']['id']) + struct.pack('<I', doc['schema']['version'])
              + identity(doc['validationProfile']) + identity(doc['segmentationProfile'])
              + struct.pack('<Q', revision))
    payload = bytearray(header + struct.pack('<I', len(roots)))
    payload += b''.join(identity(root) for root in roots)
    payload += struct.pack('<I', len(doc['blocks']))
    for row in doc['blocks']:
        require(row['type'] == 'paragraph' and row['properties'] == {}
                and row['markRuns'] == [] and row['childIds'] == [], 'known-plain-only')
        text = row['text'].encode('utf-8')
        payload += (identity(row['blockId']) + b'\x01\x00' + struct.pack('<II', 0, len(text))
                    + text + struct.pack('<I', 0))
    return b'SPS1' + struct.pack('<HHI', 1, 0, len(payload) + 12) + payload


def chunks(data):
    return [{'bytes': len(data[i:i+CHUNK]), 'sha256': sha(data[i:i+CHUNK])}
            for i in range(0, len(data), CHUNK)]


def rebind(data, offset):
    require(data[offset:offset+8] == struct.pack('<Q', 1), 'prior-stamp')
    result = data[:offset] + struct.pack('<Q', 2) + data[offset+8:]
    require([i for i, (a,b) in enumerate(zip(data,result,strict=True)) if a!=b] == [offset], 'changed-stamp-only')
    return result


def large_portable():
    # Fixed accepted #133 exact original synthetic known-only 20k recipe.
    ids = [f'p{i:06d}' for i in range(1,20001)]
    rows = [{'blockId': i, 'childIds': [], 'markRuns': [], 'properties': {},
             'text': 'abcdefghijklmnopqrstuvwxyz', 'type': 'paragraph'} for i in ids]
    doc = {'blocks': rows, 'documentId': 'qa-exchange1', 'encoding': 'utf8-json',
           'format': 'solace.document', 'formatVersion': 1, 'optionalFeatures': [],
           'requiredFeatures': [], 'rootChildIds': ids,
           'schema': {'id': 'solace.review-core', 'version': 1},
           'segmentationProfile': 'uax29-17.0.0-default-egc',
           'validationProfile': 'core-validation-v1'}
    return json.dumps(doc, ensure_ascii=False, sort_keys=True, separators=(',', ':'), allow_nan=False).encode()


def generate(ref):
    pins = ref['acceptedSourcePins']
    require(len(pins) == len(PINS) and {x['path'] for x in pins} == PINS, 'source-inventory')
    for row in pins:
        require(sha(file(row['path'])) == row['sha256'], 'source-pin')
    old = parse(file('tests/fixtures/wasm/compact-v1/provenance.json'))
    exchange = parse(file('tests/fixtures/wasm/exchange-v1/provenance.json'))
    expected = {x['name']: x for x in old['generated'] + old['expectedResponses']}
    # Execute only the already accepted original recipe after verifying its pin.
    generated = runpy.run_path(str(ROOT/'tests/fixtures/wasm/compact-v1/fixture_recipe.py'))['generate']()
    names = ('small-before.json','small-after.json','small-second.json','small-first.bin','small-second.bin')
    inputs = {n: generated[n] for n in names}
    for n in names:
        pin(inputs[n], expected[n])
    for name, key in [('small-first.scp1','first'),('small-second.scp1','second')]:
        inputs[name] = bytes.fromhex(expected[name]['hex'])
        pin(inputs[name], expected[name]); pin(inputs[name], ref['acceptedExactCompact'][key])
    rows = ref['deskExpected']
    require(len(rows) == 7, 'reference-inventory')
    for row in rows[:5]:
        raw = inputs[row['portable']]
        pin(raw,row,'portableBytes','portableSha256')
        projection = snapshot(raw,row['stamp'],row['revision'])
        pin(projection,row,'sps1Bytes','sps1Sha256')
    reopened = ref['reopenedD']
    raw = inputs[reopened['portable']]
    pin(raw,reopened,'portableBytes','portableSha256')
    pin(snapshot(raw,reopened['stamp'],reopened['revision']),reopened,'sps1Bytes','sps1Sha256')
    for row in rows[5:]:
        data = rebind(inputs[row['source']],row['oneChangedByteOffset'])
        pin(data,row,'stamp2ReboundBytes','stamp2ReboundSha256')
        inputs['other-'+row['source'][6:]] = data
    multi = large_portable()
    ex_pin = next(x for x in exchange['generated'] if x['name']=='multi.json')
    pin(multi,ex_pin); pin(multi,ref['largeC']['portable'])
    require(chunks(multi)==ref['largeC']['portable']['chunks'],'large-input-chunks')
    old_sps = snapshot(multi,1,0)
    pin(old_sps,next(x for x in exchange['expected'] if x['name']=='multi-r0.sps1'))
    rebound_sps = snapshot(multi,3,0)
    require([i for i,(a,b) in enumerate(zip(old_sps,rebound_sps,strict=True)) if a!=b]==[12],'large-stamp-only')
    pin(rebound_sps,ref['largeC']['stamp3revision0'])
    require(chunks(rebound_sps)==ref['largeC']['stamp3revision0']['chunks'],'large-projection-chunks')
    inputs['multi.json']=multi
    return inputs
