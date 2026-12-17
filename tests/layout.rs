//! Tests for the built-in layout set: its shape and the key code mapping.

/// The code a send key sends when Shift is not active.
///
/// A key sends a code, switches layouts, or types a shortcut; these tests only
/// build send keys here, so this unwraps the code rather than threading a
/// `Result` through every assertion.
fn code_of(key: &tuke::Key) -> tuke::KeyCode {
    match key.action {
        tuke::KeyAction::Send { code, .. } => code,
        tuke::KeyAction::Switch { .. } => panic!("expected a send key, got a switch key"),
        tuke::KeyAction::Shortcut { .. } => panic!("expected a send key, got a shortcut key"),
    }
}

#[test]
fn bspace_and_btab_use_the_tmux_spelling() {
    assert_eq!(tuke::KeyCode::Backspace.to_string(), "BSpace");
    assert_eq!(tuke::KeyCode::BackTab.to_string(), "BTab");
}

#[test]
fn modifiers_map_to_no_termnix_key() {
    for code in [
        tuke::KeyCode::Shift,
        tuke::KeyCode::Ctrl,
        tuke::KeyCode::Alt,
    ] {
        assert!(code.is_modifier());
        assert_eq!(code.to_termnix(), None, "{code:?} should not be sent alone");
    }
}

#[test]
fn named_keys_map_to_the_matching_termnix_code() {
    let cases = [
        (tuke::KeyCode::Up, termnix::KeyCode::Up),
        (tuke::KeyCode::Down, termnix::KeyCode::Down),
        (tuke::KeyCode::Left, termnix::KeyCode::Left),
        (tuke::KeyCode::Right, termnix::KeyCode::Right),
        (tuke::KeyCode::Enter, termnix::KeyCode::Enter),
        (tuke::KeyCode::Backspace, termnix::KeyCode::Backspace),
        (tuke::KeyCode::Delete, termnix::KeyCode::Delete),
        (tuke::KeyCode::Escape, termnix::KeyCode::Escape),
        (tuke::KeyCode::Tab, termnix::KeyCode::Tab),
        (tuke::KeyCode::Char('x'), termnix::KeyCode::Char('x')),
    ];

    for (code, expected) in cases {
        assert_eq!(code.to_termnix(), Some(expected), "for {code:?}");
    }
}

#[test]
fn back_tab_maps_to_tab() {
    // Shift is carried in the modifiers, so BTab maps to the Tab key code.
    assert_eq!(
        tuke::KeyCode::BackTab.to_termnix(),
        Some(termnix::KeyCode::Tab)
    );
}

#[test]
fn default_shift_code_uppercases_characters() {
    assert_eq!(
        tuke::KeyCode::Char('a').default_shift_code(),
        tuke::KeyCode::Char('A')
    );
    assert_eq!(
        tuke::KeyCode::Tab.default_shift_code(),
        tuke::KeyCode::BackTab
    );
    assert_eq!(
        tuke::KeyCode::Enter.default_shift_code(),
        tuke::KeyCode::Enter
    );
}

#[test]
fn default_layout_loads_and_declares_its_keys() {
    let layout = tuke::Layout::default();

    // The default layout is the board shown at startup: the first one the set
    // declares. It carries letters and a space, which is the least a shell
    // needs before any switch key is pressed.
    assert!(
        layout
            .keys
            .iter()
            .filter_map(|k| match k.action {
                tuke::KeyAction::Send { code, .. } => Some(code),
                tuke::KeyAction::Switch { .. } | tuke::KeyAction::Shortcut { .. } => None,
            })
            .any(|code| code == tuke::KeyCode::Char('j')),
        "the startup board carries the letters"
    );
    assert!(
        layout
            .keys
            .iter()
            .any(|k| code_of(k) == tuke::KeyCode::Char(' ')),
        "the startup board carries a space"
    );
}

#[test]
fn the_startup_board_carries_a_shift_key_right_of_m() {
    let layout = tuke::Layout::default();

    let region_of = |wanted: tuke::KeyCode| region_of(&layout, wanted);
    let m = region_of(tuke::KeyCode::Char('m'));
    let shift = region_of(tuke::KeyCode::Shift);

    // Shift sits to the right of `m`, set back from it: `m` leaves four
    // columns after itself, so the cursor that places `S-` is past `m`'s right
    // edge by that much.
    assert_eq!(shift.position.row, m.position.row, "Shift is on m's row");
    assert_eq!(
        shift.position.col,
        m.position.col + m.size.cols + 4,
        "Shift is four columns right of m's right edge"
    );
    // It is the size of the letters around it: `n` wide, `m` tall.
    assert_eq!(shift.size, region_of(tuke::KeyCode::Char('n')).size);
    assert_eq!(shift.size.rows, m.size.rows);
}

