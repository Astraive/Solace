#!/usr/bin/env python3
"""Qualify import-before-factory and declaration closure of one exact frozen local SDK pack.

Reuse a successful current-source verify-packed.py receipt and its observed
installed bytes; no build, install, registry access or engine initialization.
Fresh processes and disposable copies are distinct observations, not claims
about arbitrary hosts, bundlers or native/browser execution.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import importlib.util
import json
from pathlib import Path
import platform
import re
import shutil
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[4]
SDK = ROOT / 'packages/sdk'
HERE = Path(__file__).resolve().parent
BUN_SHA = '323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63'
MAX_ROLE = 1024 * 1024
MAX_LOG = 32 * 1024 * 1024
NAME = re.compile(r'[$A-Za-z_][$A-Za-z_0-9]*\Z')
GROUP = re.compile(r'\s*export\s+(?:(type)\s+)?\{([^{}]*)\}\s*from\s*(["\'])(\./[a-z][a-z0-9-]*\.js)\3\s*;?')
DECLARATION = re.compile(r'dist/[a-z][a-z0-9-]*\.d\.ts\Z')
ARCHIVE_NAME = 'solace-sdk-0.0.0.tgz'
WATCHES = {'window','document','navigator','HTMLElement','customElements','fetch','WebSocket',
           'XMLHttpRequest','EventSource','Worker','WebAssembly','localStorage','sessionStorage',
           'process.dlopen','process.getBuiltinModule'}


def require(condition: bool, reason: str) -> None:
    if not condition:
        raise RuntimeError(reason)


def pin(raw: bytes) -> dict:
    return {'sizeBytes': len(raw), 'sha256': hashlib.sha256(raw).hexdigest()}


def read_regular(root: Path, relative: str, limit: int = MAX_ROLE) -> bytes:
    parts = Path(relative).parts
    require(bool(parts) and not Path(relative).is_absolute() and all(p not in ('.','..') for p in parts), 'relative-path')
    path = root
    require(root.is_dir() and not root.is_symlink(), 'root-directory')
    for part in parts:
        path = path / part
        require(not path.is_symlink(), 'path-symlink')
    require(path.is_file() and 0 < path.stat().st_size <= limit, 'regular-file-extent')
    data = path.read_bytes()
    require(len(data) == path.stat().st_size and 0 < len(data) <= limit, 'regular-file-extent')
    return data


def strict_json(raw: bytes):
    def pairs(rows):
        result = {}
        for key, value in rows:
            require(key not in result, 'duplicate-json-key')
            result[key] = value
        return result
    return json.loads(raw.decode('utf-8'), object_pairs_hook=pairs)


def parse_entry(text: str) -> tuple[set[str], set[str]]:
    """Only the reviewed explicit named reexport source/emitted grammar."""
    values: set[str] = set()
    types: set[str] = set()
    pos = 0
    while text[pos:].strip():
        group = GROUP.match(text, pos)
        require(group is not None, 'public-entry-grammar')
        members = group[2].split(',')
        if not members[-1].strip(): members.pop()
        require(bool(members), 'public-entry-grammar')
        for member in members:
            words = member.strip().split()
            typed = bool(group[1])
            if len(words) == 2 and words[0] == 'type' and not typed:
                typed = True
                words = words[1:]
            require(len(words) == 1 and NAME.fullmatch(words[0]) is not None, 'public-entry-name')
            name = words[0]
            require(name not in values and name not in types, 'public-entry-duplicate')
            (types if typed else values).add(name)
        pos = group.end()
    require(bool(values) and len(values)+len(types) <= 256, 'public-entry-inventory')
    return values, types


def package_roles(raw: bytes) -> set[str]:
    manifest = strict_json(raw)
    require(isinstance(manifest,dict) and manifest.get('name') == 'solace-sdk'
            and manifest.get('version') == '0.0.0' and manifest.get('private') is True
            and manifest.get('type') == 'module' and manifest.get('types') == './dist/index.d.ts', 'package-identity')
    require(manifest.get('exports') == {'.':{'types':'./dist/index.d.ts','import':'./dist/index.js','default':'./dist/index.js'}}, 'package-exports')
    require(not any(key in manifest for key in ('dependencies','devDependencies','peerDependencies','optionalDependencies','bundledDependencies')), 'package-dependencies')
    files = manifest.get('files')
    require(isinstance(files,list) and 2 <= len(files) <= 33 and all(isinstance(p,str) and (p=='dist/index.js' or DECLARATION.fullmatch(p)) for p in files), 'package-roles')
    require(len(files)==len(set(files)) and {'dist/index.js','dist/index.d.ts'} <= set(files), 'package-roles')
    return {'package.json',*files}


def check_source(pack: dict, current: dict) -> None:
    # Separate checkout's local Git config is not a source input. Both actual
    # values are retained, but revision, tree, clean status and all root pins
    # must be byte-identical. This never allows a historical source/lock.
    require(set(pack)==set(current) and 'localGitConfigSha256' in pack
            and all(pack[key]==current[key] for key in current if key!='localGitConfigSha256'), 'pack-source-identity')


def archive_roles(archive: Path, roles: set[str], expected: dict) -> dict[str,bytes]:
    require(set(expected)==roles, 'archive-role-pins')
    result = {}
    with tarfile.open(archive,'r:gz') as tar:
        for member in tar:
            require(member.name.startswith('package/'), 'archive-inventory')
            key=member.name[len('package/'):]
            require(key in roles and key not in result and member.isfile()
                    and 0 < member.size <= MAX_ROLE, 'archive-inventory')
            stream=tar.extractfile(member)
            require(stream is not None, 'archive-member')
            data=stream.read(MAX_ROLE+1)
            require(len(data)==member.size and pin(data)==expected[key], 'archive-member-pin')
            result[key]=data
    require(set(result)==roles, 'archive-inventory')
    return result


def check_installed(consumer: Path, artifacts: dict[str,bytes], observed: dict,
                    archive_integrity: str) -> dict:
    manifest_raw=read_regular(consumer,'package.json')
    manifest=strict_json(manifest_raw)
    require(manifest=={'name':'solace-sdk-local-consumer','private':True,'type':'module',
                       'dependencies':{'solace-sdk':'file:../pack/'+ARCHIVE_NAME}}, 'consumer-local-manifest')
    lock=read_regular(consumer,'bun.lock',8192)
    require(pin(lock)==observed['lock'] and observed['artifactsMatch'] is True
            and ('file:../pack/'+ARCHIVE_NAME).encode() in lock and archive_integrity.encode() in lock
            and all(x not in lock for x in (b'workspace:',b'https://',b'http://')), 'consumer-local-lock')
    modules=consumer/'node_modules'
    require(modules.is_dir() and not modules.is_symlink() and {p.name for p in modules.iterdir()}=={'solace-sdk'}, 'consumer-dependencies')
    installed=modules/'solace-sdk'
    require(installed.is_dir() and not installed.is_symlink(), 'installed-package-directory')
    paths=list(installed.rglob('*'))
    require(all(not p.is_symlink() and (p.is_file() or p.is_dir()) for p in paths)
            and {p.relative_to(installed).as_posix() for p in paths if p.is_file()}=={*artifacts,'.bun-tag'}
            and {p.relative_to(installed).as_posix() for p in paths if p.is_dir()}=={'dist'}, 'installed-inventory')
    require(all(read_regular(installed,path)==data for path,data in artifacts.items()), 'installed-role-drift')
    tag=read_regular(installed,'.bun-tag',4096)
    require(observed['installerMetadata']=={'name':'.bun-tag',**pin(tag)}, 'installer-tag-drift')
    return {'manifest':pin(manifest_raw),'lock':pin(lock),'installerMetadata':observed['installerMetadata'],
            'roles':{key:pin(raw) for key,raw in artifacts.items()}}


def main() -> None:
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('bun','node','pack-receipt-dir','receipt-dir'):
        parser.add_argument('--'+name,required=True,type=Path)
    args=parser.parse_args()
    original=args.pack_receipt_dir.resolve(strict=True)
    out=args.receipt_dir.resolve()
    require(not out.exists() and ROOT not in out.parents and original not in out.parents and out not in original.parents, 'fresh-external-receipt-dir')
    require(ROOT not in original.parents, 'external-pack-dir')
    bun=args.bun.resolve(strict=True); node=args.node.resolve(strict=True)
    helper_path=ROOT/'scripts/run-scoped-preflight.py'
    spec=importlib.util.spec_from_file_location('scoped_preflight',helper_path)
    require(spec is not None and spec.loader is not None,'cache-helper')
    helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
    out.mkdir();home=out/'home';home.mkdir();cache=out/'empty-cache';cache.mkdir()
    env={'PATH':f'{bun.parent}:{node.parent}:/usr/bin:/bin','HOME':str(home),'XDG_CONFIG_HOME':str(home),
         'BUN_INSTALL_CACHE_DIR':str(cache),'CI':'1','NO_COLOR':'1','GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':'/dev/null',
         'PYTHONDONTWRITEBYTECODE':'1'}
    result={'schema':'solace.sdk010-built-entry-receipt.v1','status':'Not run','scope':
            'Exact private current-source local frozen package; fresh DOM-free Node/Bun import before factory, all public types and explicit missing declaration refusal. No engine, browser, network sandbox, native loading claim, bundler or registry publication.',
            'steps':[],'observations':{},'host':{'system':platform.system(),'machine':platform.machine()},
            'browserRuntime':'Not run','realEngineBinding':'Not run','registryPublication':'Not run'}
    def run(label: str, executable: Path, argv: list[str], cwd: Path, expected=0) -> bytes:
        done=subprocess.run([str(executable),*argv],cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
        log=out/(label+'.log');log.write_bytes(done.stdout)
        result['steps'].append({'id':label,'command':[executable.name,*[part.replace(str(ROOT),'<source>').replace(str(out),'<receipt-dir>') for part in argv]],
            'exitCode':done.returncode,'expectedExitCode':expected,'log':log.name,**{('logBytes' if k=='sizeBytes' else 'logSha256'):v for k,v in pin(done.stdout).items()}})
        require(done.returncode==expected,label+'-exit')
        return done.stdout
    try:
        source=helper.clean_state(ROOT,env); result['source']=source
        raw=read_regular(original,'receipt.json',MAX_LOG); pack=strict_json(raw)
        result['packReceipt']=pin(raw)
        require(pack['status']=='Pass' and pack['sourceUnchanged'] is True
                and pack['installedArtifactsMatch'] is True and pack['frozenConsumerLockUnchanged'] is True, 'pack-status')
        check_source(pack['source'],source);result['packSource']=pack['source'];result['packSchema']=pack['schema']
        procedure=pack['procedure']
        must={'scripts/run-scoped-preflight.py','packages/sdk/test/verify-packed.py','packages/sdk/scripts/check-headless.ts',
              'packages/sdk/src/index.ts','packages/sdk/scripts/check-built-entry.ts'}
        require(isinstance(procedure,dict) and must<=set(procedure) and 1<=len(procedure)<=128, 'pack-procedure-inventory')
        tracked=set(subprocess.check_output(["/usr/bin/git","ls-files","-z"],cwd=ROOT,env=env).decode().split("\0"))
        require(set(procedure)<=tracked and all(pin(read_regular(ROOT,path))['sha256']==digest for path,digest in procedure.items()), 'pack-procedure-pin')
        result['packProcedure']=procedure
        steps=pack['steps'];require(isinstance(steps,list) and 1<=len(steps)<=128,'pack-steps')
        ids=set(); pack_closure=None
        for row in steps:
            name=row['id'];require(re.fullmatch(r'[a-z0-9-]+',name) is not None and name not in ids and row['log']==name+'.log'
                                   and row['exitCode']==row['expectedExitCode'], 'pack-step')
            ids.add(name)
            # Compiler logs can be empty; validated exact ordinary size/hash.
            p=original/row['log'];require(p.is_file() and not p.is_symlink() and p.stat().st_size<=MAX_LOG,'pack-log-extent')
            data=p.read_bytes();require(pin(data)=={'sizeBytes':row['logBytes'],'sha256':row['logSha256']},'pack-log-pin')
            if name=='pack':
                candidates=[strict_json(line) for line in data.splitlines() if line.startswith(b'{"runtimeEntry":')]
                require(len(candidates)==1 and candidates[0].get('buildAuxiliary')=='dist/index.aot.ts', 'pack-build-closure-observation')
                pack_closure=candidates[0]
        require({'pack','frozen-consumer-install','seed-consumer-install','type-positive'}<=ids,'pack-required-steps')
        require(pack_closure is not None,'pack-build-closure-observation')
        result['verifiedPackSteps']=len(ids);result['packBuildClosure']=pack_closure
        bun_version=run('bun-revision',bun,['--revision'],ROOT).decode().strip()
        node_version=run('node-version',node,['--version'],ROOT).decode().strip()
        tools={'bun':{'revision':bun_version,'sha256':helper.hfile(bun)},'node':{'version':node_version,'sha256':helper.hfile(node)}}
        require(tools==pack['tools'] and bun_version=='1.5.0+9749a871a' and tools['bun']['sha256']==BUN_SHA,'pack-tool-identity');result['tools']=tools
        pkg=read_regular(ROOT,'packages/sdk/package.json');roles=package_roles(pkg)
        archive=original/'pack'/ARCHIVE_NAME;tar=read_regular(original,'pack/'+ARCHIVE_NAME,MAX_LOG)
        integrity='sha512-'+base64.b64encode(hashlib.sha512(tar).digest()).decode()
        require(pack['archive']=={'name':ARCHIVE_NAME,**pin(tar),'sha512Integrity':integrity}
                and {p.name for p in archive.parent.iterdir()}=={ARCHIVE_NAME},'archive-pin')
        expected={row['path']:{'sizeBytes':row['sizeBytes'],'sha256':row['sha256']} for row in pack['artifacts']}
        require(len(expected)==len(pack['artifacts']),'archive-role-pins')
        artifacts=archive_roles(archive,roles,expected);require(artifacts['package.json']==pkg,'archive-manifest-current-source')
        result['archive']=pack['archive'];result['artifacts']=expected
        instances=pack['consumerInstalls'];require(set(instances)=={'seed','frozen'},'consumer-inventory')
        original_before={mode:check_installed(original/('consumer-'+mode),artifacts,instances[mode],integrity) for mode in instances}
        require(original_before['seed']['lock']==original_before['frozen']['lock'],'frozen-lock-drift')
        result['originalInstallBefore']=original_before
        source_entry=read_regular(ROOT,'packages/sdk/src/index.ts').decode('utf-8')
        values,types=parse_entry(source_entry)
        require(parse_entry(artifacts['dist/index.d.ts'].decode('utf-8'))==(values,types),'public-declaration-entry-mismatch')
        result['publicEntry']={'values':sorted(values),'types':sorted(types)}
        paths=['packages/sdk/src/index.ts','packages/sdk/package.json','packages/sdk/scripts/check-built-entry.ts',
               'packages/sdk/test/built-entry.test.ts','packages/sdk/test/headless-import-probe.test.ts',
               'packages/sdk/test/headless-entry/probe-import.mjs','packages/sdk/test/headless-entry/run_headless_entry.py',
               'packages/sdk/test/headless-entry/test_runner.py']
        result['procedure']={path:pin(read_regular(ROOT,path)) for path in paths}
        local_pack=out/'pack';local_pack.mkdir();(local_pack/ARCHIVE_NAME).write_bytes(tar)
        consumer=out/'consumer';consumer.mkdir()
        frozen=original/'consumer-frozen'
        for name in ('package.json','bun.lock'):
            (consumer/name).write_bytes(read_regular(frozen,name))
        shutil.copytree(frozen/'node_modules',consumer/'node_modules',symlinks=False)
        copied=check_installed(consumer,artifacts,instances['frozen'],integrity)
        require(copied==original_before['frozen'],'copied-install-identity');result['copiedInstallBefore']=copied
        shutil.copyfile(HERE/'probe-import.mjs',consumer/'probe-import.mjs')
        (consumer/'expected-values.json').write_text(json.dumps(sorted(values))+'\n')
        code='import { '+', '.join(sorted(values))+' } from "solace-sdk";\n'
        if types:code+='import type { '+', '.join(sorted(types))+' } from "solace-sdk";\n'
        code+='void ['+', '.join(sorted(values))+'];\n'
        (consumer/'public.ts').write_text(code)
        config={'compilerOptions':{'target':'ESNext','module':'Preserve','moduleResolution':'bundler','lib':['ESNext'],
                                   'types':[],'strict':True,'noEmit':True,'noUncheckedIndexedAccess':True,'skipLibCheck':False},'include':['public.ts']}
        (consumer/'public.json').write_text(json.dumps(config)+'\n')
        result['consumerProcedure']={name:pin(read_regular(consumer,name)) for name in ('probe-import.mjs','expected-values.json','public.ts','public.json')}
        result['status']='Fail' # all actual input checks passed; fresh observations start
        for runtime,executable in (('node',node),('bun',bun)):
            for mode in ('calibration','installed'):
                observed=strict_json(run(runtime+'-'+mode,executable,['probe-import.mjs',mode],consumer))
                require(observed['schema']=='solace.sdk010-headless-import-observation.v1' and observed['mode']==mode
                        and observed['runtime']==runtime and observed['actualStatus']=='Pass' and observed['domFreeBefore'] is True
                        and observed['factorySupplied'] is False and observed['factoryInvocations']==0
                        and observed['guardIntact'] is True and observed['guardRestored'] is True,'import-observation')
                counters=observed['watchpoints'];require(len(counters)==len(WATCHES) and {row['id'] for row in counters}==WATCHES,'watchpoint-inventory')
                target=1 if mode=='calibration' else 0
                require(all(row['attempts']==target for row in counters) and observed['guardAttempts']==target*len(WATCHES),'watchpoint-counters')
                if mode=='installed':
                    require(observed['importExecuted'] is True and observed['importSucceeded'] is True
                            and observed['valueExports']==sorted(values) and observed['resolved']=='node_modules/solace-sdk/dist/index.js','installed-import')
                    private=observed['privateSubpaths'];require(len(private)==3 and [row['specifier'] for row in private]==[
                          'solace-sdk/dist/index.js','solace-sdk/dist/index.d.ts','solace-sdk/extensions']
                          and all(row['resolveRefused'] is True and row['refused'] is True for row in private)
                          and all(row['physicalFilePresent'] is True for row in private[:2]),'private-runtime-subpaths')
                else:require(observed['importExecuted'] is False and observed['importSucceeded'] is False and observed['valueExports']==[] and observed['privateSubpaths']==[],'calibration-not-entry')
                result['observations'][runtime+'-'+mode]=observed
        run('strict-public-types',bun,['check','--no-script','-p','public.json'],consumer)
        installed=consumer/'node_modules/solace-sdk'; checker=SDK/'scripts/check-built-entry.ts'
        checked=strict_json(run('installed-output-closure',bun,[str(checker),str(installed)],consumer))
        require(checked['runtimeEntry']=='dist/index.js' and checked['typeRoot']=='dist/index.d.ts'
                and set(checked['declarations'])=={role for role in roles if DECLARATION.fullmatch(role)},'installed-closure-proof')
        require({k:v for k,v in pack_closure.items() if k!='buildAuxiliary'}==checked,'build-installed-closure-match')
        result['closure']=checked
        # One explicit missing required dependent declaration in a disposable
        # copy: no rebuild, no altered original manifest or runtime artifact.
        damaged=out/'consumer-missing-declaration';shutil.copytree(consumer,damaged)
        missing='dist/extensions.d.ts';require(missing in roles,'negative-required-declaration')
        bad=damaged/'node_modules/solace-sdk';(bad/missing).unlink()
        require(not (bad/missing).exists() and all(read_regular(bad,key)==data for key,data in artifacts.items() if key!=missing),'negative-copy-identity')
        direct=run('missing-declaration-check',bun,[str(checker),str(bad)],damaged,1).decode().strip()
        require(direct=='built-entry:missing-declaration:'+missing,'missing-declaration-observation')
        diagnostic=run('missing-declaration-types',bun,['check','--no-script','-p','public.json'],damaged,1).decode()
        require('TS2307' in diagnostic and './extensions.js' in diagnostic,'missing-declaration-type-observation')
        require(not (bad/missing).exists() and all(read_regular(bad,key)==data for key,data in artifacts.items() if key!=missing),'negative-no-rebuild')
        result['missingDeclaration']={'removed':missing,'checkerExit':1,'checkerDiagnostic':direct,'strictTypeExit':1,'strictTypeDiagnostic':'TS2307: ./extensions.js','stillAbsent':True,'otherRolesUnchanged':True,'rebuildAttempted':False}
        # An independent second disposable copy loses only the newly admitted
        # resolver declaration. Keep the original extensions contrast intact.
        resolver_damaged=out/'consumer-missing-resolver-declaration';shutil.copytree(consumer,resolver_damaged)
        resolver_missing='dist/extension-resolution.d.ts';require(resolver_missing in roles,'resolver-negative-required-declaration')
        resolver_bad=resolver_damaged/'node_modules/solace-sdk';(resolver_bad/resolver_missing).unlink()
        require(not (resolver_bad/resolver_missing).exists()
                and all(read_regular(resolver_bad,key)==data for key,data in artifacts.items() if key!=resolver_missing)
                and read_regular(resolver_bad,'.bun-tag',4096)==read_regular(installed,'.bun-tag',4096),'resolver-negative-copy-identity')
        resolver_direct=run('missing-resolver-declaration-check',bun,[str(checker),str(resolver_bad)],resolver_damaged,1).decode().strip()
        require(resolver_direct=='built-entry:missing-declaration:'+resolver_missing,'resolver-negative-declaration-observation')
        resolver_diagnostic=run('missing-resolver-declaration-types',bun,['check','--no-script','-p','public.json'],resolver_damaged,1).decode()
        require('TS2307' in resolver_diagnostic and './extension-resolution.js' in resolver_diagnostic,'resolver-negative-type-observation')
        require(not (resolver_bad/resolver_missing).exists()
                and all(read_regular(resolver_bad,key)==data for key,data in artifacts.items() if key!=resolver_missing)
                and read_regular(resolver_bad,'.bun-tag',4096)==read_regular(installed,'.bun-tag',4096),'resolver-negative-no-rebuild')
        result['missingResolverDeclaration']={'removed':resolver_missing,'checkerExit':1,'checkerDiagnostic':resolver_direct,
            'strictTypeExit':1,'strictTypeDiagnostic':'TS2307: ./extension-resolution.js','stillAbsent':True,
            'otherRolesAndTagUnchanged':True,'rebuildAttempted':False}
        # An independent third disposable copy loses only the newly admitted
        # extension options declaration. Keep the original extensions and resolver contrasts intact.
        options_damaged=out/'consumer-missing-options-declaration';shutil.copytree(consumer,options_damaged)
        options_missing='dist/extension-options.d.ts';require(options_missing in roles,'options-negative-required-declaration')
        options_bad=options_damaged/'node_modules/solace-sdk';(options_bad/options_missing).unlink()
        require(not (options_bad/options_missing).exists()
                and all(read_regular(options_bad,key)==data for key,data in artifacts.items() if key!=options_missing)
                and read_regular(options_bad,'.bun-tag',4096)==read_regular(installed,'.bun-tag',4096),'options-negative-copy-identity')
        options_direct=run('missing-options-declaration-check',bun,[str(checker),str(options_bad)],options_damaged,1).decode().strip()
        require(options_direct=='built-entry:missing-declaration:'+options_missing,'options-negative-declaration-observation')
        options_diagnostic=run('missing-options-declaration-types',bun,['check','--no-script','-p','public.json'],options_damaged,1).decode()
        require('TS2307' in options_diagnostic and './extension-options.js' in options_diagnostic,'options-negative-type-observation')
        require(not (options_bad/options_missing).exists()
                and all(read_regular(options_bad,key)==data for key,data in artifacts.items() if key!=options_missing)
                and read_regular(options_bad,'.bun-tag',4096)==read_regular(installed,'.bun-tag',4096),'options-negative-no-rebuild')
        result['missingOptionsDeclaration']={'removed':options_missing,'checkerExit':1,'checkerDiagnostic':options_direct,
            'strictTypeExit':1,'strictTypeDiagnostic':'TS2307: ./extension-options.js','stillAbsent':True,
            'otherRolesAndTagUnchanged':True,'rebuildAttempted':False}
        # Fourth distinct disposable missing declaration; no original install
        # mutation, no build or install can repair the control.
        cap_damaged=out/'consumer-missing-capability-declaration';shutil.copytree(consumer,cap_damaged)
        cap_missing='dist/binding-capabilities.d.ts';require(cap_missing in roles,'capability-negative-required-declaration')
        cap_bad=cap_damaged/'node_modules/solace-sdk';(cap_bad/cap_missing).unlink()
        require(not (cap_bad/cap_missing).exists()
                and all(read_regular(cap_bad,key)==data for key,data in artifacts.items() if key!=cap_missing)
                and read_regular(cap_bad,'.bun-tag',4096)==read_regular(installed,'.bun-tag',4096),'capability-negative-copy-identity')
        cap_direct=run('missing-capability-declaration-check',bun,[str(checker),str(cap_bad)],cap_damaged,1).decode().strip()
        require(cap_direct=='built-entry:missing-declaration:'+cap_missing,'capability-negative-declaration-observation')
        cap_diagnostic=run('missing-capability-declaration-types',bun,['check','--no-script','-p','public.json'],cap_damaged,1).decode()
        require('TS2307' in cap_diagnostic and './binding-capabilities.js' in cap_diagnostic,'capability-negative-type-observation')
        require(not (cap_bad/cap_missing).exists()
                and all(read_regular(cap_bad,key)==data for key,data in artifacts.items() if key!=cap_missing)
                and read_regular(cap_bad,'.bun-tag',4096)==read_regular(installed,'.bun-tag',4096),'capability-negative-no-rebuild')
        result['missingCapabilityDeclaration']={'removed':cap_missing,'checkerExit':1,'checkerDiagnostic':cap_direct,
            'strictTypeExit':1,'strictTypeDiagnostic':'TS2307: ./binding-capabilities.js','stillAbsent':True,
            'otherRolesAndTagUnchanged':True,'rebuildAttempted':False}
        result['copiedInstallAfter']=check_installed(consumer,artifacts,instances['frozen'],integrity)
        result['originalInstallAfter']={mode:check_installed(original/('consumer-'+mode),artifacts,instances[mode],integrity) for mode in instances}
        require(result['copiedInstallAfter']==copied and result['originalInstallAfter']==original_before
                and read_regular(out,'pack/'+ARCHIVE_NAME,MAX_LOG)==tar and read_regular(original,'pack/'+ARCHIVE_NAME,MAX_LOG)==tar
                and read_regular(original,'receipt.json',MAX_LOG)==raw and helper.clean_state(ROOT,env)==source
                and result['procedure']=={path:pin(read_regular(ROOT,path)) for path in paths},'final-identity-drift')
        result['sourceUnchanged']=True;result['status']='Pass'
    except Exception as exc:
        # Keep a finite reason and the already observed steps. A failed input
        # admission never upgrades to a runtime qualification.
        reason=str(exc) if isinstance(exc,RuntimeError) and re.fullmatch(r'[a-z0-9-]{1,100}',str(exc)) else type(exc).__name__
        result['failureCode']=reason
    finally:
        (out/'receipt.json').write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
    print('SDK-010 headless built entry: '+result['status'])
    if result['status']!='Pass':raise SystemExit(1)


if __name__=='__main__':main()
