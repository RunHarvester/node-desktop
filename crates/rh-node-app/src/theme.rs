//! RunHarvester Control Center colours (the website's design system with the app surface overrides) laid out as
//! glass: light and dark palettes whose surfaces are translucent tints over the system's backdrop blur. Where there is no blur ([`Material::Opaque`]) the
//! same tokens are laid over the opaque canvas, so both branches share one palette, rims, radii and shadows.
//!
//! The glass is the window, the sidebar and the compact column; the cards that hold data are nearly opaque, as the
//! content area of Finder is, so numbers never sit on a moving backdrop. GPUI also adds the alpha of stacked quads
//! (`dst.a + src.a`) instead of compositing it, so over a bright backdrop a translucent light fill on the window tint
//! would make the area darker, not lighter: another reason for opaque cards.

use std::sync::OnceLock;

use gpui::{BoxShadow, Pixels, Rgba, Window, WindowAppearance, point, px, rgb, rgba};

use crate::material::{self, Material};

pub const RADIUS_BADGE: Pixels = px(3.);
/// Buttons, menu rows and the sidebar's selection plate.
pub const RADIUS_CONTROL: Pixels = px(6.);
pub const RADIUS_CARD: Pixels = px(8.);
/// Menus, dialogs and tooltips.
pub const RADIUS_OVERLAY: Pixels = px(10.);

pub const TEXT_BODY: Pixels = px(14.);
pub const TEXT_NOTE: Pixels = px(13.);
pub const TEXT_TECHNICAL: Pixels = px(12.);
pub const TEXT_LABEL: Pixels = px(11.);
pub const TEXT_SECTION: Pixels = px(16.);
pub const LEADING_BODY: Pixels = px(20.);
pub const LEADING_TECHNICAL: Pixels = px(18.);

const FOCUS_RING_WIDTH: Pixels = px(3.);
const LOGO_RED: u32 = 0xf0152a;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    /// The window tint over the Acrylic: ~50% in dark and ~45% in light, opaque on the matte branch.
    pub canvas: Rgba,
    /// A card: nearly opaque, the first level above the canvas.
    pub surface: Rgba,
    /// Menus, dialogs and tooltips: opaque, so the content under them never ghosts through their text, and the same
    /// colour as a card looks, so they read as the same surface.
    pub raised: Rgba,
    pub sunken: Rgba,
    pub input: Rgba,
    /// A secondary button at rest and hovered; the second glass level, used only on small controls.
    pub control: Rgba,
    pub control_hover: Rgba,
    pub hover: Rgba,
    pub pressed: Rgba,
    /// The sidebar's selected item.
    pub selected: Rgba,
    pub text: Rgba,
    pub text_2: Rgba,
    pub text_3: Rgba,
    pub text_off: Rgba,
    pub border: Rgba,
    pub border_strong: Rgba,
    pub border_subtle: Rgba,
    pub divider: Rgba,
    pub brand: Rgba,
    pub brand_hover: Rgba,
    pub brand_active: Rgba,
    pub brand_soft: Rgba,
    pub accent: Rgba,
    pub on_brand: Rgba,
    pub selection: Rgba,
    pub ok: Rgba,
    pub ok_bg: Rgba,
    pub ok_solid: Rgba,
    pub warn: Rgba,
    pub warn_bg: Rgba,
    pub err: Rgba,
    pub err_bg: Rgba,
    pub err_solid: Rgba,
    pub info: Rgba,
    pub info_bg: Rgba,
    /// Live chart series: download and upload, kept apart from the brand red so red can mean an error.
    pub chart_down: Rgba,
    pub chart_up: Rgba,
    /// The red of the logo mark; identical in both themes.
    pub logo_mark: Rgba,
    pub idle: Rgba,
    pub track: Rgba,
    pub track_hover: Rgba,
    pub knob: Rgba,
    pub focus: Rgba,
    pub overlay: Rgba,
    /// The only shadow there is, under overlays: soft and faint (at most 12 %).
    pub shadow: Rgba,
}

/// `light` or `dark` forces a theme, e.g. to check both on one machine; otherwise the system setting wins.
const ENV_THEME: &str = "RH_NODE_THEME";

