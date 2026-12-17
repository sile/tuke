//! The software keyboard layout: the built-in boards and the key model.

/// Where the keyboard floats.
///
/// The coordinates are the terminal's bottom-left corner as the origin: `col`
/// counts columns from the left, and `rows` counts rows up from the bottom to
/// the keyboard's bottom edge. They are kept as given rather than resolved
/// against a size, because the terminal can be resized: [`KeyboardPos::to_screen`]
/// resolves them again whenever the terminal size changes, so the keyboard
/// keeps its offset from the corner it was pinned to.
///
/// A layout that declares no position gets the default: the bottom-left
/// corner, [`KeyboardPos::ORIGIN`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardPos {
    /// Columns from the terminal's left edge to the keyboard's left edge.
    pub col: usize,
    /// Rows from the terminal's bottom edge to the keyboard's bottom edge.
    pub rows: usize,
}

impl KeyboardPos {
    /// The origin of the coordinate system: the terminal's bottom-left corner.
    pub const ORIGIN: Self = Self { col: 0, rows: 0 };

    /// Resolves the position to the anchor the keyboard is laid out from, for
    /// a `terminal_size`-sized terminal.
    ///
    /// The anchor is the screen position of the keyboard's bottom-left corner:
    /// its last row and its leftmost column. `rows` counts up from the
    /// terminal's bottom row, so `rows` 0 puts the keyboard against the bottom
    /// edge. A `rows` past the top is clamped to the top row, so the anchor
    /// always names a row the terminal has.
    pub fn to_screen(self, terminal_size: tuinix::Size) -> tuinix::Position {
        tuinix::Position {
            row: terminal_size
                .rows
                .saturating_sub(1)
                .saturating_sub(self.rows),
            col: self.col,
        }
    }
}

impl Default for KeyboardPos {
    fn default() -> Self {
        Self::ORIGIN
    }
}

/// A software keyboard layout: the keys to draw.
#[derive(Debug)]
pub struct Layout {
    /// The keys, in the order the layout declares them.
    pub keys: Vec<Key>,
    /// Where the keyboard floats, from the layout's own `keyboard_pos`, or
    /// [`KeyboardPos::ORIGIN`] when it declares none.
    pub keyboard_pos: KeyboardPos,
}

/// The layouts tuke ships, in the order they are declared.
///
/// A layout's keys carry a `switch_to` code that names another layout in the
/// same set, which is how one soft key swaps the keyboard for another. The
/// shipped set is built in code ([`LayoutSet::default`]), so every switch
/// target is a name the same code declares and cannot go missing.
#[derive(Debug)]
pub struct LayoutSet {
    layouts: Vec<NamedLayout>,
}

/// One named layout within a [`LayoutSet`].
#[derive(Debug)]
pub struct NamedLayout {
    /// The name a `switch_to` refers to it by.
    pub name: String,
    /// The keys to draw while it is showing.
    pub layout: Layout,
}

impl LayoutSet {
    /// The layouts in declaration order.
    pub fn layouts(&self) -> &[NamedLayout] {
        &self.layouts
    }

    /// Builds a layout set from named layouts, without validating their
    /// `switch_to` targets.
    ///
    /// It exists so tests and callers that build layouts in code can make a
    /// set of their own. A set built by this function has no check on its
    /// switches, so a switch to a name it lacks is inert.
    pub fn from_named(layouts: Vec<NamedLayout>) -> Self {
        Self { layouts }
    }

    /// The layout named `name`, or `None` when the set has no such layout.
    pub fn get(&self, name: &str) -> Option<&Layout> {
        self.layouts
            .iter()
            .find(|named| named.name == name)
            .map(|named| &named.layout)
    }

    /// The first declared layout.
    ///
    /// It is what tuke shows when it starts: the first one the set declares
    /// is the one the user sees.
    pub fn first(&self) -> &Layout {
        &self.layouts[0].layout
    }

    /// The name of the first declared layout.
    ///
    /// It is what [`LayoutSet::first`] would return, by name, so a caller that
    /// tracks the current layout can start from it.
    pub fn first_name(&self) -> &str {
        &self.layouts[0].name
    }
}

impl Default for LayoutSet {
    fn default() -> Self {
        Self::from_named(vec![
            NamedLayout {
                name: "MAIN".to_string(),
                layout: main_layout(),
            },
            NamedLayout {
                name: "SUB".to_string(),
                layout: sub_layout(),
            },
            NamedLayout {
                name: "MIN".to_string(),
                layout: min_layout(),
            },
        ])
    }
}

