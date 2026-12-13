//! Check verdict normalization for compiler adapters.
//! Exit status and error presence are observations from the existing client;
//! this module does not parse or authenticate diagnostic streams.

/// Ordered check outcomes. A missing verdict dominates a source rejection;
/// neither can be converted into success by another file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckVerdict {
    Accepted,
    Rejected,
    NoVerdict,
}

impl CheckVerdict {
    pub const fn exit_code(self) -> u8 {
        match self {
            Self::Accepted => 0,
            Self::Rejected => 1,
            Self::NoVerdict => 2,
        }
    }

    pub const fn combine(self, other: Self) -> Self {
        use CheckVerdict::*;
        match (self, other) {
            (NoVerdict, _) | (_, NoVerdict) => NoVerdict,
            (Rejected, _) | (_, Rejected) => Rejected,
            (Accepted, Accepted) => Accepted,
        }
    }
}

/// Match the launcher check baseline for observations from a real child.
/// An abnormal exit, or exit 1 without an error diagnostic, is no verdict.
pub const fn classify(exit: Option<i32>, has_error: bool) -> CheckVerdict {
    use CheckVerdict::*;
    match (exit, has_error) {
        (Some(0), false) => Accepted,
        (Some(0 | 1), true) => Rejected,
        _ => NoVerdict,
    }
}

/// Empty input is not a successful check. The launcher requires at least one
/// file; independent clients must preserve that precondition.
pub fn aggregate(mut verdicts: impl Iterator<Item = CheckVerdict>) -> CheckVerdict {
    match verdicts.next() {
        Some(first) => verdicts.fold(first, CheckVerdict::combine),
        None => CheckVerdict::NoVerdict,
    }
}
