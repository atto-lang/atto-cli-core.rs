use atto_cli_core::check::{aggregate, classify, CheckVerdict};
use CheckVerdict::*;

#[test]
fn exit_classes_and_error_diagnostics() {
    for code in (-1024..=1024).chain([i32::MIN, i32::MAX]) {
        for has_error in [false, true] {
            let expected = if code == 0 && !has_error {
                Accepted
            } else if (code == 0 || code == 1) && has_error {
                Rejected
            } else {
                NoVerdict
            };
            assert_eq!(classify(Some(code), has_error), expected);
        }
    }
    for has_error in [false, true] {
        assert_eq!(classify(None, has_error), NoVerdict);
    }
}

#[test]
fn finite_verdict_algebra() {
    let states = [Accepted, Rejected, NoVerdict];
    for a in states {
        assert_eq!(a.combine(a), a);
        assert_eq!(a.combine(Accepted), a);
        assert_eq!(a.combine(NoVerdict), NoVerdict);
        for b in states {
            assert_eq!(a.combine(b), b.combine(a));
            assert_eq!(a.combine(b).exit_code(), a.exit_code().max(b.exit_code()));
            for c in states {
                assert_eq!(a.combine(b).combine(c), a.combine(b.combine(c)));
            }
        }
    }
}

#[test]
fn batch_fails_closed() {
    assert_eq!(aggregate(std::iter::empty()), NoVerdict);
    assert_eq!(aggregate([Accepted, Accepted].into_iter()), Accepted);
    assert_eq!(aggregate([Accepted, Rejected, Accepted].into_iter()), Rejected);
    assert_eq!(aggregate([Rejected, NoVerdict, Accepted].into_iter()), NoVerdict);
    assert_eq!(aggregate([NoVerdict, Accepted, Rejected].into_iter()).exit_code(), 2);
}
