//! Actual native codec-cost child; one selected stage per timed process.
//! Receipt driver prepares independently pinned raw v1 fixture, not product output.
#[path = "codec_cost/fixture.rs"]
mod fixture;
use fixture::{Fixture, ObservedModel, Pin, pin};
use sha2::{Digest, Sha256};
use solace_codec::{
    decode::{DecodedEnvelope, decode_snapshot},
    encode::{EncodeTarget, encode_snapshot},
};
use solace_core::{Revision, block_schema::SchemaBoundSnapshot};
use std::{env, fs, path::Path, process::ExitCode, time::Instant};

fn digest(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(&mut out, "{byte:02x}").unwrap();
    }
    out
}

fn fixture_bytes(path: &Path, pin: Pin) -> Result<(Vec<u8>, String), &'static str> {
    let metadata = fs::metadata(path).map_err(|_| "fixture-unavailable")?;
    if !metadata.is_file() || metadata.len() != pin.bytes as u64 {
        return Err("fixture-mismatch");
    }
    // Bounded exact fixture, not an open-ended input read.
    let source = fs::read(path).map_err(|_| "fixture-unavailable")?;
    let sha = digest(&source);
    if source.len() != pin.bytes || sha != pin.sha {
        return Err("fixture-mismatch");
    }
    Ok((source, sha))
}

fn compare_exact(actual: &[u8], expected: &[u8]) -> Result<(), &'static str> {
    if actual == expected {
        Ok(())
    } else {
        Err("round-trip-oracle-mismatch")
    }
}

struct Memory {
    rss: u64,
    hwm: u64,
}
fn memory() -> Result<Memory, &'static str> {
    let status = fs::read_to_string("/proc/self/status").map_err(|_| "memory-unavailable")?;
    let field = |name: &str| {
        status
            .lines()
            .find_map(|line| {
                let rest = line.strip_prefix(name)?;
                let mut words = rest.split_whitespace();
                let value = words.next()?.parse::<u64>().ok()?;
                (value > 0 && words.next() == Some("kB") && words.next().is_none()).then_some(value)
            })
            .ok_or("memory-unavailable")
    };
    Ok(Memory {
        rss: field("VmRSS:")?,
        hwm: field("VmHWM:")?,
    })
}
fn known(result: DecodedEnvelope<'_>) -> Result<std::sync::Arc<SchemaBoundSnapshot>, &'static str> {
    if let DecodedEnvelope::Editable(value) = result {
        Ok(value.into_snapshot())
    } else {
        Err("unexpected-inspection-only")
    }
}

struct Witness {
    model: ObservedModel,
    portable_sha: String,
    output_sha: String,
    bytes: usize,
    elapsed: u128,
    before: Memory,
    after: Memory,
}
fn encode_case(
    profile: &str,
    size: usize,
    warm: bool,
    path: &Path,
    expected: Pin,
) -> Result<Witness, &'static str> {
    let recipe = Fixture::new(profile, size);
    let (golden, portable_sha) = fixture_bytes(path, expected)?;
    let r1 = Revision::initial().checked_next().unwrap();
    if warm {
        let snapshot = recipe.admit();
        recipe.verify(&snapshot, r1);
        let previous =
            encode_snapshot(&snapshot, EncodeTarget::v1()).map_err(|_| "warmup-encode-refused")?;
        compare_exact(&previous, &golden)?;
        recipe.verify(&snapshot, r1);
        // No decode call in warmup, and no warmup snapshot/output is reused.
    }
    let snapshot = recipe.admit();
    recipe.verify(&snapshot, r1);
    let before = memory()?;
    let start = Instant::now();
    let result = encode_snapshot(&snapshot, EncodeTarget::v1());
    let elapsed = start.elapsed().as_nanos();
    let after = memory()?;
    let output = result.map_err(|_| "encode-refused")?;
    compare_exact(&output, &golden)?;
    let model = recipe.verify(&snapshot, r1);
    let restored = known(decode_snapshot(&output).map_err(|_| "post-encode-decode-refused")?)?;
    recipe.verify(&restored, Revision::initial());
    let output_sha = digest(&output);
    Ok(Witness {
        model,
        portable_sha,
        output_sha,
        bytes: output.len(),
        elapsed,
        before,
        after,
    })
}
fn decode_case(
    profile: &str,
    size: usize,
    warm: bool,
    path: &Path,
    expected: Pin,
) -> Result<Witness, &'static str> {
    let recipe = Fixture::new(profile, size);
    if warm {
        let (old, _) = fixture_bytes(path, expected)?;
        let previous = known(decode_snapshot(&old).map_err(|_| "warmup-decode-refused")?)?;
        recipe.verify(&previous, Revision::initial());
        // No encode call in warmup, and fresh identical bytes loaded below.
    }
    let (golden, portable_sha) = fixture_bytes(path, expected)?;
    let before = memory()?;
    let start = Instant::now();
    let result = decode_snapshot(&golden);
    let elapsed = start.elapsed().as_nanos();
    let after = memory()?;
    let decoded = known(result.map_err(|_| "decode-refused")?)?;
    let model = recipe.verify(&decoded, Revision::initial());
    let output =
        encode_snapshot(&decoded, EncodeTarget::v1()).map_err(|_| "post-decode-encode-refused")?;
    compare_exact(&output, &golden)?;
    let output_sha = digest(&output);
    Ok(Witness {
        model,
        portable_sha,
        output_sha,
        bytes: golden.len(),
        elapsed,
        before,
        after,
    })
}