impl Default for Layout {
    fn default() -> Self {
        LayoutSet::default().into_first()
    }
}

impl LayoutSet {
    /// Consumes the set and returns its first layout.
    fn into_first(self) -> Layout {
        self.layouts
            .into_iter()
            .next()
            .expect("a layout set always has at least one layout")
            .layout
    }
}

/// Where every shipped board floats: six columns in from the left edge and ten
/// rows up from the bottom, so one hand reaches it in the middle-left of the
/// screen. A `keyboard_pos` belongs to the layout it is written in, so each
/// board names the same corner and switching boards does not move the
/// keyboard out from under the hand.
const SHIPPED_KEYBOARD_POS: KeyboardPos = KeyboardPos { col: 6, rows: 10 };

/// The default key size: six columns wide and three rows tall, the size of a
/// letter key.
const LETTER_SIZE: tuinix::Size = tuinix::Size { rows: 3, cols: 6 };

/// Builds one [`Layout`], holding the cursor and the board settings.
///
/// The builder is positional: a key is placed where the cursor sits and moves
/// the cursor past itself. The cursor lives here rather than in [`Layout`], so
/// a layout is described by the order its keys are written in.
#[derive(Debug)]
struct LayoutBuilder {
    keys: Vec<Key>,
    next_newline_rows: usize,
    default_size: tuinix::Size,
    default_padding: usize,
    position: tuinix::Position,
    base_col: usize,
    keyboard_pos: KeyboardPos,
}

impl Default for LayoutBuilder {
    fn default() -> Self {
        Self {
            keys: Vec::new(),
            next_newline_rows: 1,
            default_size: tuinix::Size { rows: 3, cols: 3 },
            default_padding: 1,
            position: tuinix::Position::ORIGIN,
            base_col: 0,
            keyboard_pos: KeyboardPos::ORIGIN,
        }
    }
}

impl LayoutBuilder {
    /// Places a send key at the cursor with the default size and padding.
    fn key(&mut self, code: KeyCode) -> &mut Self {
        self.sized_key(
            KeyAction::Send {
                code,
                shift_code: code.default_shift_code(),
            },
            self.default_size,
        )
    }

    /// Places a send key of `size` at the cursor.
    fn sized_key(&mut self, action: KeyAction, size: tuinix::Size) -> &mut Self {
        let padding = self.default_padding;
        self.place(action, size, padding)
    }

    /// Widens the gap after the key just placed to `cols` columns.
    ///
    /// A key's padding is the gap the cursor moves past after placing it, so
    /// this reaches back to the key that was just placed and moves the cursor
    /// by the extra columns: the next key sits `cols` columns past this key's
    /// right edge rather than the default.
    fn padding(&mut self, cols: usize) -> &mut Self {
        if let Some(last) = self.keys.last_mut() {
            let extra = cols.saturating_sub(last.padding);
            last.padding = cols;
            self.position.col += extra;
        }
        self
    }

    /// Moves the cursor `cols` columns right.
    fn blank(&mut self, cols: usize) -> &mut Self {
        self.position.col += cols;
        self
    }

    /// Ends the current row and starts the next one below the tallest key it
    /// placed.
    fn newline(&mut self) -> &mut Self {
        self.position.col = self.base_col;
        self.position.row += self.next_newline_rows;
        self.next_newline_rows = 1;
        self
    }

    /// Sets the size every later key takes when it names none.
    fn default_size(&mut self, size: tuinix::Size) -> &mut Self {
        self.default_size = size;
        self
    }

    /// Sets the column gap every later key takes when it names none.
    fn default_padding(&mut self, cols: usize) -> &mut Self {
        self.default_padding = cols;
        self
    }

    /// Sets where the keyboard floats.
    fn keyboard_pos(&mut self, pos: KeyboardPos) -> &mut Self {
        self.keyboard_pos = pos;
        self
    }

    /// Places a key at the cursor with `size` and `padding`, and moves the
    /// cursor past it.
    fn place(&mut self, action: KeyAction, size: tuinix::Size, padding: usize) -> &mut Self {
        let region = tuinix::Region {
            position: self.position,
            size,
        };
        self.position = region_top_right(region);
        self.position.col += padding;
        self.next_newline_rows = self.next_newline_rows.max(region.size.rows);
        self.keys.push(Key {
            action,
            region,
            padding,
        });
        self
    }

