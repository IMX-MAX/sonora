use gpui::prelude::*;
use gpui::{App, Hsla, Pixels, px};

use crate::theme::ActiveTheme as _;

/// How much of the popover colour a glass control keeps over what it blurs.
pub const GLASS_FILL: f32 = 0.2;
/// How hard a glass control blurs what is behind it.
pub const GLASS_BLUR: Pixels = px(8.);
/// Raised surfaces retain contrast even over bright artwork, while a faint backdrop remains visible.
const POPOVER_FILL: f32 = 0.82;
/// How far a frosted bar mixes what passes under it towards the popover colour, how far it
/// blurs it and how much it saturates it first. The fill and the blur are thicker than a
/// menu's, since a bar sits over the page for good and its text has to read over whatever
/// scrolls by. The saturation lets the colours under the fill come through as a glow, so the
/// bar still reads as glass.
const BAR_FILL: f32 = 0.7;
const BAR_BLUR: Pixels = px(18.);
const BAR_SATURATION: f32 = 1.8;

/// The glass look: how far in from its edge a surface bends what is under it and how bright
/// the light along that edge is, then how far it blurs, saturates and fills, all thinner than
/// the frost so what passes under the pane stays recognisable through it.
const LENS_RIM: Pixels = px(14.);
const LENS_LIGHT: f32 = 0.55;
const LENS_BLUR: Pixels = px(5.);
const LENS_SATURATION: f32 = 1.5;
/// The fill of the glass at its most solid and at its clearest, between which the clarity
/// setting picks, and the clarity a fresh install starts at.
const LENS_FILL_DENSE: f32 = 0.9;
const LENS_FILL_CLEAR: f32 = 0.04;
pub const GLASS_CLARITY: f32 = 0.65;

/// Whether frosted surfaces are drawn as thick glass: a thin blur that the rim bends like the
/// edge of a lens, with a line of light along it. It only shows where `blurring` does.
pub fn glassy(cx: &App) -> bool {
    cx.theme().glass && cx.theme().blur
}

/// How much of the popover colour the glass keeps over what it bends, by the clarity setting.
fn lens_fill(cx: &App) -> f32 {
    LENS_FILL_DENSE + (LENS_FILL_CLEAR - LENS_FILL_DENSE) * cx.theme().glass_clarity
}

/// Draws the backdrop an element blurs as thick glass when the glass look is on, and leaves
/// it as it is otherwise. For a frost that sits under a panel of its own.
pub fn pane<E: Styled>(element: E, cx: &App) -> E {
    match glassy(cx) {
        true => lens(element),
        false => element,
    }
}

/// Turns an element that already blurs its backdrop into a pane of thick glass.
fn lens<E: Styled>(element: E) -> E {
    element
        .backdrop_blur(LENS_BLUR)
        .backdrop_saturate(LENS_SATURATION)
        .backdrop_lens(LENS_RIM, LENS_LIGHT)
}

/// Whether a surface that only frosts for the look of it should frost at all. A backdrop blur
/// is the priciest thing the renderer does per frame, so the setting turns those off and each
/// one falls back to a flat fill. The settings header and the fullscreen chrome frost whatever
/// it answers: their haze is what keeps text readable over the content passing under it.
pub fn blurring(cx: &App) -> bool {
    cx.theme().blur
}

/// Styles an element as frosted glass: a faint popover fill over a hard blur of
/// whatever it floats on. Over a flat colour the blur shows nothing, so the fill is all
/// that separates the control from the page there. A site the blur setting reaches asks
/// `blurring` before calling this, since the thin fill needs the wash to read.
pub fn glass<E: Styled>(element: E, cx: &App) -> E {
    let theme = cx.theme();

    let element = element
        .bg(theme.popover.opacity(GLASS_FILL))
        .backdrop_blur(GLASS_BLUR);
    match glassy(cx) {
        true => lens(element),
        false => element,
    }
}

/// The fill shared by context menus and raised translucent panels. With blur disabled it
/// becomes opaque, since there is no wash behind the text to preserve its contrast.
pub fn popover_fill(cx: &App) -> Hsla {
    let theme = cx.theme();
    match blurring(cx) {
        true if glassy(cx) => theme.popover.opacity(lens_fill(cx)),
        true => theme.popover.opacity(POPOVER_FILL),
        false => theme.popover,
    }
}

/// Gives a raised panel the same fill, foreground and backdrop blur as a context menu.
pub fn popover_surface<E: Styled>(element: E, cx: &App) -> E {
    let element = element
        .bg(popover_fill(cx))
        .text_color(cx.theme().popover_foreground);
    match (blurring(cx), glassy(cx)) {
        (true, true) => lens(frost(element)),
        (true, false) => frost(element),
        (false, _) => element,
    }
}

/// Styles chrome that stays over scrolling content, the player bar and a table's head: a wide,
/// saturated blur mixed most of the way to the popover colour at the window's own opacity. On a
/// see-through window the bar then hides most of what scrolls under it, and over the page's own
/// ground lets the desktop through as much as the page does. Artwork under it hides the desktop
/// itself, and the bar keeps a little of that density there, as glass would. The caller asks
/// `blurring` first, since without the blur the text would sit on the bare page.
pub fn bar_surface<E: Styled>(element: E, cx: &App) -> E {
    let theme = cx.theme();
    match glassy(cx) {
        true => lens(element).backdrop_tint(theme.popover.opacity(theme.opacity), lens_fill(cx)),
        false => element
            .backdrop_blur(BAR_BLUR)
            .backdrop_saturate(BAR_SATURATION)
            .backdrop_tint(theme.popover.opacity(theme.opacity), BAR_FILL),
    }
}

/// Blurs what is behind an element by the glass width and nothing more, for a hover fill
/// that is already translucent. Only hovers that float over real content go through it;
/// on flat paint the blur shows nothing, so those stay plain fills. The caller asks
/// `blurring` first, since this one has no theme to read.
pub fn frost<E: Styled>(element: E) -> E {
    element.backdrop_blur(GLASS_BLUR)
}