fn calibration(path: &Path) -> Result<(), &'static str> {
    // Legitimate actual output and a deliberately wrong independent literal
    // exercise the identical comparator. No timing result from this control.
    let expected = pin("plain", 1000).unwrap();
    let (mut altered, _) = fixture_bytes(path, expected)?;
    let snapshot = Fixture::new("plain", 1000).admit();
    let actual =
        encode_snapshot(&snapshot, EncodeTarget::v1()).map_err(|_| "calibration-encode-refused")?;
    compare_exact(&actual, &altered)?;
    let offset = altered
        .windows(5)
        .position(|w| w == b"Entry")
        .ok_or("calibration-no-token")?;
    altered[offset] = b'e';
    if compare_exact(&actual, &altered) != Err("round-trip-oracle-mismatch") {
        return Err("calibration-failed");
    }
    println!(
        "actual-encode-altered-oracle\t{}\t{}\t{}\tround-trip-oracle-mismatch\tRefused",
        offset,
        digest(&actual),
        digest(&altered)
    );
    Ok(())
}

fn run(args: Vec<String>) -> Result<(), &'static str> {
    if args.len() == 2 && args[0] == "--calibrate" {
        return calibration(Path::new(&args[1]));
    }
    let [profile, size, stage, mode, path] = args.as_slice() else {
        return Err("invalid-case-arguments");
    };
    let size = size
        .parse::<usize>()
        .map_err(|_| "invalid-case-arguments")?;
    let expected = pin(profile, size).ok_or("unregistered-fixture")?;
    let warm = match mode.as_str() {
        "cold" => false,
        "warm" => true,
        _ => return Err("invalid-case-arguments"),
    };
    let witness = match stage.as_str() {
        "encode" => encode_case(profile, size, warm, Path::new(path), expected)?,
        "decode" => decode_case(profile, size, warm, Path::new(path), expected)?,
        _ => return Err("invalid-case-arguments"),
    };
    if witness.elapsed == 0 || witness.output_sha != expected.sha || witness.bytes != expected.bytes
    {
        return Err("invalid-observation");
    }
    println!(
        "{profile}\t{}\t{stage}\t{mode}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\tPass",
        witness.model.size,
        witness.portable_sha,
        witness.output_sha,
        witness.bytes,
        witness.model.text_bytes,
        witness.model.mark_runs,
        witness.elapsed,
        witness.before.rss,
        witness.after.rss,
        witness.after.hwm
    );
    Ok(())
}
fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::FAILURE
        }
    }
}