    /// Finishes the layout being built.
    fn finish(self) -> Layout {
        Layout {
            keys: self.keys,
            keyboard_pos: self.keyboard_pos,
        }
    }
}

/// A key that switches to `name`, sized to its own label.
fn switch_layout(to: &str) -> KeyAction {
    KeyAction::Switch {
        to: to.to_string(),
    }
}

/// `MAIN`: the everyday board.
///
/// A one-handed QWERTY keyboard for the left hand. The whole board stays left
/// of the screen's midpoint, so one hand can reach it without the other.
///
/// `MAIN` runs top to bottom: a symbol row, a row for the right-hand letters,
/// the three left-hand letter rows, and the thumb row. Splitting the letters
/// this way keeps every key within a thumb's reach of the left edge: the right
/// hand's letters would otherwise end the rows far off to the right. `SUB`
/// gathers everything else onto its own board, so `MAIN` stays small enough to
/// reach with one hand.
fn main_layout() -> Layout {
    let mut b = LayoutBuilder::default();
    b.keyboard_pos(SHIPPED_KEYBOARD_POS)
        .default_size(LETTER_SIZE)
        // The board spends no column on gaps: a letter has a column of its own
        // around it (`i` sits in the middle of its key), so a gap between two
        // keys is a column no key can use. The keys that stand out by being
        // wider than the rest -- the modifiers, the thumbs, the switches --
        // keep the single column that separates them from what follows, which
        // is why they set `padding` themselves.
        .default_padding(0);

    // Top row: Tab leads it, flush with the left edge so it lines up under the
    // hand already resting there, and the symbols that stay on the everyday
    // board follow it. The comma stays right beside the hyphen, where a thumb
    // reaches for either without leaving the row.
    b.sized_key(
        KeyAction::Send {
            code: KeyCode::Tab,
            shift_code: KeyCode::BackTab,
        },
        tuinix::Size { rows: 3, cols: 9 },
    )
    .padding(1);
    for c in ['"', '.', '/', '?', '-', ','] {
        b.key(KeyCode::Char(c));
    }
    b.newline();

    // Right-hand row: the letters of the right hand, gathered onto one row so
    // a thumb reaches them without leaving the left half of the board. They
    // keep their top-to-bottom order in the row's left-to-right one, so the
    // hand that knows where `i` sits finds it at the row's left edge.
    //
    // `m` leaves four columns after itself where the row would otherwise put
    // one, so `S-` stands clear of the letter beside it: a thumb reaching for
    // the shift key crosses blank it cannot roll across, and `m` stays where
    // the row puts it rather than moving to make room.
    for c in ['i', 'o', 'p', 'k', 'l'] {
        b.key(KeyCode::Char(c));
    }
    b.key(KeyCode::Char('m')).padding(4);
    // Shift closes the row, in the column right of `m`. It is the size every
    // key on this board gets by default, so it is the size of the letters
    // beside it. A tap arms it for the next key and a second tap holds it for
    // every key, and while it is armed the board draws the shifted forms, so
    // the keyboard says what the next key types.
    b.key(KeyCode::Shift).padding(1).newline();

    // Upper letter row: the letters start at the left edge.
    for c in ['q', 'w', 'e', 'r', 't', 'y', 'u'] {
        b.key(KeyCode::Char(c));
    }
    b.newline();

    // Home row: the letters start at the left edge.
    for c in ['a', 's', 'd', 'f', 'g', 'h', 'j'] {
        b.key(KeyCode::Char(c));
    }
    b.newline();

    // Lower row: Ctrl to the left of z, and the letters run to the right, as
    // they do on the rows above.
    b.sized_key(
        KeyAction::Send {
            code: KeyCode::Ctrl,
            shift_code: KeyCode::Ctrl,
        },
        tuinix::Size { rows: 3, cols: 9 },
    )
    .padding(1);
    for c in ['z', 'x', 'c', 'v', 'b', 'n'] {
        b.key(KeyCode::Char(c));
    }
    b.newline();

    // Thumb row, directly under the letters: Backspace to the left of Space
    // and Enter to the right, all three flush with the rows above them.
    // Backspace sits a few columns in from the left edge, where the thumb
    // rests, rather than under the letter rows that start flush against it.
    b.blank(4);
    b.sized_key(
        KeyAction::Send {
            code: KeyCode::Backspace,
            shift_code: KeyCode::Backspace,
        },
        tuinix::Size { rows: 3, cols: 9 },
    )
    .padding(1);
    b.sized_key(
        KeyAction::Send {
            code: KeyCode::Char(' '),
            shift_code: KeyCode::Char(' '),
        },
        tuinix::Size { rows: 3, cols: 19 },
    )
    .padding(1);
    b.sized_key(
        KeyAction::Send {
            code: KeyCode::Enter,
            shift_code: KeyCode::Enter,
        },
        tuinix::Size { rows: 3, cols: 9 },
    );
    b.newline();

    // The last row: the way to `SUB` for the keys this board gave up, the way
    // out to `MIN`, and the shortcut keys at the right edge. The switches sit
    // on their own row so neither is hit while reaching for a letter, and each
    // is only as wide as its own label, so they stay small corner keys rather
    // than another full-width row.
    //
    // The row keeps its single columns: the shortcuts are right-aligned by
    // counting the gap with a `blank`, and that count is a distance in the row
    // as drawn, so a `padding` of zero would shift it by a column for every
    // key before it.
    b.sized_key(switch_layout("SUB"), tuinix::Size { rows: 3, cols: 7 })
        .padding(1);
    b.sized_key(switch_layout("MIN"), tuinix::Size { rows: 3, cols: 7 })
        .padding(1);

    // Shortcut keys, sharing the row and right-aligned on it: the two commands
    // reached for often enough that spelling them out is a nuisance. They type
    // their text and nothing more, so the Enter that runs it is still the
    // user's to press -- a key that ran a command outright could not be taken
    // back when a thumb lands on it by accident. Their own text is too long to
    // draw (`attini approve` spans eleven columns), so each shows its label.
    // The gap is counted in drawn columns, so it loses the column `MIN` now
    // says to leave after itself.
    b.blank(11);
    b.sized_key(
        KeyAction::Shortcut {
            label: "tell".to_string(),
            text: "attini tell ".to_string(),
        },
        tuinix::Size { rows: 3, cols: 9 },
    )
    .padding(1);
    b.sized_key(
        KeyAction::Shortcut {
            label: "approve".to_string(),
            text: "attini approve".to_string(),
        },
        tuinix::Size { rows: 3, cols: 9 },
    );
    b.newline();

    b.finish()
}

