"""Exact regular-file stage/tar/inventory helpers for private UI fixture."""
from pathlib import Path, PurePosixPath
import tarfile
from package_stage import require, pin, expected_installed

MAX_FILE=16*1024*1024
MAX_TOTAL=64*1024*1024

def read(path, maximum=MAX_FILE):
    require(path.is_file() and not path.is_symlink() and path.stat().st_size<=maximum,
            "regular-file-or-extent")
    with path.open("rb") as stream:
        data=stream.read(maximum+1)
    require(len(data)<=maximum,"file-extent")
    return data

def parents(files):
    return {p.as_posix() for f in files for p in PurePosixPath(f).parents if str(p)!="."}

def scan(root):
    require(root.is_dir() and not root.is_symlink(),"artifact-root")
    files={};dirs=set()
    for p in sorted(root.rglob("*")):
        require(not p.is_symlink() and p.resolve().is_relative_to(root.resolve()),"artifact-link")
        name=p.relative_to(root).as_posix()
        if p.is_dir():dirs.add(name)
        else:
            require(p.is_file() and len(files)<256,"artifact-inventory")
            files[name]=read(p)
    require(sum(map(len,files.values()))<=MAX_TOTAL and dirs==parents(files),"artifact-inventory")
    return files

def verify_archive(path,files):
    raw=read(path,MAX_TOTAL)
    seen=set();observed={}
    with tarfile.open(path,"r:gz") as archive:
        for member in archive:
            require(len(seen)<512 and member.name not in seen,"tar-inventory")
            seen.add(member.name)
            if member.isdir():
                require(member.name=="package" or member.name.startswith("package/")
                        and member.name[8:] in parents(files),"tar-directory")
                continue
            require(member.isreg() and member.name.startswith("package/")
                    and member.name[8:] in files,"tar-file-role")
            name=member.name[8:]
            require(member.size==len(files[name]),"tar-file-extent")
            stream=archive.extractfile(member)
            require(stream is not None and stream.read(member.size+1)==files[name],"tar-file-identity")
            observed[name]=pin(files[name])
    require(set(observed)==set(files),"tar-file-inventory")
    return {"archive":pin(raw),"members":observed}

def verify_installed(root,files,tar):
    # A package manager's root entry may be a contained directory alias; the
    # physical installed tree itself must be exact with regular roles.
    physical=root.resolve(strict=True)
    require(physical.is_relative_to(root.parent.resolve()),"installed-package-escape")
    actual=scan(physical)
    require(actual==expected_installed(files,tar),"installed-artifact-identity")
    return {"physicalPathContained":True,"members":{n:pin(v) for n,v in files.items()},
            "installerMetadata":{".bun-tag":pin(actual[".bun-tag"]),"exactSRI":actual[".bun-tag"].decode("ascii")}}
