// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/action.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! Detect the CLI action from argument strings. Ported 1:1 from
//! upstream `src/cli/action.zig`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectError {
    /// Multiple actions were detected. You can specify at most one action on
    /// the CLI otherwise the behavior desired is ambiguous.
    MultipleActions,
    /// An unknown action was specified.
    InvalidAction,
}

impl std::fmt::Display for DetectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            DetectError::MultipleActions => "MultipleActions",
            DetectError::InvalidAction => "InvalidAction",
        })
    }
}

impl std::error::Error for DetectError {}

/// The action enum E can implement `detect_special_case` to return this enum
/// in order to perform various special case actions. Mirrors
/// `SpecialCase(comptime E: type)` upstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialCase<E> {
    /// Immediately return this action.
    Action(E),
    /// Return this action if no other action is found.
    Fallback(E),
    /// If there is no pending action (we haven't seen an action yet) then we
    /// should return no action. Special case for `-e` in Ghostty.
    AbortIfNoAction,
}

/// The Rust equivalent of an enum type with a `stringToEnum` name lookup and
/// an optional `detectSpecialCase` declaration.
pub trait DetectableAction: Sized {
    fn from_action_name(name: &str) -> Option<Self>;
    fn detect_special_case(_arg: &str) -> Option<SpecialCase<Self>> {
        None
    }
}

/// Detect the action from CLI args (mirrors `detectArgs` upstream). `args`
/// includes argv0 in upstream; argv0 never starts with `+` so it is ignored.
pub fn detect_args<E: DetectableAction>(args: &[String]) -> Result<Option<E>, DetectError> {
    detect_iter::<E, _>(args.iter().map(|s| s.as_str()))
}

/// Detect the action from any iterator of CLI argument strings. Mirrors
/// `detectIter` upstream, including fallback and abort special cases.
pub fn detect_iter<E, I>(args: I) -> Result<Option<E>, DetectError>
where
    E: DetectableAction,
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    let mut fallback: Option<E> = None;
    let mut pending: Option<E> = None;

    for arg in args {
        let arg = arg.as_ref();

        // Allow handling of special cases.
        if let Some(special) = E::detect_special_case(arg) {
            match special {
                SpecialCase::Action(a) => return Ok(Some(a)),
                SpecialCase::Fallback(a) => fallback = Some(a),
                SpecialCase::AbortIfNoAction => {
                    if pending.is_none() {
                        return Ok(None);
                    }
                }
            }
        }

        // Commands must start with "+".
        if arg.is_empty() || !arg.starts_with('+') {
            continue;
        }
        if pending.is_some() {
            return Err(DetectError::MultipleActions);
        }
        pending = Some(
            E::from_action_name(&arg[1..]).ok_or(DetectError::InvalidAction)?,
        );
    }

    // If we have an action, we always return that action, even if we've seen
    // "--help" or "-h" because the action may have its own help text.
    if pending.is_some() {
        return Ok(pending);
    }

    // If we have no action but we have a fallback, then we return that.
    if fallback.is_some() {
        return Ok(fallback);
    }

    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper mirroring upstream's `std.process.Args.IteratorGeneral(...).init`
    // which splits a command line string on whitespace.
    fn words(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_owned).collect()
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum E3 {
        Foo,
        Bar,
        Baz,
    }
    impl DetectableAction for E3 {
        fn from_action_name(name: &str) -> Option<Self> {
            match name {
                "foo" => Some(E3::Foo),
                "bar" => Some(E3::Bar),
                "baz" => Some(E3::Baz),
                _ => None,
            }
        }
    }

    // upstream test: "detect direct match"
    #[test]
    fn detect_direct_match() {
        assert_eq!(detect_iter::<E3, _>(words("+foo")).unwrap(), Some(E3::Foo));
    }

    // upstream test: "detect invalid match"
    #[test]
    fn detect_invalid_match() {
        assert_eq!(
            detect_iter::<E3, _>(words("+invalid")),
            Err(DetectError::InvalidAction)
        );
    }

    // upstream test: "detect multiple actions"
    #[test]
    fn detect_multiple_actions() {
        assert_eq!(
            detect_iter::<E3, _>(words("+foo +bar")),
            Err(DetectError::MultipleActions)
        );
    }

    // upstream test: "detect no match"
    #[test]
    fn detect_no_match() {
        assert_eq!(detect_iter::<E3, _>(words("--some-flag")).unwrap(), None);
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum SpecialActionEnum {
        Foo,
        Bar,
    }
    impl DetectableAction for SpecialActionEnum {
        fn from_action_name(name: &str) -> Option<Self> {
            match name {
                "foo" => Some(Self::Foo),
                "bar" => Some(Self::Bar),
                _ => None,
            }
        }
        fn detect_special_case(arg: &str) -> Option<SpecialCase<Self>> {
            if arg == "--special" {
                Some(SpecialCase::Action(Self::Foo))
            } else {
                None
            }
        }
    }

    // upstream test: "detect special case action"
    #[test]
    fn detect_special_case_action() {
        assert_eq!(
            detect_iter::<SpecialActionEnum, _>(words("--special +bar")).unwrap(),
            Some(SpecialActionEnum::Foo)
        );
        assert_eq!(
            detect_iter::<SpecialActionEnum, _>(words("+bar --special")).unwrap(),
            Some(SpecialActionEnum::Foo)
        );
        assert_eq!(
            detect_iter::<SpecialActionEnum, _>(words("+bar")).unwrap(),
            Some(SpecialActionEnum::Bar)
        );
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum FallbackEnum {
        Foo,
        Bar,
    }
    impl DetectableAction for FallbackEnum {
        fn from_action_name(name: &str) -> Option<Self> {
            match name {
                "foo" => Some(Self::Foo),
                "bar" => Some(Self::Bar),
                _ => None,
            }
        }
        fn detect_special_case(arg: &str) -> Option<SpecialCase<Self>> {
            if arg == "--special" {
                Some(SpecialCase::Fallback(Self::Foo))
            } else {
                None
            }
        }
    }

    // upstream test: "detect special case fallback"
    #[test]
    fn detect_special_case_fallback() {
        assert_eq!(
            detect_iter::<FallbackEnum, _>(words("--special")).unwrap(),
            Some(FallbackEnum::Foo)
        );
        assert_eq!(
            detect_iter::<FallbackEnum, _>(words("+bar --special")).unwrap(),
            Some(FallbackEnum::Bar)
        );
        assert_eq!(
            detect_iter::<FallbackEnum, _>(words("--special +bar")).unwrap(),
            Some(FallbackEnum::Bar)
        );
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum AbortEnum {
        Foo,
        Bar,
    }
    impl DetectableAction for AbortEnum {
        fn from_action_name(name: &str) -> Option<Self> {
            match name {
                "foo" => Some(Self::Foo),
                "bar" => Some(Self::Bar),
                _ => None,
            }
        }
        fn detect_special_case(arg: &str) -> Option<SpecialCase<Self>> {
            if arg == "-e" {
                Some(SpecialCase::AbortIfNoAction)
            } else {
                None
            }
        }
    }

    // upstream test: "detect special case abort_if_no_action"
    #[test]
    fn detect_special_case_abort_if_no_action() {
        assert_eq!(detect_iter::<AbortEnum, _>(words("-e")).unwrap(), None);
        assert_eq!(
            detect_iter::<AbortEnum, _>(words("+foo -e")).unwrap(),
            Some(AbortEnum::Foo)
        );
        assert_eq!(detect_iter::<AbortEnum, _>(words("-e +bar")).unwrap(), None);
    }
}