/// `SUB`: everything `MAIN` gave up to stay compact, plus the symbols a shell
/// reaches for less often.
///
/// It runs top to bottom in the order a hand looks for them: Esc and the
/// digits, then the symbols gathered over their own rows.
fn sub_layout() -> Layout {
    let mut b = LayoutBuilder::default();
    b.keyboard_pos(SHIPPED_KEYBOARD_POS)
        .default_size(LETTER_SIZE)
        .default_padding(0);

    // Digits: Esc leads the top row, and the ten digits split five and five,
    // so the board stays as narrow as `MAIN`. Esc is the one key wide enough
    // to tell apart from the rest without a gap, so it keeps the single
    // column.
    b.sized_key(
        KeyAction::Send {
            code: KeyCode::Escape,
            shift_code: KeyCode::Escape,
        },
        tuinix::Size { rows: 3, cols: 9 },
    )
    .padding(1);
    for c in ['1', '2', '3', '4', '5'] {
        b.key(KeyCode::Char(c));
    }
    b.newline();

    // The blank carries the first row's Esc and digits into the second, lining
    // the second row's digits up under the first row's: Esc and its padding
    // take ten columns, the width of the blank that stands in their place.
    b.blank(10);
    for c in ['6', '7', '8', '9', '0'] {
        b.key(KeyCode::Char(c));
    }
    b.newline();

    // Symbol rows: the rest of the punctuation, gathered here so `MAIN` does
    // not carry it.
    for c in ['(', ')', '_', '~', '[', ']', '{', '}', '@'] {
        b.key(KeyCode::Char(c));
    }
    b.newline();
    for c in ['<', '>', '+', '=', ':', ';', '*', '&', '^'] {
        b.key(KeyCode::Char(c));
    }
    b.newline();
    for c in ['#', '!', '|', '%', '$', '`', '\'', '\\'] {
        b.key(KeyCode::Char(c));
    }
    b.newline();

    // The way back: `MAIN` is where the hand lives, so it comes first, and
    // `MIN` is reachable from here too rather than only from `MAIN`. Both are
    // wider than the keys above them, so they keep the single column that
    // tells them apart.
    b.sized_key(switch_layout("MAIN"), tuinix::Size { rows: 3, cols: 7 })
        .padding(1);
    b.sized_key(switch_layout("MIN"), tuinix::Size { rows: 3, cols: 7 });

    b.finish()
}

