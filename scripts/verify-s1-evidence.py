#!/usr/bin/env python3
"""Read-only SQA-S1 evidence identity/coverage audit, not an engine runner or owner approval."""
import argparse
import functools
import gzip
import hashlib
import json
import re
import subprocess
from pathlib import Path

REQUIRED = set(range(84, 139))
CRITERIA = {"S1.1", "S1.2", "S1.3", "S1.4"}
TARGETS = {"native-debug", "native-release", "browser-sealed"}
ROLE_KINDS = {"semantic-comparison", "criteria-and-predecessors", "artifact-provenance"}
LOCKS = {"Cargo.lock": "cargoLockSha256", "bun.lock": "bunLockSha256",
         "rust-toolchain.toml": "rustToolchainConfigSha256"}
FIXTURE = "wasm010-core026-portable-history"
ROOT = Path(__file__).resolve().parents[1]
EVIDENCE = ROOT / "docs/quality/evidence/sqa-s1"


class Hold(ValueError):
    """Missing, stale, incomplete or conflicting required evidence."""


def need(condition, reason):
    if not condition:
        raise Hold(reason)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def pin(data):
    return {"bytes": len(data), "sha256": sha(data)}


def load(path):
    need(path.is_file(), "required-file-missing")
    return json.loads(path.read_bytes())


def git_reader(repo):
    @functools.lru_cache(maxsize=None)
    def git(*args):
        return subprocess.check_output(["git", "-C", str(repo), *args], stderr=subprocess.PIPE)
    return git


def blob(git, revision, path):
    value = git("ls-tree", revision, "--", path).decode().strip()
    return value.split("\t")[0].split()[2] if value else None


def artifact_pin(git, row, candidate):
    data = git("show", row["revision"] + ":" + row["path"])
    need(pin(data) == {"bytes": row["bytes"], "sha256": row["sha256"]}, "historical-file-pin")
    if "atFinalMatches" in row:
        need((blob(git, row["revision"], row["path"]) == blob(git, candidate, row["path"]))
             == row["atFinalMatches"], "historical-later-change-pin")


def check_pr(git, row, candidate):
    merge, topic, parent = (row[k] for k in ("mergeRevision", "reviewedTopic", "firstParent"))
    need(row["observedMergedInto"] == "main", "wrong-merge-target")
    need(git("show", "-s", "--format=%P", merge).decode().split() == [parent, topic],
         "normal-merge-parents")
    need(git("show", "-s", "--format=%T", merge).decode().strip() == row["mergeTree"]
         and git("show", "-s", "--format=%T", topic).decode().strip() == row["topicTree"],
         "normal-merge-tree")
    git("merge-base", "--is-ancestor", merge, candidate)
    names = sorted(git("diff", "--name-only", "--no-renames", "-z", parent, merge).decode()
                   .split("\0")[:-1])
    records = [[path, blob(git, topic, path), blob(git, merge, path), blob(git, candidate, path)]
               for path in names]
    different = [r[0] for r in records if r[1] != r[2]]
    later = [r[0] for r in records if r[2] != r[3]]
    need(different == row["topicMergeDifferences"] and (not different) == row["topicMergePathsExact"],
         "topic-merge-difference")
    need(not different or row.get("topicMergeDifferenceReview"), "unreviewed-topic-merge-difference")
    need(later == row["laterChangedPaths"] and len(records) == row["acceptedPathCount"]
         and len(records) - len(later) == row["unchangedPathCount"], "later-path-inventory")
    need(sha(json.dumps(records, ensure_ascii=False, separators=(",", ":")).encode())
         == row["acceptedAndFinalPathInventorySha256"], "accepted-current-source-inventory")
    return len(records), len(later)


