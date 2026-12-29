//! Scope: true native unmarked leaf comparisons only; never production storage.
mod text_storage_study_fixtures;
use text_storage_study_fixtures::{ARMS, Arm, PROFILES, Profile, SIZES, run};

#[test]
fn actual_simple_and_segmented_literal_trace_all_sizes() {
    for n in SIZES {
        for profile in PROFILES {
            assert_eq!(Profile::parse(profile.label()), Some(profile));
            for arm in ARMS {
                assert_eq!(Arm::parse(arm.label()), Some(arm));
                let actual = run(n, profile, arm);
                assert_eq!(actual.correctness(), (4, 1, n - 2));
                println!("core029-trace\t{}", actual.tsv());
            }
        }
    }
}
#[test]
fn guarded_unicode_scalar_egc_and_quota_counterexamples() {
    text_storage_study_fixtures::extra_negative_controls();
}
