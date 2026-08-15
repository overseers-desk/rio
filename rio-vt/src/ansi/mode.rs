/// Wrapper for the ANSI modes.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Mode {
    /// Known ANSI mode.
    Named(NamedMode),
    /// Unidentified publc mode.
    Unknown(u16),
}

impl Mode {
    pub fn new(mode: u16) -> Self {
        match mode {
            4 => Self::Named(NamedMode::Insert),
            20 => Self::Named(NamedMode::LineFeedNewLine),
            _ => Self::Unknown(mode),
        }
    }

    /// Get the raw value of the mode.
    pub fn raw(self) -> u16 {
        match self {
            Self::Named(named) => named as u16,
            Self::Unknown(mode) => mode,
        }
    }
}

impl From<NamedMode> for Mode {
    fn from(value: NamedMode) -> Self {
        Self::Named(value)
    }
}

/// ANSI modes.
#[repr(u16)]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum NamedMode {
    /// IRM Insert Mode.
    Insert = 4,
    LineFeedNewLine = 20,
}

/// Wrapper for the private DEC modes.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum PrivateMode {
    /// Known private mode.
    Named(NamedPrivateMode),
    /// Unknown private mode.
    Unknown(u16),
}

impl PrivateMode {
    pub fn new(mode: u16) -> Self {
        match mode {
            1 => Self::Named(NamedPrivateMode::CursorKeys),
            3 => Self::Named(NamedPrivateMode::ColumnMode),
            6 => Self::Named(NamedPrivateMode::Origin),
            7 => Self::Named(NamedPrivateMode::LineWrap),
            9 => Self::Named(NamedPrivateMode::ReportX10MouseClicks),
            12 => Self::Named(NamedPrivateMode::BlinkingCursor),
            25 => Self::Named(NamedPrivateMode::ShowCursor),
            45 => Self::Named(NamedPrivateMode::ReverseWrapInline),
            47 => Self::Named(NamedPrivateMode::SwapScreen),
            69 => Self::Named(NamedPrivateMode::LeftRightMargin),
            1000 => Self::Named(NamedPrivateMode::ReportMouseClicks),
            1002 => Self::Named(NamedPrivateMode::ReportCellMouseMotion),
            1003 => Self::Named(NamedPrivateMode::ReportAllMouseMotion),
            1004 => Self::Named(NamedPrivateMode::ReportFocusInOut),
            1005 => Self::Named(NamedPrivateMode::Utf8Mouse),
            1006 => Self::Named(NamedPrivateMode::SgrMouse),
            1007 => Self::Named(NamedPrivateMode::AlternateScroll),
            1042 => Self::Named(NamedPrivateMode::UrgencyHints),
            1045 => Self::Named(NamedPrivateMode::ReverseWrapExtend),
            1047 => Self::Named(NamedPrivateMode::SwapScreenAndClearOnExit),
            1049 => Self::Named(NamedPrivateMode::SwapScreenAndSetRestoreCursor),
            2004 => Self::Named(NamedPrivateMode::BracketedPaste),
            2026 => Self::Named(NamedPrivateMode::SyncUpdate),
            2027 => Self::Named(NamedPrivateMode::GraphemeCluster),
            _ => Self::Unknown(mode),
        }
    }

    /// Get the raw value of the mode.
    pub fn raw(self) -> u16 {
        match self {
            Self::Named(named) => named as u16,
            Self::Unknown(mode) => mode,
        }
    }
}

impl From<NamedPrivateMode> for PrivateMode {
    fn from(value: NamedPrivateMode) -> Self {
        Self::Named(value)
    }
}