fn forced_dark() -> Option<bool> {
    static FORCED: OnceLock<Option<bool>> = OnceLock::new();

    *FORCED.get_or_init(|| match std::env::var(ENV_THEME).as_deref() {
        Ok("dark") => Some(true),
        Ok("light") => Some(false),
        _ => None,
    })
}

/// The theme in use: the override, else the system's.
pub fn is_dark(window: &Window) -> bool {
    forced_dark().unwrap_or(matches!(
        window.appearance(),
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    ))
}

impl Theme {
    pub fn of(window: &Window) -> Self {
        Self::new(is_dark(window), material::current())
    }

    fn new(dark: bool, material: Material) -> Self {
        let glass = if dark { Self::dark() } else { Self::light() };

        match material {
            Material::Glass => glass,
            Material::Opaque => glass.matte(),
        }
    }

    /// The same palette without a backdrop: each translucent token is laid over the canvas at full opacity.
    fn matte(self) -> Self {
        let base = Rgba { a: 1.0, ..self.canvas };
        let flat = |token: Rgba| over(base, token);

        Self {
            canvas: base,
            surface: flat(self.surface),
            raised: flat(self.raised),
            sunken: flat(self.sunken),
            input: flat(self.input),
            control: flat(self.control),
            control_hover: flat(self.control_hover),
            hover: flat(self.hover),
            pressed: flat(self.pressed),
            selected: flat(self.selected),
            border: flat(self.border),
            border_strong: flat(self.border_strong),
            border_subtle: flat(self.border_subtle),
            divider: flat(self.divider),
            brand_soft: flat(self.brand_soft),
            selection: flat(self.selection),
            ok_bg: flat(self.ok_bg),
            warn_bg: flat(self.warn_bg),
            err_bg: flat(self.err_bg),
            info_bg: flat(self.info_bg),
            ..self
        }
    }

    fn light() -> Self {
        Self {
            canvas: rgba(0xf4f5f873),
            surface: rgba(0xfffffff0),
            raised: rgb(0xffffff),
            sunken: rgba(0x0000000a),
            input: rgba(0xfffffffa),
            control: rgba(0xfffffffa),
            control_hover: rgb(0xffffff),
            hover: rgba(0x0000000d),
            pressed: rgba(0x00000017),
            selected: rgba(0xfffffff0),
            text: rgb(0x0e1118),
            text_2: rgb(0x626875),
            text_3: rgb(0x737987),
            text_off: rgb(0xa8adb7),
            border: rgba(0x00000017),
            border_strong: rgba(0x00000029),
            border_subtle: rgba(0x0000000f),
            divider: rgba(0x00000014),
            brand: rgb(0xc40828),
            brand_hover: rgb(0xb40423),
            brand_active: rgb(0x98031e),
            brand_soft: rgb(0xfff1f3),
            accent: rgb(0xb40423),
            on_brand: rgb(0xffffff),
            selection: rgb(0xf9d8df),
            ok: rgb(0x087a3e),
            ok_bg: rgb(0xecfdf3),
            ok_solid: rgb(0x12b053),
            warn: rgb(0xb54708),
            warn_bg: rgb(0xfff6ed),
            err: rgb(0xb42318),
            err_bg: rgb(0xfef3f2),
            err_solid: rgb(0xd92d20),
            info: rgb(0x176ba6),
            info_bg: rgb(0xeff8ff),
            chart_down: rgb(0x2563eb),
            chart_up: rgb(0x475569),
            logo_mark: rgb(LOGO_RED),
            idle: rgb(0xa8adb7),
            track: rgb(0xd2d4d9),
            track_hover: rgb(0xa8adb7),
            knob: rgb(0xffffff),
            focus: rgba(0xc4082829),
            overlay: rgba(0x05070b85),
            shadow: rgba(0x1018281f),
        }
    }

