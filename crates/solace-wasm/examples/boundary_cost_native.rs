//! One fresh optimized native boundary-control attempt. Real owner calls
//! only, fixed independently authored synthetic files, no external input.
use solace_codec::{
    encode::EncodeTarget,
    import_preview::{Coverage, PreviewOutcome, SourceDigestStatus},
};
use solace_wasm::{
    boundary_cost::{Tag, clock_ms, drain, measure},
    handles::{HandleKey, HandleRegistry},
};
use std::{env, fmt::Write, fs, path::Path};

const CHUNK: usize = 1_048_576;
const SIZES: [usize; 3] = [1000, 10000, 50000];

#[derive(Clone, Copy)]
enum Scenario {
    Edit,
    Snapshot,
    ColdOpen,
    WarmOpen,
}
impl Scenario {
    fn parse(s: &str) -> Self {
        match s {
            "edit" => Self::Edit,
            "snapshot" => Self::Snapshot,
            "cold-open" => Self::ColdOpen,
            "warm-open" => Self::WarmOpen,
            _ => panic!("unregistered-scenario"),
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Edit => "edit",
            Self::Snapshot => "snapshot",
            Self::ColdOpen => "cold-open",
            Self::WarmOpen => "warm-open",
        }
    }
}
struct Row {
    stage: &'static str,
    start: f64,
    end: f64,
    raw: Vec<f64>,
}
#[derive(Default)]
struct Calls {
    selected: bool,
    rows: Vec<Row>,
    selected_inputs: Vec<usize>,
    selected_outputs: Vec<usize>,
}
impl Calls {
    fn call<T>(&mut self, stage: &'static str, tags: &[Tag], owner: impl FnOnce() -> T) -> T {
        assert_eq!(drain().unwrap(), [1.0, 0.0, 0.0], "stale-probe");
        let start = clock_ms();
        let result = owner();
        let end = clock_ms();
        let raw = drain().expect("probe-unavailable");
        assert!(start.is_finite() && end.is_finite() && end >= start);
        assert_eq!(&raw[..3], &[1.0, 0.0, tags.len() as f64], "probe-tag-count");
        assert_eq!(raw.len(), 3 + tags.len() * 3);
        let mut previous = start;
        for (v, tag) in raw[3..].as_chunks::<3>().0.iter().zip(tags) {
            assert_eq!(v[0], f64::from(*tag as u8));
            assert!(
                v[1].is_finite()
                    && v[2].is_finite()
                    && previous <= v[1]
                    && v[1] <= v[2]
                    && v[2] <= end,
                "invalid-probe-interval"
            );
            previous = v[2];
        }
        if self.selected {
            self.rows.push(Row {
                stage,
                start,
                end,
                raw,
            });
        }
        result
    }
}

