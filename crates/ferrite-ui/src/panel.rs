//! What the drawing code needs from a panel: the ST7789 on the radio (st7789.rs), a frame buffer on the
//! host (sim.rs). Portrait, 240 x 320, RGB565.

pub const W: i32 = 240;
pub const H: i32 = 320;

/// [`Panel::row_hint`]'s flags: the row is selected, has the not-default dot (MENU-12), is greyed (MENU-14).
pub const ROW_SEL: u8 = 1;
pub const ROW_DOT: u8 = 2;
pub const ROW_GREY: u8 = 4;

pub trait Panel {
    /// Inclusive; starts a RAM write. Pixels then fill it row by row.
    fn window(&mut self, x0: i32, y0: i32, x1: i32, y1: i32);
    /// `count` pixels of one colour.
    fn push(&mut self, color: u16, count: u32);
    fn push_buf(&mut self, px: &[u16]);
    /// The text just drawn into the box (x0, y0)-(x1, y1) inclusive, before its pixels: for the simulator's
    /// end-to-end tests, which read the screen as text. Panels ignore it (the radio's inlines to nothing).
    #[inline(always)]
    fn text_hint(&mut self, _x0: i32, _y0: i32, _x1: i32, _y1: i32, _s: &[u8]) {}
    /// The font and colours of the text whose [`Panel::text_hint`] comes next (LINK-19.5: the readback's screen
    /// texts). Panels ignore it.
    #[inline(always)]
    fn text_style(&mut self, _f: &'static crate::font4::Font4, _fg: u16, _bg: u16) {}
    /// A mask (an icon, a dot) about to be drawn in the box (x0, y0)-(x1, y1) inclusive, in `c` (LINK-19.5's
    /// listener: the screen as drawn). Panels ignore it.
    #[inline(always)]
    fn mask_hint(&mut self, _x0: i32, _y0: i32, _x1: i32, _y1: i32, _c: u16) {}
    /// A list or table row about to be drawn (LINK-19's readback: its `row` lines come from the drawing): the number
    /// it shows (0 none), its name and its whole value (before any cut), and [`ROW_SEL`], [`ROW_DOT`], [`ROW_GREY`].
    /// Panels ignore it.
    #[inline(always)]
    fn row_hint(&mut self, _num: u8, _name: &[u8], _value: &[u8], _flags: u8) {}
    /// A help box about to be drawn (LINK-19's `help` line): where it is (the item's path) and its text. Panels
    /// ignore it.
    #[inline(always)]
    fn help_hint(&mut self, _at: &[u8], _text: &[u8]) {}
    /// The plain readback's own line for the screen (LINK-19.9, ferrite#464: `value`, `ask`, `setup`, ...), written by
    /// the screen's drawing where it has the values at hand: each call is one line, in drawing order; Some(the line to
    /// write) when it is the one wanted. Panels have none.
    #[inline(always)]
    fn line_hint(&mut self) -> Option<&mut crate::text::Buf<256>> {
        None
    }
    /// This panel only reads the texts (LINK-19.5's listener): the drawing stops after each text's hint, no glyph
    /// is rasterised. Only the listener says so.
    #[inline(always)]
    fn text_only(&self) -> bool {
        false
    }
    /// The rows y0..y1 this panel keeps; drawing may skip the others. A band of an off-screen canvas keeps a few
    /// (canvas.rs); the panel itself keeps all, which compiles to nothing.
    #[inline(always)]
    fn rows(&self) -> (i32, i32) {
        (0, H)
    }
    /// Input (a key or knob step) is waiting: a long redraw that can be finished later (the scope's bars, home's
    /// strip) stops here, so the input is handled first (SCOPE-14). Only the radio's panel ever says so.
    #[inline(always)]
    fn input_pending(&self) -> bool {
        false
    }
    /// Drawing here is off the screen already (a band of a canvas): a canvas inside draws straight into it.
    #[inline(always)]
    fn offscreen(&self) -> bool {
        false
    }
    /// A canvas recording its drawing to replay into each band (DISP-29): the drawing primitives go there instead.
    #[inline(always)]
    fn rec(&mut self) -> Option<&mut dyn crate::canvas::Record> {
        None
    }
}