/// The region of the send key carrying `code`, in `layout`.
///
/// A switch or a shortcut key carries no code, so it is skipped; the callers
/// look for letters, which only a send key has.
fn region_of(layout: &tuke::Layout, code: tuke::KeyCode) -> tuinix::Region {
    layout
        .keys
        .iter()
        .find(|k| k.action.code() == Some(code))
        .unwrap_or_else(|| panic!("the layout carries {code:?}"))
        .region
}

/// The rightmost column any key extends to, in layout cells.
fn layout_cols(layout: &tuke::Layout) -> usize {
    layout
        .keys
        .iter()
        .map(|k| k.region.position.col + k.region.size.cols)
        .max()
        .unwrap_or_default()
}

#[test]
fn the_shipped_default_layout_declares_the_one_handed_boards() {
    // The default set names its boards, so `LayoutSet::default` has to build
    // them all rather than only the first. The names are what the switch keys
    // refer to.
    let set: tuke::LayoutSet = tuke::LayoutSet::default();

    let names: Vec<&str> = set.layouts().iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["MAIN", "SUB", "MIN"]);
    assert_eq!(set.first_name(), "MAIN", "the everyday board starts up");
}

#[test]
fn the_default_layout_fits_in_eighty_columns() {
    let layout = tuke::Layout::default();

    // The point of the default layout is that it is usable on a narrow screen:
    // an 80-column terminal must be able to show it without cropping.
    assert!(
        layout_cols(&layout) <= 80,
        "the default is {} columns wide, over the 80-column budget",
        layout_cols(&layout)
    );
}

#[test]
fn the_default_layout_carries_the_keys_a_shell_needs() {
    // The boards split the keyboard over several layouts, so the keys a shell
    // needs may live on one a switch key reaches rather than on the board
    // shown at startup. What this pins is that a hand can reach them all from
    // the keyboard as it ships, so it collects the codes from every board.
    let set = tuke::LayoutSet::default();
    let everywhere: Vec<tuke::KeyCode> = set
        .layouts()
        .iter()
        .flat_map(|named| named.layout.keys.iter())
        .filter_map(|key| match key.action {
            tuke::KeyAction::Send { code, .. } => Some(code),
            tuke::KeyAction::Switch { .. } | tuke::KeyAction::Shortcut { .. } => None,
        })
        .collect();

    for c in 'a'..='z' {
        assert!(
            everywhere.contains(&tuke::KeyCode::Char(c)),
            "missing letter {c}"
        );
    }
    for c in '0'..='9' {
        assert!(
            everywhere.contains(&tuke::KeyCode::Char(c)),
            "missing digit {c}"
        );
    }
    for c in ['.', '-', '_', '/', '?', '"', '(', ')'] {
        assert!(
            everywhere.contains(&tuke::KeyCode::Char(c)),
            "missing symbol {c}"
        );
    }
    for code in [
        tuke::KeyCode::Ctrl,
        tuke::KeyCode::Escape,
        tuke::KeyCode::Tab,
        tuke::KeyCode::Enter,
        tuke::KeyCode::Backspace,
        tuke::KeyCode::Char(' '),
    ] {
        assert!(everywhere.contains(&code), "missing {code}");
    }
}

#[test]
fn the_default_layout_has_no_overlapping_keys() {
    let set = tuke::LayoutSet::default();

    // Overlapping keys would make a hit test ambiguous, and the cursor rules
    // already place them, so a collision means a key was misplaced. Every
    // board is checked: a hand-edit lands on whichever one it was made in.
    for named in set.layouts() {
        let keys = &named.layout.keys;
        for (i, a) in keys.iter().enumerate() {
            for b in &keys[i + 1..] {
                let separated = a.region.position.col + a.region.size.cols <= b.region.position.col
                    || b.region.position.col + b.region.size.cols <= a.region.position.col
                    || a.region.position.row + a.region.size.rows <= b.region.position.row
                    || b.region.position.row + b.region.size.rows <= a.region.position.row;
                assert!(
                    separated,
                    "{}: keys {:?} at {:?} and {:?} at {:?} overlap",
                    named.name,
                    code_of(a),
                    a.region,
                    code_of(b),
                    b.region
                );
            }
        }
    }
}

#[test]
fn the_default_layout_labels_fit_their_keys() {
    let set = tuke::LayoutSet::default();

    // The renderer crops a label that is too long for its key, so a cramped
    // label is not an error - but `BSpace` in a three-column key would read
    // `BSp`, which is a layout bug rather than a rendering one. A switch key
    // draws the layout it goes to rather than a code, so the text checked here
    // is the one the renderer derives from the key's own action.
    for named in set.layouts() {
        for key in &named.layout.keys {
            let label = match &key.action {
                tuke::KeyAction::Send { code, .. } => code.to_string(),
                tuke::KeyAction::Switch { to } => to.clone(),
                tuke::KeyAction::Shortcut { label, .. } => label.clone(),
            };
            let interior = key.region.size.cols.saturating_sub(2);
            assert!(
                label.chars().count() <= interior,
                "{}: label {label:?} needs {} columns but the key has {interior}",
                named.name,
                label.chars().count(),
            );
        }
    }
}