struct Fixture {
    size: usize,
    portable: Vec<u8>,
    edited_portable: Vec<u8>,
    snapshot: Vec<u8>,
    edited_snapshot: Vec<u8>,
    command: Vec<u8>,
    response: Vec<u8>,
}
fn read_exact(dir: &Path, name: String, maximum: usize) -> Vec<u8> {
    let p = dir.join(name);
    let m = fs::symlink_metadata(&p).expect("fixture-unavailable");
    assert!(m.is_file() && !m.is_symlink() && m.len() <= maximum as u64);
    fs::read(p).expect("fixture-unavailable")
}
impl Fixture {
    fn load(dir: &Path, size: usize) -> Self {
        assert!(SIZES.contains(&size), "unregistered-fixture");
        let portable = read_exact(dir, format!("portable-rich-{size}.json"), 8_388_608);
        let edited_portable =
            read_exact(dir, format!("portable-edited-rich-{size}.json"), 8_388_608);
        let snapshot = read_exact(dir, format!("snapshot-initial-rich-{size}.bin"), 4_194_304);
        let edited_snapshot =
            read_exact(dir, format!("snapshot-edited-rich-{size}.bin"), 4_194_304);
        let command = read_exact(dir, format!("edit-rich-{size}.bin"), 1024);
        let response = read_exact(dir, format!("response-rich-{size}.bin"), 1024);
        assert_eq!(edited_portable.len(), portable.len() + 1);
        assert_eq!(edited_snapshot.len(), snapshot.len() + 1);
        assert_eq!(&snapshot[..4], b"SPS1");
        assert_eq!(&edited_snapshot[..4], b"SPS1");
        assert_eq!(&command[..4], b"SDP1");
        assert_eq!(&response[..4], b"SCP1");
        Self {
            size,
            portable,
            edited_portable,
            snapshot,
            edited_snapshot,
            command,
            response,
        }
    }
    fn document(&self) -> String {
        format!("doc-bench-rich-{}", self.size)
    }
}
fn context(r: &HandleRegistry, h: &HandleKey, f: &Fixture, rev: u64) {
    let c = r.dispatch_context(h).expect("context-unavailable");
    assert_eq!(c.stamp(), 1);
    assert_eq!(c.context().document_id.as_str(), f.document());
    assert_eq!(c.context().schema_identity.id(), "solace.review-core");
    assert_eq!(c.context().schema_identity.version(), 1);
    assert_eq!(c.context().validation_profile, "core-validation-v1");
    assert_eq!(
        u64::from_le_bytes(c.context().base_revision.bridge_v1_bytes()),
        rev
    );
}
fn initialize(c: &mut Calls) -> HandleRegistry {
    c.call("init", &[Tag::RegistryNew], || {
        measure(Tag::RegistryNew, HandleRegistry::new)
    })
}
fn open(c: &mut Calls, r: &mut HandleRegistry, f: &Fixture) -> HandleKey {
    let total = u32::try_from(f.portable.len()).unwrap();
    let upload = c.call(
        "begin-import",
        &[Tag::BeginImport, Tag::TransferTotal],
        || {
            let t = measure(Tag::BeginImport, || {
                r.begin_import(Some(EncodeTarget::v1()), total)
            })
            .expect("begin-import");
            let res = measure(Tag::TransferTotal, || r.transfer_info(&t)).expect("transfer-info");
            assert_eq!(res.total, total);
            assert!(res.context.is_none() && res.stamp.is_none());
            t
        },
    );
    for (index, source) in f.portable.chunks(CHUNK).enumerate() {
        c.call("push-import-chunk", &[Tag::PushImportChunk], || {
            measure(Tag::PushImportChunk, || {
                r.push_import_chunk(&upload, u32::try_from(index).unwrap(), source)
            })
            .expect("push-import")
        });
        if c.selected {
            c.selected_inputs.push(source.len());
        }
    }
    let preview = c.call("preview-import", &[Tag::PreviewImport], || {
        measure(Tag::PreviewImport, || r.preview_import(&upload)).expect("preview-import")
    });
    // Preview inspection is outside the timed owner call.
    assert_eq!(preview.outcome, PreviewOutcome::ValidatedCompatible);
    assert_eq!(preview.coverage, Coverage::Complete);
    assert_eq!(preview.digest_status, SourceDigestStatus::NotComputed);
    assert_eq!(preview.source_byte_length, f.portable.len());
    assert_eq!(preview.finding_count, 0);
    assert!(
        preview.pending_known && preview.diagnostic.is_none() && preview.report_limit.is_none()
    );
    assert_eq!(r.live_count(), 0, "preview-admitted-document");
    let handle = c.call("accept-import", &[Tag::AcceptImport], || {
        measure(Tag::AcceptImport, || r.accept_import(&upload)).expect("accept-import")
    });
    assert_eq!(r.live_count(), 1);
    context(r, &handle, f, 0);
    handle
}