/// `MIN`: the minimized board.
///
/// One key that puts `MAIN` back. A press on a switch key swaps the whole
/// keyboard for its target, so this is the only thing `MIN` needs to carry,
/// and the only thing it can carry. Like the key that got here, it is just
/// wide enough for its own label (`MAIN`).
fn min_layout() -> Layout {
    let mut b = LayoutBuilder::default();
    b.keyboard_pos(SHIPPED_KEYBOARD_POS);
    b.sized_key(switch_layout("MAIN"), tuinix::Size { rows: 3, cols: 7 });
    b.finish()
}

/// One soft key: what pressing it does, and where it sits in the layout.
#[derive(Debug, Clone)]
pub struct Key {
    /// What a press on the key does: send a code, or switch layouts.
    pub action: KeyAction,
    /// The key's rectangle, in layout coordinates.
    pub region: tuinix::Region,
    /// How many columns to leave before the next key on the row.
    ///
    /// A key is placed against the previous one plus this many columns, so a
    /// layout that wants them flush sets a `padding` of 0, and a wider value
    /// spreads the row out. It is separate from [`region`](Self::region)
    /// because the gap is not part of the key: a soft key is drawn inside its
    /// own rectangle, and the columns after it are only a hole in the row.
    pub padding: usize,
}

/// What pressing a soft key does.
///
/// A key types something (the common case), changes which layout the keyboard
/// shows, or types a whole string the user configured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyAction {
    /// Send a key to the child when this key is pressed.
    Send {
        /// The code sent when the key is pressed without Shift.
        code: KeyCode,
        /// The code sent when the key is pressed with Shift active.
        shift_code: KeyCode,
    },
    /// Show another layout in the same set when this key is pressed.
    Switch {
        /// The name of the layout to show, as declared in the set.
        to: String,
    },
    /// Type a configured string into the child when this key is pressed.
    ///
    /// The string is typed the way pressing its keys on the host keyboard
    /// would type it, so it carries no Enter: the user reads it back on the
    /// child's screen and decides what happens next. A key that ran a command
    /// outright could not be taken back, which is the wrong shape for a soft
    /// key, because a soft key is easy to hit by accident.
    ///
    /// It exists so a frequent command line can be one press rather than a
    /// dozen. The command is the user's, so tuke only carries the text.
    Shortcut {
        /// The label drawn on the key.
        ///
        /// The text itself is usually too long to draw (`attini approve` spans
        /// eleven columns), so the key shows this instead. It is required
        /// rather than derived from `text`, because the first word of two
        /// shortcuts can be the same and the labels would be indistinguishable.
        label: String,
        /// The text typed into the child, exactly as written.
        text: String,
    },
}

impl KeyAction {
    /// The code this key sends, or `None` when it sends no single code.
    ///
    /// A switch and a shortcut have no code of their own -- one shows a
    /// layout, the other types a string -- so they answer `None`. It is what
    /// tells a modifier key from the rest without matching on every arm.
    pub fn code(&self) -> Option<KeyCode> {
        match self {
            Self::Send { code, .. } => Some(*code),
            Self::Switch { .. } | Self::Shortcut { .. } => None,
        }
    }
}

/// A layout key code, in tmux-compatible notation.
///
/// The textual form ([`Display`](std::fmt::Display)) is what a key draws and
/// names: `BSpace`, `BTab`, `C-`, `M-`, `S-`, the arrow names, or a single
/// printable character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCode {
    /// A single printable character.
    Char(char),
    /// The Shift modifier, held or one-shot.
    Shift,
    /// The Ctrl modifier, held or one-shot.
    Ctrl,
    /// The Alt modifier (called `M-` in a layout).
    Alt,
    /// The Up arrow.
    Up,
    /// The Down arrow.
    Down,
    /// The Left arrow.
    Left,
    /// The Right arrow.
    Right,
    /// Enter.
    Enter,
    /// Backspace (called `BSpace` in a layout).
    Backspace,
    /// Delete.
    Delete,
    /// Escape (called `Esc` in a layout).
    Escape,
    /// Tab.
    Tab,
    /// Shift+Tab (called `BTab` in a layout).
    BackTab,
}

