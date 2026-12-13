//! Reference decisions for generic launcher extension dispatch.
//! Special built-ins and legacy test/backend behavior remain in the launcher.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverrideState { Absent, Empty, Configured }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection { Explicit, Managed, Local }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection { Recursive, EmptyOverride }

/// A catalog entry is an authoritative managed route, not a claim that its
/// artifact is installed or verified. A failed managed route is terminal.
pub fn select(recursive: bool, configured: OverrideState, managed: bool)
    -> Result<Selection, Rejection>
{
    if recursive { return Err(Rejection::Recursive); }
    match configured {
        OverrideState::Empty => Err(Rejection::EmptyOverride),
        OverrideState::Configured => Ok(Selection::Explicit),
        OverrideState::Absent if managed => Ok(Selection::Managed),
        OverrideState::Absent => Ok(Selection::Local),
    }
}

/// Only an absent unmanaged candidate permits trying the next local candidate.
/// This does not authorize a fallback from an explicit or managed route.
pub fn retry_local(selection: Selection, error: std::io::ErrorKind) -> bool {
    selection == Selection::Local && error == std::io::ErrorKind::NotFound
}

/// Current generic extension adapter convention, not a universal command
/// verdict taxonomy. A child's nonzero outcome must not become success.
pub fn extension_exit_code(code: Option<i32>) -> u8 {
    match code { Some(0) => 0, Some(n) => n.clamp(1, 255) as u8, None => 2 }
}