fn expected_control(f: &Fixture, rev: u64) -> Vec<u8> {
    // Exact fixed context independently derived from documented SDA1;
    // no observed bytes supply the expected scope or version.
    let mut body = 1u64.to_le_bytes().to_vec();
    let mut ident = |s: &str| {
        body.extend_from_slice(&u16::try_from(s.len()).unwrap().to_le_bytes());
        body.extend_from_slice(s.as_bytes());
    };
    ident(&f.document());
    ident("solace.review-core");
    body.extend_from_slice(&1u32.to_le_bytes());
    for s in ["core-validation-v1", "uax29-17.0.0-default-egc"] {
        body.extend_from_slice(&u16::try_from(s.len()).unwrap().to_le_bytes());
        body.extend_from_slice(s.as_bytes());
    }
    body.extend_from_slice(&rev.to_le_bytes());
    body.extend_from_slice(&rev.to_le_bytes());
    let mut result = b"SDA1\x01\x02".to_vec();
    result.extend_from_slice(&u16::try_from(body.len() + 8).unwrap().to_le_bytes());
    result.extend(body);
    result
}
#[derive(Clone, Copy)]
enum Output {
    Snapshot,
    Portable,
}
fn capture(
    c: &mut Calls,
    r: &mut HandleRegistry,
    h: &HandleKey,
    f: &Fixture,
    rev: u64,
    kind: Output,
) -> Vec<u8> {
    let (expected, tag, stage) = match (kind, rev) {
        (Output::Snapshot, 0) => (&f.snapshot, Tag::BeginSnapshot, "begin-snapshot"),
        (Output::Snapshot, 1) => (&f.edited_snapshot, Tag::BeginSnapshot, "begin-snapshot"),
        (Output::Portable, 0) => (&f.portable, Tag::BeginExport, "begin-export"),
        (Output::Portable, 1) => (&f.edited_portable, Tag::BeginExport, "begin-export"),
        _ => panic!("unregistered-output-revision"),
    };
    let transfer = c.call(
        stage,
        &[
            Tag::CheckHandle,
            tag,
            Tag::TransferTotal,
            Tag::TransferContext,
        ],
        || {
            measure(Tag::CheckHandle, || r.check_handle(h)).expect("check-handle");
            let t = match kind {
                Output::Snapshot => measure(tag, || r.begin_snapshot(h)),
                Output::Portable => measure(tag, || r.begin_export(h, Some(EncodeTarget::v1()))),
            }
            .expect("begin-output");
            let info = measure(Tag::TransferTotal, || r.transfer_info(&t)).expect("transfer-info");
            assert_eq!(info.total as usize, expected.len(), "capture-size");
            assert_eq!(info.stamp, Some(1));
            let control = measure(Tag::TransferContext, || r.transfer_context_control(&t))
                .expect("transfer-context");
            (t, control)
        },
    );
    let (transfer, control) = transfer;
    assert_eq!(control, expected_control(f, rev));
    let mut bytes = Vec::with_capacity(expected.len());
    for (index, pin) in expected.chunks(CHUNK).enumerate() {
        let chunk = c.call("read-chunk", &[Tag::ReadChunk], || {
            measure(Tag::ReadChunk, || {
                r.transfer_chunk(&transfer, u32::try_from(index).unwrap())
            })
            .expect("read-chunk")
        });
        assert_eq!(chunk, pin, "capture-chunk-mismatch");
        if c.selected {
            c.selected_outputs.push(chunk.len());
        }
        bytes.extend(chunk);
    }
    c.call("complete-transfer", &[Tag::FinishOutput], || {
        measure(Tag::FinishOutput, || r.finish_output(&transfer)).expect("finish-output")
    });
    // Verify complete independent literal BEFORE any genuine adoption.
    assert_eq!(bytes, *expected, "capture-body-mismatch");
    if matches!(kind, Output::Snapshot) {
        let acknowledged = c.call(
            "adopt-snapshot",
            &[Tag::CheckHandle, Tag::AdoptSnapshot],
            || {
                measure(Tag::CheckHandle, || r.check_handle(h)).expect("check-handle");
                measure(Tag::AdoptSnapshot, || r.adopt_snapshot(h, &transfer))
                    .expect("adopt-snapshot")
            },
        );
        assert_eq!(acknowledged, expected_control(f, rev));
    }
    context(r, h, f, rev);
    bytes
}

fn close(r: &mut HandleRegistry, h: &HandleKey) {
    r.close(h).expect("close");
    assert_eq!(r.live_count(), 0);
    r.teardown().expect("teardown");
    assert_eq!(r.live_count(), 0);
}