impl KeyCode {
    /// Whether this is a modifier key (`Shift`, `Ctrl`, or `Alt`), which holds
    /// state rather than being sent on its own.
    pub fn is_modifier(self) -> bool {
        matches!(self, Self::Shift | Self::Ctrl | Self::Alt)
    }

    /// Whether this key can carry Ctrl or Alt when it is sent.
    pub fn is_modifiable(self) -> bool {
        matches!(
            self,
            Self::Char(_) | Self::Up | Self::Down | Self::Left | Self::Right
        )
    }

    /// Whether this is a single-character key.
    pub fn is_char(self) -> bool {
        matches!(self, Self::Char(_))
    }

    /// The code sent for this key when Shift is active and the key carries no
    /// shift code of its own.
    pub fn default_shift_code(self) -> Self {
        match self {
            Self::Char(c) => Self::Char(c.to_ascii_uppercase()),
            Self::Tab => Self::BackTab,
            other => other,
        }
    }

    /// Maps this layout key code to the terminal key code to send to the
    /// child's PTY.
    ///
    /// The modifier codes ([`KeyCode::Shift`], [`KeyCode::Ctrl`],
    /// [`KeyCode::Alt`]) are keyboard state, not keys sent on their own, so
    /// they have no `termnix` key code and map to `None`. The caller carries
    /// their effect in [`termnix::Modifiers`] instead.
    pub fn to_termnix(self) -> Option<termnix::KeyCode> {
        Some(match self {
            Self::Char(c) => termnix::KeyCode::Char(c),
            Self::Up => termnix::KeyCode::Up,
            Self::Down => termnix::KeyCode::Down,
            Self::Left => termnix::KeyCode::Left,
            Self::Right => termnix::KeyCode::Right,
            Self::Enter => termnix::KeyCode::Enter,
            Self::Backspace => termnix::KeyCode::Backspace,
            Self::Delete => termnix::KeyCode::Delete,
            Self::Escape => termnix::KeyCode::Escape,
            Self::Tab => termnix::KeyCode::Tab,
            Self::BackTab => termnix::KeyCode::Tab,
            Self::Shift | Self::Ctrl | Self::Alt => return None,
        })
    }
}

impl std::fmt::Display for KeyCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // Normal - tmux compatible notation
            Self::Char(c) => write!(f, "{c}"),
            Self::Shift => write!(f, "S-"),
            Self::Ctrl => write!(f, "C-"),
            Self::Alt => write!(f, "M-"),
            Self::Up => write!(f, "Up"),
            Self::Down => write!(f, "Down"),
            Self::Left => write!(f, "Left"),
            Self::Right => write!(f, "Right"),
            Self::Enter => write!(f, "Enter"),
            Self::Backspace => write!(f, "BSpace"),
            Self::Delete => write!(f, "Delete"),
            Self::Escape => write!(f, "Esc"),
            Self::Tab => write!(f, "Tab"),
            Self::BackTab => write!(f, "BTab"),
        }
    }
}

/// How a soft key is currently held, which drives its highlight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyPressState {
    /// Idle: no modifier is pending for this key and it is not highlighted.
    Neutral,
    /// A modifier is held down (armed), so the key highlights as active.
    Activated,
    /// A modifier was tapped once and will apply to the next key only.
    OneshotActivated,
    /// A normal (non-modifier) key that was just pressed.
    Pressed,
}

/// A soft key together with its current press state.
#[derive(Debug, Clone)]
pub struct KeyState {
    /// The key's static description from the layout.
    pub key: Key,
    /// How the key is currently held.
    pub press: KeyPressState,
}

impl KeyState {
    /// Creates a key state in the [`KeyPressState::Neutral`] state.
    pub fn new(key: Key) -> Self {
        Self {
            key,
            press: KeyPressState::Neutral,
        }
    }
}

fn region_top_right(region: tuinix::Region) -> tuinix::Position {
    tuinix::Position {
        row: region.position.row,
        col: region.position.col + region.size.cols,
    }
}
