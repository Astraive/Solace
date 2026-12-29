#!/usr/bin/env python3
"""Observe the exact native CODEC-005 test binary in separate Linux processes.

Run after building the locked release decode_limits integration test. This
is a process-level receipt, not an allocator or performance qualification.
The input-only reference is a calibration and does not invoke the decoder.
Only fixed test names, public digests, target label and measurements are
emitted; executable locators and raw logs are not included.
"""
import argparse
import hashlib
import json
import os
import platform
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

TESTS = (
    "resident_raw_input_reference",
    "envelope_exact_bytes_and_one_above_before_utf8",
    "block_count_exact_and_above",
    "mark_run_count_exact_and_above",
    "opaque_total_exact_and_above",
    "document_text_exact_and_above",
    "tree_depth_exact_and_above",
    "json_depth_exact_and_above",
    "opaque_bag_exact_and_above",
    "block_text_exact_and_above",
    "identity_exact_and_above",
    "declarations_exact_and_above",
    "property_budgets_do_not_admit_unregistered_schema",
    "aggregate_decoded_property_charge_exact_and_above_without_custom_admission",
)


def git_hash(value):
    if not re.fullmatch(r"[0-9a-f]{40}", value):
        raise argparse.ArgumentTypeError("expected exact lowercase Git SHA-1")
    return value


def sha256(path):
    digest=hashlib.sha256()
    with path.open("rb") as stream:
        while chunk:=stream.read(1 << 20):
            digest.update(chunk)
    return digest.hexdigest()


def target_details():
    # Non-identifying platform class only: exclude hostnames, IDs, paths,
    # CPU serials and environment variables.
    result={"machine":platform.machine(),"kernelRelease":platform.release(),
            "logicalCpuCount":os.cpu_count(),"affinityCpuCount":None,
            "cpuModel":None,"visibleMemTotalKiB":None,"visibleCgroupV2MemoryMaxBytes":None}
    if hasattr(os,"sched_getaffinity"):
        result["affinityCpuCount"]=len(os.sched_getaffinity(0))
    try:
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                result["cpuModel"]=line.split(":",1)[1].strip()
                break
    except OSError:
        pass
    try:
        for line in Path("/proc/meminfo").read_text().splitlines():
            if line.startswith("MemTotal:"):
                result["visibleMemTotalKiB"]=int(line.split()[1])
                break
    except (OSError,ValueError):
        pass
    try:
        value=Path("/sys/fs/cgroup/memory.max").read_text().strip()
        result["visibleCgroupV2MemoryMaxBytes"]=int(value) if value.isdigit() else value if value=="max" else None
    except OSError:
        pass
    return result


def compiler_details(executable):
    text=subprocess.check_output([str(executable.resolve()),"-vV"],text=True)
    fields={}
    for line in text.splitlines():
        if ": " in line:
            key,value=line.split(": ",1)
            if key in {"commit-hash","commit-date","host","release","LLVM version"}:
                fields[key]=value
    if fields.get("release")!="1.101.0" or fields.get("host")!="x86_64-unknown-linux-gnu":
        raise ValueError("expected the pinned native Rust compiler")
    return fields


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--test-binary",type=Path,required=True)
    parser.add_argument("--source-tree",type=git_hash,required=True)
    parser.add_argument("--base-commit",type=git_hash,required=True)
    parser.add_argument("--rustc",type=Path,required=True)
    args=parser.parse_args()
    if sys.platform != "linux" or not hasattr(os, "wait4"):
        parser.error("this receipt procedure requires Linux wait4")
    binary=args.test_binary.resolve()
    if not binary.is_file() or not os.access(binary,os.X_OK):
        parser.error("provide the built native release decode_limits test executable")
    compiler=compiler_details(args.rustc)
    details=target_details()
    observations=[]
    for name in TESTS:
        with tempfile.TemporaryFile() as log:
            started=time.monotonic()
            process=subprocess.Popen([str(binary),"--exact",name,"--test-threads=1"],
                                     stdout=log,stderr=subprocess.STDOUT)
            _,status,usage=os.wait4(process.pid,0)
            process.returncode=os.waitstatus_to_exitcode(status)
            elapsed=time.monotonic()-started
            log.seek(0)
            # Limit the observed log; no raw payload is included in receipt.
            output=log.read(65_536)
            if process.returncode!=0 or b"1 passed; 0 failed" not in output:
                parser.error(f"named test failed or observation incomplete: {name}")
        observations.append({"test":name,"status":"Pass","exitCode":0,"passedTests":1,
                             "peakRssKiB":usage.ru_maxrss,"wallSeconds":round(elapsed,3)})
    result={
        "version":"solace.codec005-native-process-observations.v1",
        "sourceTree":args.source_tree,"baseCommit":args.base_commit,
        "nativeToolchain":compiler,"target":"Linux x86_64 native release test process","targetDetails":details,
        "binarySha256":sha256(binary),"procedureSha256":sha256(Path(__file__)),
        "cargoLockSha256":sha256(Path(__file__).resolve().parent.parent/"Cargo.lock"),
        "procedure":"Each exact named test in a separate process, Linux wait4 ru_maxrss KiB; trusted fixture input allocated inside process, max and above sequential. Input-only reference measured separately.",
        "observations":observations,
        "limitations":"Peak resident memory includes fixture input, runtime, allocator, model and process mappings. No subtraction, exact allocation count, guaranteed capacity, device qualification, browser/WASM runtime or latency comparison; input-only calibration is not a decoder result."
    }
    print(json.dumps(result,indent=2))


if __name__=="__main__":
    main()