def predecessors(git, ledger, candidate, tree):
    need(ledger["candidateRevision"] == candidate and ledger["candidateTree"] == tree,
         "stale-predecessor-candidate")
    rows = ledger["predecessors"]
    need(len(rows) == 55 and {row["issue"] for row in rows} == REQUIRED and
         len({row["ticket"] for row in rows}) == 55 and
         ledger["requiredPredecessorCount"] == ledger["liveClosedCompletedCount"] == 55,
         "required-predecessors-missing-or-duplicate")
    total = changed = 0
    changed_paths = set()
    for row in rows:
        need((row["liveState"], row["stateReason"]) == ("closed", "completed"),
             "required-predecessor-not-completed")
        need(row["historicalObservation"] and row["currentEvidenceRule"] and
             row["acceptedPr"]["url"] and row["acceptedPr"]["observedPrBodySha256"],
             "missing-historical-review")
        n, c = check_pr(git, row["acceptedPr"], candidate)
        total += n
        changed += c
        changed_paths.update(row["acceptedPr"]["laterChangedPaths"])
        for p in row["acceptedReceiptPins"]:
            artifact_pin(git, p, candidate)
    correction = ledger["releaseCorrection"]
    need(correction["number"] == 904, "missing-release-correction")
    check_pr(git, correction, candidate)
    changed_paths.update(correction["laterChangedPaths"])
    owners = ledger["laterChangeOwners"]
    need(len(owners) == len(changed_paths) and {r["path"] for r in owners} == changed_paths,
         "later-change-owner-missing")
    known = {r["acceptedPr"]["mergeRevision"] for r in rows} | {correction["mergeRevision"]}
    for r in owners:
        last = git("log", "--first-parent", "-1", "--format=%H", candidate, "--", r["path"]).decode().strip()
        need(last == r["lastAcceptedRevision"] and
             (last in known or (r["path"] == "docs/README.md" and r["issue"] is None and
                               r["pr"] == "https://github.com/Astraive/Solace/pull/910")),
             "later-change-owner-revision")
    for p in correction["acceptedReceiptPins"]:
        artifact_pin(git, p, candidate)
    for p in ledger["policyAndFixturePins"]:
        need(p["revision"] == candidate, "stale-policy-pin")
        artifact_pin(git, p, candidate)
    return {"requiredPredecessors": len(rows), "acceptedPaths": total, "laterChangedPaths": changed}


def files_in(evidence, folder):
    cache = {}
    for name, expected in evidence["files"].items():
        need(Path(name).name == name, "nonlocal-packet-path")
        path = folder / name
        need(path.is_file(), "required-packet-file-missing")
        data = path.read_bytes()
        need(pin(data) == expected, "packet-file-identity")
        cache[name] = data
    return cache