#[test]
fn mini_left_switches_form_a_closed_set() {
    // The shipped one-handed board splits over three layouts: `MAIN`, the
    // board it starts on; `SUB`, a second board carrying the keys `MAIN` gives
    // up to stay compact; and `MIN`, a one-key board whose only job is to put
    // `MAIN` back.
    let set = tuke::LayoutSet::default();

    let names: Vec<&str> = set.layouts().iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["MAIN", "SUB", "MIN"]);
    assert_eq!(set.first_name(), "MAIN", "the everyday board starts up");

    // Every switch in the set, as (where it is, where it goes).
    let switches: Vec<(String, String)> = set
        .layouts()
        .iter()
        .flat_map(|named| {
            named
                .layout
                .keys
                .iter()
                .filter_map(|key| match &key.action {
                    tuke::KeyAction::Switch { to } => Some((named.name.clone(), to.clone())),
                    tuke::KeyAction::Send { .. } | tuke::KeyAction::Shortcut { .. } => None,
                })
        })
        .collect();

    assert_eq!(
        switches,
        [
            ("MAIN".to_string(), "SUB".to_string()),
            ("MAIN".to_string(), "MIN".to_string()),
            ("SUB".to_string(), "MAIN".to_string()),
            ("SUB".to_string(), "MIN".to_string()),
            ("MIN".to_string(), "MAIN".to_string()),
        ],
        "MAIN and SUB both reach MIN, and MIN comes back to MAIN"
    );

    // Every layout the switches name is one the set defines, so no press can
    // land on a board that is not there.
    for (_, to) in &switches {
        assert!(set.get(to).is_some(), "switch targets unknown layout {to}");
    }

    // `MIN` is minimized: one key, and it is the switch back.
    let min = set.get("MIN").expect("MIN layout");
    assert_eq!(min.keys.len(), 1, "MIN should be a single key");
    assert_eq!(
        min.keys[0].action,
        tuke::KeyAction::Switch {
            to: "MAIN".to_string()
        }
    );
}

#[test]
fn the_shipped_layouts_share_a_keyboard_pos() {
    // All three boards float at the same corner, so a switch does not make the
    // keyboard jump out from under the hand.
    let set = tuke::LayoutSet::default();
    let pos = tuke::KeyboardPos { col: 6, rows: 10 };

    for name in ["MAIN", "SUB", "MIN"] {
        assert_eq!(
            set.get(name).expect("layout {name}").keyboard_pos,
            pos,
            "{name} should float at the shared corner"
        );
    }
}

#[test]
fn mini_left_main_still_carries_a_letter_board() {
    // Splitting the board must not disturb its core: `MAIN` is the board a
    // hand lives on, so the letters stay on it whatever else moves away.
    let set = tuke::LayoutSet::default();
    let main = set.get("MAIN").expect("MAIN layout");
    let has = |code: tuke::KeyCode| main.keys.iter().any(|k| code_of(k) == code);

    for c in 'a'..='z' {
        assert!(has(tuke::KeyCode::Char(c)), "MAIN is missing letter {c}");
    }
}

#[test]
fn mini_left_sub_carries_the_keys_main_gave_up() {
    // The digits and Esc left `MAIN` to stay small, and the second board is
    // where they must have landed: a split that dropped them would still be a
    // set, so this is what pins where they went.
    let set = tuke::LayoutSet::default();
    let sub = set.get("SUB").expect("SUB layout");
    let has = |code: tuke::KeyCode| sub.keys.iter().any(|k| code_of(k) == code);

    for c in '0'..='9' {
        assert!(has(tuke::KeyCode::Char(c)), "SUB is missing digit {c}");
    }
    assert!(has(tuke::KeyCode::Escape), "SUB is missing Escape");
}

#[test]
fn mini_left_has_no_arrow_keys() {
    // The arrow cluster was taken off the board. A key that quietly came back
    // would widen the row it sits on, so the absence is what this pins.
    let set = tuke::LayoutSet::default();

    for name in ["MAIN", "SUB", "MIN"] {
        let layout = set.get(name).expect("layout {name}");
        for key in &layout.keys {
            if let tuke::KeyAction::Send { code, .. } = key.action {
                assert!(
                    !matches!(
                        code,
                        tuke::KeyCode::Up
                            | tuke::KeyCode::Down
                            | tuke::KeyCode::Left
                            | tuke::KeyCode::Right
                    ),
                    "{name} carries arrow key {code}"
                );
            }
        }
    }
}