/// Private DEC modes.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum NamedPrivateMode {
    CursorKeys = 1,
    /// Select 80 or 132 columns per page (DECCOLM).
    ///
    /// CSI ? 3 h -> set 132 column font.
    /// CSI ? 3 l -> reset 80 column font.
    ///
    /// Additionally,
    ///
    /// * set margins to default positions
    /// * erases all data in page memory
    /// * resets DECLRMM to unavailable
    /// * clears data from the status line (if set to host-writable)
    ColumnMode = 3,
    Origin = 6,
    LineWrap = 7,
    /// X10 mouse reporting.
    ///
    /// Reports button presses only: no releases, no motion, and no modifier
    /// bits. Superseded by [`Self::ReportMouseClicks`], and mutually exclusive
    /// with it.
    ReportX10MouseClicks = 9,
    BlinkingCursor = 12,
    ShowCursor = 25,
    /// Reverse-wraparound, inline (xterm patch 383 onwards).
    ///
    /// Backspacing off the left margin moves to the right margin of the
    /// row above, but only when that row wrapped into this one, which
    /// keeps the movement inside the logical line a program is editing.
    /// Requires [`Self::LineWrap`].
    ReverseWrapInline = 45,
    /// Use the alternate screen buffer, xterm.
    ///
    /// The bare switch, and the oldest of the three: it neither saves
    /// the cursor nor clears either screen, so whatever the alternate
    /// screen held from a previous visit is still on it.
    SwapScreen = 47,
    /// DECLRMM - left and right margin mode.
    ///
    /// While set, DECSLRM's margins bound scrolling, insertion,
    /// deletion and autowrap; while reset the margins are the screen
    /// edges and `CSI Pl ; Pr s` means DECSC instead of DECSLRM.
    LeftRightMargin = 69,
    ReportMouseClicks = 1000,
    ReportCellMouseMotion = 1002,
    ReportAllMouseMotion = 1003,
    ReportFocusInOut = 1004,
    Utf8Mouse = 1005,
    SgrMouse = 1006,
    AlternateScroll = 1007,
    UrgencyHints = 1042,
    /// Reverse-wraparound, extended (xterm patch 383 onwards).
    ///
    /// [`Self::ReverseWrapInline`]'s behaviour before it was narrowed:
    /// the backwards move ignores whether the row above wrapped, and
    /// leaving the top margin lands on the bottom one.
    ReverseWrapExtend = 1045,
    /// Use the alternate screen buffer, clearing it on the way out,
    /// xterm.
    ///
    /// [`Self::SwapScreen`] plus the clear, and note which end it is
    /// on: 1047 blanks the alternate screen as it *leaves* it, where
    /// [`Self::SwapScreenAndSetRestoreCursor`] blanks it as it enters.
    SwapScreenAndClearOnExit = 1047,
    /// Use the alternate screen buffer, saving the cursor and clearing
    /// the screen on the way in, xterm.
    ///
    /// The combination of 1047 and 1048 that terminfo-based programs
    /// are told to use in place of [`Self::SwapScreen`].
    SwapScreenAndSetRestoreCursor = 1049,
    BracketedPaste = 2004,
    /// The mode is handled automatically by [`Processor`].
    SyncUpdate = 2026,
    /// Grapheme cluster processing (contour's terminal-unicode-core).
    ///
    /// When set, incoming text is segmented into UAX #29 extended
    /// grapheme clusters: a multi-codepoint cluster (a ZWJ emoji, a
    /// conjunct) occupies one cell slot instead of one slot per
    /// width-bearing codepoint. Queryable via DECRQM, which is how
    /// applications detect support. Default: reset.
    GraphemeCluster = 2027,
}

/// Mode for clearing line.
///
/// Relative to cursor.
#[derive(Debug)]
pub enum LineClearMode {
    /// Clear right of cursor.
    Right,
    /// Clear left of cursor.
    Left,
    /// Clear entire line.
    All,
}

/// Mode for clearing terminal.
///
/// Relative to cursor.
#[derive(Debug)]
pub enum ClearMode {
    /// Clear below cursor.
    Below,
    /// Clear above cursor.
    Above,
    /// Clear entire terminal.
    All,
    /// Clear 'saved' lines (scrollback).
    Saved,
}

/// Mode for clearing tab stops.
#[derive(Debug)]
pub enum TabulationClearMode {
    /// Clear stop under cursor.
    Current,
    /// Clear all stops.
    All,
}