def current_evidence(git, ledger_path, evidence_path, override, candidate, tree):
    e = load(evidence_path)
    need(e["candidateRevision"] == candidate and e["candidateTree"] == tree, "stale-runtime-candidate")
    need(e["predecessorLedger"] == pin(ledger_path.read_bytes()), "predecessor-ledger-identity")
    need(e["checker"] == pin(Path(__file__).read_bytes()), "checker-source-identity")
    # Check externally selected browser identity before checking the packet's claimed status.
    selected = override or evidence_path.parent / "browser-run-receipt.json"
    b = load(selected)
    need(b.get("sourceRevision") == candidate and b.get("sourceTree") == tree,
         "stale-browser-source")
    packet = files_in(e, evidence_path.parent)
    need(selected.read_bytes() == packet["browser-run-receipt.json"], "browser-receipt-identity")
    j = lambda name: json.loads(packet[name])
    raw = gzip.decompress(packet["sealed-actual-observation.json.gz"])
    ordinary = gzip.decompress(packet["ordinary-actual-observation.json.gz"])
    need(b.get("actualStatus") == "Pass" and b.get("browserExecuted") is True and
         b.get("identityUnchanged") is True and b.get("sandboxActualArgsVerified") is True and
         b.get("fixtureId") == FIXTURE and b.get("fixtureRevision") == 1,
         "browser-runtime-incomplete")
    need(pin(git("show", candidate + ":tests/fixtures/wasm/parity-v1/inputs-v1.json"))["sha256"]
         == b["inputManifestSha256"], "fixture-manifest-identity")
    for p in b["inputPins"]:
        need(Path(p["path"]).name == p["path"] and
             pin(git("show", candidate + ":tests/fixtures/wasm/parity-v1/" + p["path"])) ==
             {"bytes": p["bytes"], "sha256": p["sha256"]}, "runtime-input-pin")
    for p in b["procedurePins"]:
        need(pin(git("show", candidate + ":" + p["path"])) == {"bytes": p["bytes"], "sha256": p["sha256"]},
             "runtime-procedure-pin")
    need(len(b["inputPins"]) == 15 and len(b["procedurePins"]) == 15, "fixture-procedure-coverage")
    for target, data in (("sealed", raw), ("ordinary", ordinary)):
        r = b["targets"][target]
        need(r["actualStatus"] == "Pass scoped observed execution" and r["allRequestsLocal"] is True and
             r["pageErrorCount"] == r["consoleCount"] == 0 and
             pin(data) == {"bytes": r["observationBytes"], "sha256": r["observationSha256"]},
             "browser-target-observation")
        a = b["artifactIdentities"][target]
        producer = j(target + "-producer.json")["observedSanitized"]
        approved = j(target + "-approved.json")
        need(a["sourceRevision"] == producer["sourceRevision"] == candidate and
             a["sourceTree"] == producer["sourceTree"] == tree and
             producer["status"] == "Pass" and producer["browserRuntimeStatus"] == "Not run",
             "producer-runtime-source-identity")
        need(a["buildPairId"] == producer["buildPairId"] == approved["manifest"]["buildPairId"] and
             a["manifestSha256"] == producer["manifestSha256"] == approved["manifestSha256"] and
             a["approvedRecordSha256"] == producer["expectedRecordSha256"] ==
             sha(packet[target + "-approved.json"]) and
             a["manifestSha256"] == sha(packet[target + "-manifest.json"]) and
             approved["manifestSizeBytes"] == len(packet[target + "-manifest.json"]) and
             approved["manifest"] == j(target + "-manifest.json"), "approved-artifact-binding")
        flags = a["cargoFlags"]
        need(flags == approved["manifest"]["buildInputs"]["cargoFlags"] and
             "boundary-cost-verification" not in flags and
             ("parity-verification" in flags) == (target == "sealed") and
             a["sealedExportDeclarations"] == (target == "sealed"), "artifact-scope-features")
        need(len(producer["artifacts"]) == 8 and len(a["artifacts"]) == 6 and
             [{k: v[k] for k in ("kind", "sizeBytes", "sha256")} for v in producer["artifacts"][:6]]
             == a["artifacts"] and len(producer["lockedArchives"]) == 20 and
             all(step["exitCode"] == 0 for step in producer["steps"]), "producer-artifact-role-identity")
        for path, key in LOCKS.items():
            need(b[key] == producer[key] == sha(git("show", candidate + ":" + path)), "runtime-lock-identity")
    need(b["artifactIdentities"]["sealed"]["buildPairId"] != b["artifactIdentities"]["ordinary"]["buildPairId"]
         and len(b["matchedCommonSteps"]) == 9, "distinct-artifact-common-coverage")
    actual = json.loads(raw)
    need(len(actual["steps"]) == 21 and actual["fixtureRevision"] == 1 and
         actual["fixtureId"] == FIXTURE, "actual-sealed-coverage")
    native = j("native-parity-summary.json")
    need(native["identity"]["revision"] == candidate and native["identity"]["tree"] == tree and
         native["status"] == "Pass" and native["sourceToolLockUnchanged"] is True and
         native["nativeDebugReleaseByteEqual"] is True and native["target"] == "x86_64-unknown-linux-gnu",
         "native-source-execution")
    need(len(native["profiles"]) == 2 and len(native["lockedArchives"]) == 20, "native-profiles-or-locks")
    for profile, opt in (("debug", "0"), ("release", "3")):
        n = j("native-" + profile + "-receipt.json")
        log = gzip.decompress(packet["native-" + profile + "-test.stdout.gz"])
        marker = b"PARITY_ACTUAL_V1 "
        lines = [line.split(marker, 1)[1] for line in log.splitlines() if marker in line]
        need(log.count(marker) == 1, "native-observation-marker")
        entry = next(v for v in native["profiles"] if v["profile"] == profile)
        need(n["status"] == "Pass" and n["actualTestCount"] == 1 and n["actualSteps"] == 21 and
             n["actualBuildProcess"]["exitCode"] == n["actualTestProcess"]["exitCode"] == 0 and
             n["compilerArtifact"]["profile"]["opt_level"] == opt and
             n["compilerArtifact"]["features"] == ["parity-verification"] and
             n["sourceToolLockArtifactUnchanged"] is True and n["actualObservation"] == pin(raw) and
             n["actualTestProcess"]["stdout"] == pin(log) and lines == [raw] and
             entry["receipt"] == pin(packet["native-" + profile + "-receipt.json"]) and
             entry["artifact"] == n["artifact"], "native-profile-observation")
    for path in LOCKS:
        need(native["identity"]["locks"][path] == pin(git("show", candidate + ":" + path)), "native-lock")
    identity = b["artifactIdentities"]["ordinary"]
    for name in ("exchange", "lifetime"):
        x = j(name + "-browser-run-receipt.json")
        need(x["sourceRevision"] == candidate and x["buildPairId"] == identity["buildPairId"] and
             x["manifestSha256"] == identity["manifestSha256"] and x["actualStatus"] == "Pass" and
             x["sandboxActualArgsVerified"] is True, "current-ordinary-risk-control")
        if name == "exchange":
            need(len(x["observations"]) == 6 and all(v["allRequestsLocal"] and not v["console"] and
                 not v["pageErrors"] for v in x["observations"]), "exchange-coverage")
        else:
            need(x["sourceTree"] == tree and x["browserExecuted"] is True and x["identityUnchanged"] is True and
                 x["observation"]["allRequestsLocal"] and x["observation"]["pageErrorCount"] ==
                 x["observation"]["consoleCount"] == 0, "lifetime-coverage")
    for name, code in (("missing", "artifact-missing"), ("mismatch", "expected-record-shape")):
        n = j("negative-" + name + "-browser-run-receipt.json")
        need(n["actualStatus"] == "Not run" and n["failureCode"] == code and
             not n.get("browserExecuted") and all(v == {"actualStatus": "Not run"}
             for v in n["targets"].values()), "artifact-refusal-control")
        counts = {kind: sum(x["result"]["kind"] == kind for x in actual["steps"])
              for kind in ("changed", "replay", "rejected", "empty-history", "no-change")}
    need(counts == {"changed": 5, "replay": 7, "rejected": 4, "empty-history": 2,
                    "no-change": 3}, "sealed-step-result-counts")
    need(all(x["before"] == x["after"] for x in actual["steps"]
             if x["result"]["kind"] in ("rejected", "empty-history")), "sealed-noncommit-mutated")
    ordinary_observation = json.loads(ordinary)
    need(len(ordinary_observation["steps"]) == 9 and
         ordinary_observation["fixtureId"] == FIXTURE and
         ordinary_observation["actualLiveAfterTeardown"] == 0, "ordinary-comparable-coverage")
    expected_hash = sha(git("show", candidate + ":tests/editor/wasm010-parity/expected-v1.json"))
    selected = j("qa-selected-review.json")
    for profile in ("debug", "release"):
        report = j("qa-paired-" + profile + ".json")
        binding = report["browserBinding"]
        need(report["comparisonStatus"] == "Pass" and report["exactBoth"] is True and
             report["fixtureSha256"] == expected_hash and binding["sourceRevision"] == candidate and
             binding["sourceTree"] == tree and binding["receiptSha256"] ==
             sha(packet["browser-run-receipt.json"]) and binding["commonSteps"] == 9 and
             binding["sealedPairId"] == b["artifactIdentities"]["sealed"]["buildPairId"] and
             binding["ordinaryPairId"] == identity["buildPairId"] and
             all(report[t]["status"] == "Pass" and report[t]["steps"] == 21 and
                 report[t]["ordinary"] == 5 and report[t]["specializedReplay"] == 7 and
                 report[t]["qa007Records"] == 14 and report[t]["exchange"] == "Pass" and
                 report[t]["sha256"] == sha(raw) for t in ("native", "browser")),
             "independent-qa-comparison")
        need(selected["pairedReports"][profile] == pin(packet["qa-paired-" + profile + ".json"]),
             "selected-review-pair-binding")
    need(selected["status"] == "Pass" and selected["actualBrowserRunReceipt"] ==
         pin(packet["browser-run-receipt.json"]) and
         selected["actualTargetRaw"] == {**{k: pin(raw) for k in
         ("nativeDebug", "nativeRelease", "sealedBrowser")}, "ordinaryBrowser": pin(ordinary)} and
         [(v["id"], v["status"]) for v in selected["selectedCases"]] ==
         [("replace-and-format", "Pass"), ("failed-staged-duplicate", "Pass")],
         "selected-independent-review")
    drift = selected["disposableActualCopyCalibrations"]
    need(len(drift) == 3 and all(v["status"] == "Pass" for v in drift) and
         [v["actualMismatch"]["field"] for v in drift] ==
         ["after.document.blocks.P3.markRuns[1].marks.length", "after.selection.anchor.byteOffset",
          "result.refusal.class"], "selected-actual-copy-calibration")
    calibration = [json.loads(line) for line in packet["qa-companion-calibration.jsonl"].splitlines()]
    need(len(calibration) == 14 and len({v["calibration"] for v in calibration}) == 14 and
         all(v["status"] == "Pass" for v in calibration), "companion-actual-copy-calibration")
    registry = [json.loads(line) for line in packet["qa-registry.jsonl"].splitlines()]
    need(len(registry) == 5 and {v["target"] for v in registry[:3]} ==
         {"rust-native-debug", "rust-native-release", "sandboxed-chromium-wasm010-sealed-verification"} and
         all(v["admission"] == "Pass" and [(f["id"], f["revision"], f["inputs"])
             for f in v["fixtures"]] == [(FIXTURE, 1, 7), ("wasm010-core026-command-frames", 1, 14)]
             for v in registry[:3]) and [v["admissionCode"] for v in registry[3:]] ==
         ["digest-mismatch", "target-mismatch"] and all(v["status"] == "Pass" for v in registry[3:]),
         "shared-fixture-admissions")
    need(j("qa-missing-receipt-comparison.json")["comparisonStatus"] == "Not run" and
         packet["qa-missing-receipt-comparison.exit"].strip() == b"1", "missing-browser-comparator-control")
    need(packet["qa-source-before.txt"] == packet["qa-source-after.txt"] and
         packet["qa-source-before.txt"].splitlines()[:2] == [candidate.encode(), tree.encode()],
         "qa-source-preservation")
    need(j("workspace-graph-pinned.json")["status"] == "Pass" and
         j("workspace-graph-pinned.json")["violations"] == [] and
         j("workspace-graph.json")["status"] == "Fail", "current-static-graph")
    return e


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo", type=Path, default=ROOT)
    p.add_argument("--candidate", required=True, help="Independently chosen exact full reviewed Git revision")
    p.add_argument("--predecessors", type=Path, default=ROOT / "docs/quality/sqa-s1-predecessors-v1.json")
    p.add_argument("--evidence", type=Path, default=EVIDENCE / "qualification-v1.json")
    p.add_argument("--browser-receipt", type=Path, help="Explicit browser receipt for calibration")
    p.add_argument("--predecessors-only", action="store_true")
    a = p.parse_args()
    try:
        need(__debug__, "optimized-python-refused")
        need(re.fullmatch("[0-9a-f]{40}", a.candidate), "candidate-full-revision-required")
        git = git_reader(a.repo)
        need(git("rev-parse", a.candidate).decode().strip() == a.candidate, "candidate-revision")
        tree = git("show", "-s", "--format=%T", a.candidate).decode().strip()
        report = predecessors(git, load(a.predecessors), a.candidate, tree)
        if a.predecessors_only:
            print(json.dumps({"auditStatus": "Pass", "gateDecision": "Hold",
                  "reason": "predecessor-only-no-runtime-or-owner-decision", **report}, sort_keys=True))
            return 0
        e = current_evidence(git, a.predecessors, a.evidence, a.browser_receipt, a.candidate, tree)
        # Final independent semantic and target coverage checks are below, before any
        # eligible decision. This script never grants project-owner authority.
        need(len(e["criterionTargets"]) == 12 and {(r["criterion"], r["target"])
             for r in e["criterionTargets"]} == {(c, t) for c in CRITERIA for t in TARGETS}
             and all(r["status"] == "Pass" and r["reviewEvidence"] and
                 set(r["reviewEvidence"]) <= set(e["files"]) and
                 set(r["reviewerRoles"]) == ROLE_KINDS for r in e["criterionTargets"]),
             "required-criterion-target-missing")
        need(len(e["independentReviews"]) == 3 and {r["role"] for r in e["independentReviews"]} == ROLE_KINDS and
             len({r["reviewer"] for r in e["independentReviews"]}) == len(ROLE_KINDS) and
             all(r["status"] == "Pass" and r["reviewedRevision"] == a.candidate and
                 r["reviewedTree"] == tree and r["reviewEvidence"] and
                 set(r["reviewEvidence"]) <= set(e["files"]) and r["scope"] and
                 r["reviewedDateUtc"] and isinstance(r["reviewer"], str) and
                 r["reviewer"].strip() and r["reviewer"].lower() not in
                 {"pending", "unknown", "placeholder", "not run", "reviewer"}
                 for r in e["independentReviews"]), "independent-review-missing")
        owner = e["ownerDecision"]
        need(owner["state"] == "Accepted for named S1 synthetic scope" and
             owner["scopeApprovalExplicit"] is True and owner["decisionMaker"] == "Jarvis" and
             owner["delegatedOwnerRole"] and owner["authorizationBasis"] and owner["decisionDateUtc"] and
             owner["reviewedRevision"] == a.candidate and owner["reviewedTree"] == tree and
             owner["fixtureId"] == FIXTURE and owner["fixtureRevision"] == 1 and
             set(owner["mandatoryCriteria"]) == CRITERIA and set(owner["mandatoryTargets"]) == TARGETS and
             set(owner["independentReviewerRoles"]) == ROLE_KINDS and
             owner["ordinarySupplemental"] == {"commonSteps": 9, "exchangeCases": 6, "lifetimeCases": 1} and
             owner["ordinaryPublicHistory"] == "Not exposed / Not measured" and
             owner["outOfScopeExclusionsApproved"] is True and owner["releaseOrDeploymentAuthorized"] is False,
             "owner-scoped-decision-missing-or-inconsistent")
        print(json.dumps({"auditStatus": "Pass", "gateDecision": owner["state"],
                          "candidateRevision": a.candidate, "criterionTargets": 12, **report}, sort_keys=True))
        return 0
    except (Hold, KeyError, ValueError, OSError, TypeError, StopIteration, subprocess.CalledProcessError) as err:
        # Never include imported document, untrusted raw values or paths in the refusal.
        reason = str(err) if isinstance(err, Hold) else "invalid-or-incomplete-evidence"
        print(json.dumps({"auditStatus": "Not admitted", "gateDecision": "Hold", "reason": reason}, sort_keys=True))
        return 4


if __name__ == "__main__":
    raise SystemExit(main())