fn output(dir: &Path, name: &str, bytes: &[u8]) {
    fs::write(dir.join(name), bytes).expect("output-unavailable");
}
fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(
        args.len(),
        6,
        "usage: scenario size fixture-dir output-dir attempt-id"
    );
    let scenario = Scenario::parse(&args[1]);
    let size = args[2].parse().expect("size");
    let f = Fixture::load(Path::new(&args[3]), size);
    let dir = Path::new(&args[4]);
    assert!(!dir.exists(), "fresh-output");
    fs::create_dir(dir).expect("output-directory");
    let attempt = &args[5];
    assert!(
        !attempt.is_empty()
            && attempt.len() <= 64
            && attempt
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    );
    // Predeclared same clock calibration; no selected owner work yet.
    let mut prev = clock_ms();
    let mut positive = f64::INFINITY;
    let mut zero = 0;
    for _ in 0..512 {
        let next = clock_ms();
        assert!(prev.is_finite() && next.is_finite() && next >= prev);
        let delta = next - prev;
        if delta == 0.0 {
            zero += 1;
        } else {
            positive = positive.min(delta);
        }
        prev = next;
    }
    assert!(positive.is_finite() && positive > 0.0, "clock-unavailable");
    let mut c = Calls::default();
    if matches!(scenario, Scenario::WarmOpen) {
        let mut warm = initialize(&mut c);
        let warm_handle = open(&mut c, &mut warm, &f);
        // Disposable warmup completed actual exact source preview/accept
        // and context check; release it before a fresh selected owner.
        close(&mut warm, &warm_handle);
    }
    c.selected = matches!(scenario, Scenario::ColdOpen | Scenario::WarmOpen);
    let mut r = initialize(&mut c);
    let h = open(&mut c, &mut r, &f);
    c.selected = false;
    match scenario {
        Scenario::Edit => {
            // Exact source admission and fresh context already verified;
            // no hidden full materialization warms the selected edit.
            c.selected = true;
            let response = c.call(
                "dispatch",
                &[Tag::CheckHandle, Tag::CheckHandle, Tag::DispatchCompact],
                || {
                    measure(Tag::CheckHandle, || r.check_handle(&h)).expect("check-handle");
                    measure(Tag::CheckHandle, || r.check_handle(&h)).expect("check-lineage");
                    measure(Tag::DispatchCompact, || {
                        r.dispatch(&h, &h, &f.command)
                            .and_then(|receipt| receipt.into_compact_bytes())
                    })
                    .expect("dispatch")
                },
            );
            c.selected_inputs.push(f.command.len());
            c.selected_outputs.push(response.len());
            c.selected = false;
            assert_eq!(response, f.response, "compact-mismatch");
            context(&r, &h, &f, 1);
            output(dir, "response.bin", &response);
            output(
                dir,
                "snapshot.bin",
                &capture(&mut c, &mut r, &h, &f, 1, Output::Snapshot),
            );
            output(
                dir,
                "portable.json",
                &capture(&mut c, &mut r, &h, &f, 1, Output::Portable),
            );
        }
        Scenario::Snapshot => {
            // No full materialization before the selected initial capture.
            c.selected = true;
            let snapshot = capture(&mut c, &mut r, &h, &f, 0, Output::Snapshot);
            c.selected = false;
            output(dir, "snapshot.bin", &snapshot);
            output(
                dir,
                "portable.json",
                &capture(&mut c, &mut r, &h, &f, 0, Output::Portable),
            );
        }
        Scenario::ColdOpen | Scenario::WarmOpen => {
            output(
                dir,
                "snapshot.bin",
                &capture(&mut c, &mut r, &h, &f, 0, Output::Snapshot),
            );
            output(
                dir,
                "portable.json",
                &capture(&mut c, &mut r, &h, &f, 0, Output::Portable),
            );
        }
    }
    close(&mut r, &h);
    let mut out = format!(
        "{{\"schema\":\"solace.wasm011-native-attempt.v1\",\"attemptId\":\"{attempt}\",\"target\":\"native\",\"scenario\":\"{}\",\"size\":{size},\"actualStatus\":\"Pass\",\"clock\":{{\"reads\":512,\"equalTicks\":{zero},\"positiveMinMs\":{positive}}},\"selectedCalls\":[",
        scenario.name()
    );
    for (i, row) in c.rows.iter().enumerate() {
        if i != 0 {
            out.push(',');
        }
        write!(
            &mut out,
            "{{\"stage\":\"{}\",\"startMs\":{},\"endMs\":{},\"probe\":{:?}}}",
            row.stage, row.start, row.end, row.raw
        )
        .unwrap();
    }
    write!(&mut out, "],\"selectedBinaryInputBodies\":{:?},\"selectedBinaryOutputBodies\":{:?},\"actualLiveAfterTeardown\":0,\"actualOutputFilesVerified\":true}}", c.selected_inputs, c.selected_outputs).unwrap();
    println!("{out}");
}
