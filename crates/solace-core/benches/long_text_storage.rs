//! Native research harness only: one fresh reset trace per process.
//! Actual simple unmarked local core splice versus experimental segments.
#[path = "../tests/text_storage_study_fixtures/mod.rs"]
mod text_storage_study_fixtures;
use text_storage_study_fixtures::{Arm, Profile, run};
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args == ["--bench"] {
        println!("long_text_storage: specify SIZE ascii|mixed simple|segmented");
        return;
    }
    if args == ["--calibration"] {
        text_storage_study_fixtures::extra_negative_controls();
        println!("actual Unicode seam, scalar, EGC, quota and marked refusal controls Pass");
        return;
    }
    assert_eq!(args.len(), 3);
    let n = args[0].parse().unwrap();
    let profile = Profile::parse(&args[1]).expect("declared profile");
    let arm = Arm::parse(&args[2]).expect("declared arm");
    let actual = run(n, profile, arm);
    assert_eq!(actual.correctness(), (4, 1, n - 2));
    println!("{}", actual.tsv());
}