    fn dark() -> Self {
        Self {
            canvas: rgba(0x0e121880),
            surface: rgba(0x1a1e23f2),
            raised: rgb(0x1a1e23),
            sunken: rgba(0x00000038),
            input: rgba(0x00000040),
            control: rgba(0xffffff14),
            control_hover: rgba(0xffffff1f),
            hover: rgba(0xffffff12),
            pressed: rgba(0xffffff26),
            selected: rgba(0xffffff1f),
            text: rgb(0xf5f6f8),
            text_2: rgb(0xb8bec8),
            text_3: rgb(0x8a93a1),
            text_off: rgb(0x626b78),
            border: rgba(0xffffff1a),
            border_strong: rgba(0xffffff2e),
            border_subtle: rgba(0xffffff12),
            divider: rgba(0xffffff14),
            brand: rgb(0xd8173a),
            brand_hover: rgb(0xc40828),
            brand_active: rgb(0xa60622),
            brand_soft: rgba(0xd8173a17),
            accent: rgb(0xff647c),
            on_brand: rgb(0xffffff),
            selection: rgba(0xff647c47),
            ok: rgb(0x4ade80),
            ok_bg: rgba(0x36c76c21),
            ok_solid: rgb(0x36c76c),
            warn: rgb(0xfdba74),
            warn_bg: rgba(0xf59e0b24),
            err: rgb(0xfda29b),
            err_bg: rgba(0xf25f5c24),
            err_solid: rgb(0xb4232d),
            info: rgb(0x60a5fa),
            info_bg: rgba(0x4da3ff24),
            chart_down: rgb(0x60a5fa),
            chart_up: rgb(0xe2e8f0),
            logo_mark: rgb(LOGO_RED),
            idle: rgb(0x626b78),
            track: rgb(0x3a4451),
            track_hover: rgb(0x4d5562),
            knob: rgb(0xf5f6f8),
            focus: rgba(0xff647c47),
            overlay: rgba(0x000000b8),
            shadow: rgba(0x0000001f),
        }
    }

    /// The web's `--hv-shadow-focus`: a 3px ring with no blur.
    pub fn focus_ring(&self) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: self.focus.into(),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: FOCUS_RING_WIDTH,
        }]
    }

    /// Under overlays only: one soft, faint shadow (blur 24 px, alpha 12 %), so a menu lifts off the cards behind it.
    /// Cards, buttons and the sidebar plate have none; an even hairline border is all they have.
    pub fn overlay_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: self.shadow.into(),
            offset: point(px(0.), px(8.)),
            blur_radius: px(24.),
            spread_radius: px(0.),
        }]
    }
}

/// `top` laid over `base`, as the opaque colour the eye sees.
fn over(base: Rgba, top: Rgba) -> Rgba {
    let blend = |base: f32, top_channel: f32| top_channel * top.a + base * (1.0 - top.a);

    Rgba {
        r: blend(base.r, top.r),
        g: blend(base.g, top.g),
        b: blend(base.b, top.b),
        a: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alphas(theme: &Theme) -> [f32; 6] {
        [
            theme.canvas.a,
            theme.surface.a,
            theme.control.a,
            theme.border.a,
            theme.hover.a,
            theme.selected.a,
        ]
    }

    #[test]
    fn glass_tints_the_window_by_theme_and_the_matte_branch_is_fully_opaque() {
        // About 50% dark and 45% light over the Acrylic, so text stays readable over any wallpaper.
        assert!((Theme::new(true, Material::Glass).canvas.a - 0.50).abs() < 0.01);
        assert!((Theme::new(false, Material::Glass).canvas.a - 0.45).abs() < 0.01);

        for dark in [true, false] {
            assert!(
                alphas(&Theme::new(dark, Material::Glass)).iter().all(|a| *a < 1.0),
                "glass surfaces are translucent"
            );
            assert!(
                alphas(&Theme::new(dark, Material::Opaque)).iter().all(|a| *a == 1.0),
                "matte surfaces are opaque"
            );
        }
    }

    #[test]
    fn the_matte_palette_is_the_glass_palette_laid_over_the_canvas() {
        let glass = Theme::new(false, Material::Glass);
        let matte = Theme::new(false, Material::Opaque);
        let lifted = over(Rgba { a: 1.0, ..glass.canvas }, glass.surface);

        assert_eq!(
            (matte.surface.r, matte.surface.g, matte.surface.b),
            (lifted.r, lifted.g, lifted.b)
        );
        assert_eq!(matte.text.r, glass.text.r, "text and brand colours are not tinted");
    }
}
