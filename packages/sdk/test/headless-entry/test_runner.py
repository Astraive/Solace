"""Pure, original synthetic calibration of the SDK-010 receipt admission helper."""
import io
import json
from pathlib import Path
import tempfile
import tarfile
import unittest

from run_headless_entry import (archive_roles, check_source, package_roles, parse_entry, pin, require)


class Admission(unittest.TestCase):
    def test_explicit_named_surface(self):
        self.assertEqual(parse_entry('export { z, type A } from "./session.js";\nexport type { B } from "./commands.js";'),
                         ({'z'}, {'A', 'B'}))

    def test_refuse_unbounded_or_unclassified_public_surface(self):
        for source in ('export * from "./session.js";', 'export { x } from "external";',
                       'export { x, type x } from "./session.js";', 'export { x as y } from "./session.js";',
                       'export { x } from "./session.js"; unexpected();'):
            with self.subTest(source=source), self.assertRaisesRegex(RuntimeError, 'public-entry'):
                parse_entry(source)

    def test_exact_source_not_mixed_receipt(self):
        source={'sourceRevision':'1','sourceTree':'2','bunLockSha256':'3','localGitConfigSha256':'old'}
        check_source(source,{**source,'localGitConfigSha256':'new'})
        for field in ('sourceRevision','sourceTree','bunLockSha256'):
            with self.subTest(field=field), self.assertRaisesRegex(RuntimeError, 'pack-source-identity'):
                check_source(source,{**source,field:'different'})
        with self.assertRaisesRegex(RuntimeError,'pack-source-identity'):
            check_source(source,{**source,'unreviewed':'extra'})

    def test_exact_archive_inventory_and_bytes(self):
        manifest={'name':'solace-sdk','version':'0.0.0','private':True,'type':'module',
                  'types':'./dist/index.d.ts','exports':{'.':{'types':'./dist/index.d.ts','import':'./dist/index.js','default':'./dist/index.js'}},
                  'files':['dist/index.js','dist/index.d.ts','dist/extensions.d.ts']}
        files={'package.json':json.dumps(manifest).encode(),'dist/index.js':b'export {};',
               'dist/index.d.ts':b'export type { A } from "./extensions.js";','dist/extensions.d.ts':b'export type A = string;'}
        roles=package_roles(files['package.json'])
        expected={key:pin(value) for key,value in files.items()}
        self.assertEqual(set(roles),set(files))
        for variant in ('exact','tamper','missing','extra','symlink','duplicate'):
            with self.subTest(variant=variant), tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp)/'fixture.tgz'
                with tarfile.open(path,'w:gz') as tar:
                    for key,value in files.items():
                        if variant=='missing' and key.endswith('extensions.d.ts'): continue
                        if variant=='tamper' and key.endswith('index.js'): value=b'export {x};'
                        info=tarfile.TarInfo('package/'+key);info.size=len(value)
                        if variant=='symlink' and key.endswith('index.js'):
                            info.type=tarfile.SYMTYPE;info.linkname='extensions.d.ts';info.size=0
                            tar.addfile(info)
                        else: tar.addfile(info,io.BytesIO(value))
                    if variant in ('extra','duplicate'):
                        info=tarfile.TarInfo('package/'+('dist/private.js' if variant=='extra' else 'dist/index.js'));info.size=1
                        tar.addfile(info,io.BytesIO(b'x'))
                if variant=='exact':self.assertEqual(archive_roles(path,roles,expected),files)
                else:
                    with self.assertRaisesRegex(RuntimeError,'archive-'):
                        archive_roles(path,roles,expected)
        with self.assertRaisesRegex(RuntimeError,'package-exports'):
            package_roles(json.dumps({**manifest,'exports':{**manifest['exports'],'./private':'./dist/index.js'}}).encode())


if __name__=='__main__':unittest.main()
