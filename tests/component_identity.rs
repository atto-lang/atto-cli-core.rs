use atto_cli_core::component_identity::{executable, selection, SelectionError, COMPONENTS};

#[test]
fn exact_identity_and_no_implicit_aliasing() {
    assert_eq!(COMPONENTS.len(), 13);
    assert!(COMPONENTS.windows(2).all(|p| p[0].0 < p[1].0));
    for (id, bin) in COMPONENTS {
        assert_eq!(executable(id), Some(*bin));
        assert_eq!(selection(&[id, id]), Err(SelectionError::Duplicate));
    }
    for id in ["", "INDEX", "index-extra", "atto-index", "env", "attoc"] {
        assert_eq!(executable(id), None);
        assert_eq!(selection(&[id]), Err(SelectionError::Unknown));
    }
    assert_eq!(selection(&["compiler", "wasm-compiler"]).unwrap(),
        vec![("compiler", "attoc"), ("wasm-compiler", "attoc")]);
}

#[test]
fn exhaust_subset_and_reversed_selection_contract() {
    for mask in 0..(1usize << COMPONENTS.len()) {
        let mut names: Vec<_> = COMPONENTS.iter().enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, (id, _))| *id).collect();
        if names.is_empty() {
            assert_eq!(selection(&names), Err(SelectionError::Empty));
            continue;
        }
        for _ in 0..2 {
            let actual = selection(&names).unwrap();
            assert_eq!(actual.len(), names.len());
            for (i, (id, bin)) in actual.iter().enumerate() {
                assert_eq!(*id, names[i]);
                assert_eq!(executable(id), Some(*bin));
            }
            names.reverse();
        }
    }
}

#[test]
fn merged_dispatch_identities_are_distinct_from_aliases() {
    for (id, executable_name) in [("debug", "atto-debug"), ("debugger", "atto-debugger"), ("format", "atto-format"), ("replay", "atto-replay")] {
        assert_eq!(executable(id), Some(executable_name));
    }
    for id in ["env", "venv", "develop", "help", "install", "toolchain", "commands"] {
        assert_eq!(executable(id), None);
    }
}
