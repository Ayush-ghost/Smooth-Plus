//! One screen: its two windows, the islands and whatever is open above them.
use crate::clips::Flight;
use crate::layout;
use crate::state::*;
use crate::surface::{px, Cx, Place, Surface};
use crate::ui::{Ctx, Spot};
use crate::views;
use crate::win;
use smooth_compose::parts::{Frame, Lens};
use smooth_compose::play::{Away, Carrier, Held, Touch};
use smooth_compose::{Backdrop, Bitmap, Gfx, GlassStyle, Layer, Thumbs};
use smooth_core::color::Color;
use smooth_core::config::{Edge, Island};
use smooth_core::{rect, Rect};
use smooth_motion::Motion;
use smooth_platform::taskbar::Strip;
use smooth_platform::util::Monitor;
use smooth_platform::wins::{Landing, StripCapture};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;

/// Something open on a screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub what: What,
    pub monitor: isize,
    /// What it belongs to: an island, a button, the point of a click.
    pub from: Rect,
}

/// A window taken from the bar by its picture, on its way to another place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cargo {
    pub win: isize,
    /// The pointer, on the desktop, and where on the picture it holds it, in units of the interface.
    pub at: (i32, i32),
    pub grip: (f32, f32),
    /// The part of the desktop where letting go puts it back.
    pub home: Rect,
    /// Where it goes when it is let go now, if anywhere.
    pub to: Option<Landing>,
}

/// Which island a panel grows out of, if it does.
pub fn grows_from(st: &State, w: &What) -> Option<Island> {
    if st.cfg.bar.floating_panels {
        None
    } else {
        panel_owner(w)
    }
}

/// The island that normally expands, even when the panel is set to float.
pub fn panel_owner(w: &What) -> Option<Island> {
    match w {
        What::Home | What::Start | What::Code | What::Clips | What::Shot | What::Update => Some(Island::Pill),
        What::Quick(_) => Some(Island::Status),
        _ => None,
    }
}
pub fn in_the_middle(w: &What) -> bool {
    matches!(w, What::Settings(_) | What::Welcome(_) | What::Switcher)
}

/// How much of the bar a screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Here,
    /// Only the pill, because it has something to say.
    Pill,
    /// Nothing of it, but there is a panel in the middle of the screen.
    Panel,
    /// Nothing at all, and the window is gone too.
    Gone,
}

/// What decides about that.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene {
    /// The bar is not wanted right now.
    pub away: bool,
    /// The pointer called it back.
    pub revealed: bool,
    /// Something belonging to the bar is open.
    pub used: bool,
    pub middle: bool,
    pub news: bool,
}
impl Side {
    pub fn of(s: Scene) -> Side {
        match s {
            _ if !s.away || s.revealed || s.used => Side::Here,
            _ if s.news => Side::Pill,
            _ if s.middle => Side::Panel,
            _ => Side::Gone,
        }
    }
    pub fn shows(self, i: Island) -> bool {
        match self {
            Side::Here => true,
            Side::Pill => i == Island::Pill,
            Side::Panel | Side::Gone => false,
        }
    }
}

#[derive(Default, Clone)]
pub struct Shown {
    pub panel: Option<Panel>,
    pub menu: Option<Panel>,
    pub tip: Option<Panel>,
    /// The colour preview outlives hover and the bar itself.
    pub picker: Option<Panel>,
    /// An island under the pointer while it is being dragged, and the pointer's place.
    pub held: Option<(Island, f32)>,
    pub cargo: Option<Cargo>,
}

/// The layers of a screen, from the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Menu,
    Sheet,
    Pop,
    Bar(Island),
}

pub struct Overlay {
    pub m: Monitor,
    pub scale: f32,
    pub ctx: Ctx,
    pub show: isize,
    pub input: isize,
    pub input_bounds: (i32, i32, i32, i32),
    gfx: Rc<Gfx>,
    _target: DesktopWindowTarget,
    /// The islands, and what opens above them.
    bars: ContainerVisual,
    panels: ContainerVisual,
    touch: Touch,
    style: GlassStyle,
    live_style: Option<GlassStyle>,
    /// Frosted blurred live Liquid Glass for large text surfaces (Start, Settings, Quick, menus).
    live_panel_style: Option<GlassStyle>,
    /// `(layer, x, y, w, h, hash)` of the 1/2-scale live capture behind compact bar islands only.
    live_strip: Option<(Layer, i32, i32, i32, i32, u64)>,
    /// `(layer, x, y, w, h, hash)` of the 1/4-scale blurred capture for open panels/menus only.
    live_panel_layer: Option<(Layer, i32, i32, i32, i32, u64)>,
    /// Reused GDI capture buffers & blur scratch buffer (cleared when Liquid Glass or panels close).
    bar_capture: StripCapture,
    panel_capture: StripCapture,
    panel_blur_tmp: Vec<u8>,
    capture_excluded: bool,
    wall: Option<Layer>,
    lens: Lens,
    thumbs: Thumbs,
    thumbs_at: Option<Instant>,
    thumbs_for: Vec<(isize, Rect)>,
    strip: Option<Strip>,
    strip_at: Option<Instant>,
    pub bar: Vec<(Island, Surface)>,
    /// What takes each of them over the edge and back.
    carriers: Vec<(Island, Carrier)>,
    pop: Option<Surface>,
    sheet: Option<Surface>,
    menu: Option<Surface>,
    tip: Option<Surface>,
    /// The picture under the pointer, and the outline and the shade of the place the window goes to.
    cargo: Option<Surface>,
    target: Option<[Frame; 2]>,
    leaving: Vec<(Surface, Option<Carrier>)>,
    /// Drag previews fading out after a drop, and when to remove them.
    fading_drags: Vec<(ContainerVisual, Instant)>,
    /// Only one screenshot can own the pill. Fading clipboard drags are independent.
    shot_flight: Option<ContainerVisual>,
    /// What is being dragged out of the stash.
    held: Option<Held>,
    region: Vec<(i32, i32, i32, i32, i32)>,
    pub side: Side,
    /// The pill is out without the others, so it takes the middle of the screen.
    alone: bool,
    /// What was out of sight goes to its new place unseen.
    unseen: bool,
    /// Something is full screen here, and the edge belongs to it.
    kept_off: bool,
    hide_at: Option<Instant>,
}

impl Overlay {
    pub fn new(gfx: &Rc<Gfx>, st: &State, m: &Monitor) -> Result<Overlay> {
        let (show, input) = win::pair(m.x, m.y, m.w, m.h)?;
        Self::inside(gfx, st, m, show, input).inspect_err(|_| {
            win::destroy(input);
            win::destroy(show);
        })
    }
    fn inside(gfx: &Rc<Gfx>, st: &State, m: &Monitor, show: isize, input: isize) -> Result<Overlay> {
        let scale = m.scale * st.cfg.general.size.factor();
        let c = &gfx.compositor;
        // Not the topmost layer: live pictures of windows go above it.
        let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(smooth_platform::util::hwnd(show), false)? };
        let root = c.CreateContainerVisual()?;
        target.SetRoot(&root)?;
        let (bars, panels) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        let touch = Touch::new(gfx, (620.0 * scale, 150.0 * scale), Self::glow(st))?;
        root.Children()?.InsertAtTop(&touch.visual)?;
        root.Children()?.InsertAtTop(&bars)?;
        root.Children()?.InsertAtTop(&panels)?;
        let o = Overlay {
            ctx: Ctx { apps: 0, monitor: m.id, w: m.w as f32 / scale, h: m.h as f32 / scale },
            m: m.clone(),
            scale,
            show,
            input,
            input_bounds: (0, 0, 1, 1),
            gfx: gfx.clone(),
            _target: target,
            bars,
            panels,
            touch,
            style: GlassStyle::new(gfx, Backdrop::Solid, scale, Self::shadow(st), 0.0, Color::BLACK.alpha(0.0))?,
            live_style: None,
            live_panel_style: None,
            live_strip: None,
            live_panel_layer: None,
            bar_capture: StripCapture::new(),
            panel_capture: StripCapture::new(),
            panel_blur_tmp: Vec::new(),
            capture_excluded: false,
            wall: None,
            lens: Lens::new(gfx)?,
            thumbs: Thumbs::new(show),
            thumbs_at: None,
            thumbs_for: vec![],
            strip: None,
            strip_at: None,
            bar: vec![],
            carriers: vec![],
            pop: None,
            sheet: None,
            menu: None,
            tip: None,
            cargo: None,
            target: None,
            leaving: vec![],
            fading_drags: vec![],
            shot_flight: None,
            held: None,
            region: vec![],
            side: Side::Here,
            alone: false,
            unseen: false,
            kept_off: false,
            hide_at: None,
        };
        win::visible(show, true);
        win::visible(input, true);
        Ok(o)
    }
    fn shadow(st: &State) -> f32 {
        if st.pal.dark {
            1.0
        } else {
            0.55
        }
    }
    fn glow(st: &State) -> Color {
        st.pal.accent.alpha(0.55)
    }
    /// Pixels of the window as units of the interface.
    pub fn point(&self, x: i32, y: i32) -> (f32, f32) {
        (x as f32 / self.scale, y as f32 / self.scale)
    }
    /// Pixels of the desktop as units of the interface on this screen.
    pub fn desktop_point(&self, sx: i32, sy: i32) -> (f32, f32) {
        self.point(sx - self.m.x, sy - self.m.y)
    }

    /// Style used by compact bar islands (clear live Liquid Glass when enabled).
    fn island_style(&self) -> &GlassStyle {
        self.live_style.as_ref().unwrap_or(&self.style)
    }

    /// Style used by large text surfaces (frosted blurred live Liquid Glass when enabled).
    fn panel_style(&self) -> &GlassStyle {
        self.live_panel_style.as_ref().or(self.live_style.as_ref()).unwrap_or(&self.style)
    }

    fn bar_style(&self, what: &What) -> &GlassStyle {
        if matches!(what, What::Island(_)) {
            self.island_style()
        } else {
            self.panel_style()
        }
    }

    fn drop_panel_capture(&mut self, trim: bool) {
        let had = self.live_panel_layer.take().is_some() || self.live_panel_style.take().is_some() || !self.panel_blur_tmp.is_empty();
        self.panel_capture.clear();
        self.panel_blur_tmp = Vec::new();
        if had && trim {
            self.gfx.trim();
            smooth_platform::util::give_back();
        }
    }

    fn drop_live_capture(&mut self, trim: bool) {
        if self.capture_excluded {
            let _ = smooth_platform::wins::exclude_from_capture(self.show, false);
            self.capture_excluded = false;
        }
        let had = self.live_strip.take().is_some() || self.live_style.take().is_some();
        self.bar_capture.clear();
        self.drop_panel_capture(false);
        if (had || trim) && trim {
            self.gfx.trim();
            smooth_platform::util::give_back();
        }
    }

    /// Glass made of a blurred picture of the wallpaper; `None` for live blur or a plain colour.
    pub fn restyle(&mut self, st: &State, motion: Motion, solid: bool, wall: Option<&Rc<Bitmap>>) -> Result<()> {
        let mut wall_scrim = Color::BLACK.alpha(0.0);
        let backdrop = match wall {
            _ if solid => {
                self.wall = None;
                Backdrop::Solid
            }
            Some(b) => {
                let l = self.gfx.layer()?;
                l.paint(b.w as f32, b.h as f32, 1.0, |p| p.image(b, p.area(), 0.0, 1.0))?;
                l.stretch()?;
                let brush = l.brush().cast()?;
                self.wall = Some(l);
                let sy = if st.cfg.bar.edge == Edge::Top { 0 } else { (b.h as i32 * 82) / 100 };
                let sh = (b.h as i32 - sy).max(1);
                let lum = rect_lum(&b.bgra, b.w as i32, b.h as i32, 0, sy, b.w as i32, sh);
                wall_scrim = scrim_for(st.pal.dark, lum, st.cfg.look.liquid_on);
                Backdrop::Wallpaper(brush)
            }
            None => {
                self.wall = None;
                Backdrop::Live
            }
        };
        let strength = Self::shadow(st);
        let liquid = st.cfg.look.liquid_strength();
        if (self.style.shadow_scale - self.scale).abs() > 0.01 || (self.style.shadow_strength - strength).abs() > 0.01 {
            self.style = GlassStyle::new(&self.gfx, backdrop, self.scale, strength, liquid, wall_scrim)?;
        } else {
            self.style = self.style.with_backdrop(&self.gfx, backdrop, liquid, wall_scrim);
        }
        if !st.cfg.look.liquid_on || solid {
            self.drop_live_capture(true);
        } else {
            if let Some((layer, sx, sy, sw, sh, _)) = &self.live_strip {
                if let Ok(brush) = layer.brush().cast() {
                    let old_scrim = self.live_style.as_ref().map_or(wall_scrim, |s| s.scrim);
                    self.live_style = Some(self.style.with_backdrop(&self.gfx, Backdrop::Strip(brush, *sx as f32, *sy as f32, *sw as f32, *sh as f32), liquid, old_scrim));
                }
            }
            if let Some((layer, sx, sy, sw, sh, _)) = &self.live_panel_layer {
                if let Ok(brush) = layer.brush().cast() {
                    let old_scrim = self.live_panel_style.as_ref().map_or_else(|| panel_scrim_for(st.pal.dark, 0.5), |s| s.scrim);
                    self.live_panel_style = Some(self.style.with_backdrop(&self.gfx, Backdrop::Strip(brush, *sx as f32, *sy as f32, *sw as f32, *sh as f32), liquid, old_scrim));
                }
            }
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let bar_style = self.live_style.as_ref().unwrap_or(&self.style);
        let panel_style = self.live_panel_style.as_ref().or(self.live_style.as_ref()).unwrap_or(&self.style);
        for (_, s) in &mut self.bar {
            s.redo(&cx, if matches!(s.what, What::Island(_)) { bar_style } else { panel_style })?;
        }
        for s in [&mut self.pop, &mut self.sheet, &mut self.menu, &mut self.tip, &mut self.cargo].into_iter().flatten() {
            s.redo(&cx, panel_style)?;
        }
        self.target = None;
        self.touch.tint(Self::glow(st))
    }

    /// Compact rect `(x, y, w, h)` covering only the taskbar strip and collapsed islands.
    fn bar_region(&self, st: &State) -> (i32, i32, i32, i32) {
        let strip_h = ((88.0 * self.scale).ceil().max(1.0) as i32).min(self.m.h);
        let (mut l, mut t, mut r, mut b) = if st.cfg.bar.edge == Edge::Top { (0, 0, self.m.w, strip_h) } else { (0, self.m.h - strip_h, self.m.w, self.m.h) };
        for (_, s) in &self.bar {
            if matches!(s.what, What::Island(_)) {
                let p = px(s.rect, self.scale);
                l = l.min((p.x.floor() as i32 - 8).max(0));
                t = t.min((p.y.floor() as i32 - 8).max(0));
                r = r.max((p.right().ceil() as i32 + 8).min(self.m.w));
                b = b.max((p.bottom().ceil() as i32 + 8).min(self.m.h));
            }
        }
        (l, t, (r - l).max(1), (b - t).max(1))
    }

    /// Tight bounding rect `(x, y, w, h)` covering only open panels, menus, tooltips, cargo, and expanded bar islands.
    fn panel_region(&self) -> Option<(i32, i32, i32, i32)> {
        let mut bounds: Option<(i32, i32, i32, i32)> = None;
        let mut add = |s: &Surface| {
            let p = px(s.rect, self.scale);
            let sl = (p.x.floor() as i32 - 12).max(0);
            let st_y = (p.y.floor() as i32 - 12).max(0);
            let sr = (p.right().ceil() as i32 + 12).min(self.m.w);
            let sb = (p.bottom().ceil() as i32 + 12).min(self.m.h);
            bounds = Some(match bounds {
                Some((l, t, r, b)) => (l.min(sl), t.min(st_y), r.max(sr), b.max(sb)),
                None => (sl, st_y, sr, sb),
            });
        };
        for s in [&self.pop, &self.sheet, &self.menu, &self.tip, &self.cargo].into_iter().flatten() {
            add(s);
        }
        for (_, s) in &self.bar {
            if !matches!(s.what, What::Island(_)) {
                add(s);
            }
        }
        bounds.map(|(l, t, r, b)| (l, t, (r - l).max(1), (b - t).max(1)))
    }

    fn apply_bar_style(&mut self, st: &State, motion: Motion, x: i32, y: i32, w: i32, h: i32, scrim: Color) -> bool {
        let Some(brush) = self.live_strip.as_ref().and_then(|s| s.0.brush().cast().ok()) else { return false };
        let style = self.style.with_backdrop(&self.gfx, Backdrop::Strip(brush, x as f32, y as f32, w as f32, h as f32), st.cfg.look.liquid_strength(), scrim);
        self.live_style = Some(style);
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let bar_style = self.live_style.as_ref().unwrap();
        for (_, s) in &mut self.bar {
            if matches!(s.what, What::Island(_)) {
                let _ = s.redo(&cx, bar_style);
            }
        }
        true
    }

    fn apply_live_panel_style(&mut self, st: &State, motion: Motion, x: i32, y: i32, w: i32, h: i32, panel_scrim: Color) -> bool {
        let Some(pb) = self.live_panel_layer.as_ref().and_then(|s| s.0.brush().cast().ok()) else { return false };
        let pstyle = self.style.with_backdrop(&self.gfx, Backdrop::Strip(pb, x as f32, y as f32, w as f32, h as f32), st.cfg.look.liquid_strength(), panel_scrim);
        self.live_panel_style = Some(pstyle);
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let panel_style = self.live_panel_style.as_ref().unwrap();
        for (_, s) in &mut self.bar {
            if !matches!(s.what, What::Island(_)) {
                let _ = s.redo(&cx, panel_style);
            }
        }
        for s in [&mut self.pop, &mut self.sheet, &mut self.menu, &mut self.tip, &mut self.cargo].into_iter().flatten() {
            let _ = s.redo(&cx, panel_style);
        }
        true
    }

    /// Capture the compact taskbar strip (1/2 scale) and, only when open, panels (1/4 scale blurred)
    /// using reused GDI buffers and shared shadow/effect GPU resources.
    pub fn update_live_strip(&mut self, st: &State, motion: Motion) -> bool {
        if !st.cfg.look.liquid_on || !st.look.transparency || st.cfg.look.glass == smooth_core::config::Glass::Solid || self.side == Side::Gone {
            return false;
        }
        if !self.capture_excluded {
            if !smooth_platform::wins::exclude_from_capture(self.show, true) {
                return false;
            }
            self.capture_excluded = true;
        }
        let mut changed = false;
        let liquid = st.cfg.look.liquid_strength();

        // 1. Compact taskbar strip captured directly at 1/2 scale (~165 KB VRAM at 1080p).
        let (bx, by, bw, bh) = self.bar_region(st);
        let (bdw, bdh) = ((bw / 2).max(1), (bh / 2).max(1));
        if let Some(pixels) = self.bar_capture.capture(self.m.x + bx, self.m.y + by, bw, bh, bdw, bdh) {
            let hash = pixels.iter().step_by(16).fold(0xcbf2_9ce4_8422_2325u64, |acc, b| (acc ^ *b as u64).wrapping_mul(0x100_0000_01b3));
            let same_geom = self.live_strip.as_ref().is_some_and(|s| s.1 == bx && s.2 == by && s.3 == bw && s.4 == bh && !s.0.stale());
            let hash_changed = !same_geom || self.live_strip.as_ref().is_some_and(|s| s.5 != hash);
            if hash_changed {
                let mut bar_lum = rect_lum(pixels, bdw, bdh, 0, 0, bdw, bdh);
                for (_, s) in &self.bar {
                    if matches!(s.what, What::Island(_)) {
                        let p = px(s.rect, self.scale);
                        let lx = (p.x as i32 - bx) / 2;
                        let ly = (p.y as i32 - by) / 2;
                        let lum = rect_lum(pixels, bdw, bdh, lx, ly, (p.w as i32 / 2).max(1), (p.h as i32 / 2).max(1));
                        bar_lum = if st.pal.dark { bar_lum.max(lum) } else { bar_lum.min(lum) };
                    }
                }
                let scrim = scrim_for(st.pal.dark, bar_lum, true);
                if same_geom {
                    if self.live_strip.as_ref().unwrap().0.paint(bdw as f32, bdh as f32, 1.0, |p| p.raw(bdw as u32, bdh as u32, pixels)).is_ok() {
                        if let Some(s) = &mut self.live_strip {
                            s.5 = hash;
                        }
                        let need_restyle = self.live_style.as_ref().is_none_or(|s| s.liquid != liquid || s.scrim.r != scrim.r || (s.scrim.a - scrim.a).abs() > 0.04);
                        if need_restyle {
                            let _ = self.apply_bar_style(st, motion, bx, by, bw, bh, scrim);
                        }
                        changed = true;
                    }
                } else if let Ok(l) = self.gfx.layer() {
                    if l.paint(bdw as f32, bdh as f32, 1.0, |p| p.raw(bdw as u32, bdh as u32, pixels)).is_ok() && l.stretch().is_ok() {
                        self.live_strip = Some((l, bx, by, bw, bh, hash));
                        changed |= self.apply_bar_style(st, motion, bx, by, bw, bh, scrim);
                    }
                }
            }
        }

        // 2. Open panels/menus captured independently at 1/4 scale and blurred in-place.
        if let Some((px0, py0, pw, ph)) = self.panel_region() {
            let (pdw, pdh) = ((pw / 4).max(1), (ph / 4).max(1));
            if let Some(pixels) = self.panel_capture.capture(self.m.x + px0, self.m.y + py0, pw, ph, pdw, pdh) {
                let hash = pixels.iter().step_by(8).fold(0xcbf2_9ce4_8422_2325u64, |acc, b| (acc ^ *b as u64).wrapping_mul(0x100_0000_01b3));
                let same_geom = self.live_panel_layer.as_ref().is_some_and(|s| s.1 == px0 && s.2 == py0 && s.3 == pw && s.4 == ph && !s.0.stale());
                let hash_changed = !same_geom || self.live_panel_layer.as_ref().is_some_and(|s| s.5 != hash);
                if hash_changed {
                    let panel_lum = rect_lum(pixels, pdw, pdh, 0, 0, pdw, pdh);
                    blur_bgra(pixels, pdw as usize, pdh as usize, 4, &mut self.panel_blur_tmp);
                    let ps = panel_scrim_for(st.pal.dark, panel_lum);
                    if same_geom {
                        if self.live_panel_layer.as_ref().unwrap().0.paint(pdw as f32, pdh as f32, 1.0, |p| p.raw(pdw as u32, pdh as u32, pixels)).is_ok() {
                            if let Some(s) = &mut self.live_panel_layer {
                                s.5 = hash;
                            }
                            let need_restyle = self.live_panel_style.as_ref().is_none_or(|s| s.liquid != liquid || s.scrim.r != ps.r || (s.scrim.a - ps.a).abs() > 0.04);
                            if need_restyle {
                                let _ = self.apply_live_panel_style(st, motion, px0, py0, pw, ph, ps);
                            }
                            changed = true;
                        }
                    } else if let Ok(l) = self.gfx.layer() {
                        if l.paint(pdw as f32, pdh as f32, 1.0, |p| p.raw(pdw as u32, pdh as u32, pixels)).is_ok() && l.stretch().is_ok() {
                            self.live_panel_layer = Some((l, px0, py0, pw, ph, hash));
                            changed |= self.apply_live_panel_style(st, motion, px0, py0, pw, ph, ps);
                        }
                    }
                }
            }
        } else if self.live_panel_layer.is_some() || self.live_panel_style.is_some() {
            self.drop_panel_capture(true);
        }

        changed
    }

    /// Keep maximised windows off the bar.
    pub fn reserve(&mut self, st: &State, on: bool) {
        if !on {
            self.strip = None;
            self.strip_at = None;
            return;
        }
        let height = (layout::STRIP * self.scale).round() as i32;
        self.strip.get_or_insert_with(|| Strip::new(self.show, win::STRIP)).set(&self.m, st.cfg.bar.edge == Edge::Top, height);
        self.strip_at = Some(Instant::now());
    }
    /// Re-apply the reserved strip if Explorer dropped it from this screen's work area.
    pub fn check_strip(&mut self, st: &State) {
        if self.strip.is_none() || self.strip_at.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
            return;
        }
        let height = (layout::STRIP * self.scale).round() as i32;
        let top = st.cfg.bar.edge == Edge::Top;
        if smooth_platform::taskbar::work_area(self.m.id).is_some_and(|w| smooth_platform::taskbar::strip_uncovered(w, &self.m, top, height)) {
            self.reserve(st, true);
        }
    }
    /// The part of the monitor the bar needs, down to the edge: `left, top, right, bottom`.
    pub fn area(&self, st: &State) -> (i32, i32, i32, i32) {
        let (m, h) = (&self.m, ((layout::STRIP + 4.0 - layout::MARGIN) * self.scale).round() as i32);
        match st.cfg.bar.edge {
            Edge::Bottom => (m.x, m.y + m.h - h, m.x + m.w, m.y + m.h),
            Edge::Top => (m.x, m.y, m.x + m.w, m.y + h),
        }
    }
    pub fn forget_strip(&mut self) {
        self.strip = None;
        self.strip_at = None;
    }

    /// Bring everything on this screen in line with the state.
    pub fn refresh(&mut self, st: &State, motion: Motion, shown: &Shown, dirty: u32) -> Result<()> {
        let sh = self.gfx.shared.clone();
        let mine = |p: &Option<Panel>| p.clone().filter(|p| p.monitor == self.m.id);
        let (panel, menu, tip) = (mine(&shown.panel), mine(&shown.menu), mine(&shown.picker).or_else(|| mine(&shown.tip)));
        let grown = panel.as_ref().and_then(|p| Some((grows_from(st, &p.what)?, views::size(st, &sh, self.ctx, &p.what))));
        let mut places = layout::islands(st, &sh, &mut self.ctx, grown);
        // Adding a pin changes the width of the whole bar. Keep the switches under the pointer.
        if matches!(panel.as_ref().map(|p| &p.what), Some(What::Quick(Quick::Tray))) {
            let old = self.surface(Slot::Bar(Island::Status)).filter(|s| s.what == What::Quick(Quick::Tray));
            if let (Some(old), Some((_, new))) = (old, places.iter().find(|p| p.0 == Island::Status)) {
                let dx = old.rect.x - new.x;
                places.retain_mut(|(i, r)| {
                    r.x += dx;
                    *i == Island::Status || (r.x >= layout::MARGIN && r.right() <= self.ctx.w - layout::MARGIN)
                });
            }
        }
        if self.alone {
            if let Some(p) = places.iter_mut().find(|p| p.0 == Island::Pill) {
                p.1.x = ((self.ctx.w - p.1.w) / 2.0).round();
            }
        }
        if let Some((i, x)) = shown.held {
            if let Some(p) = places.iter_mut().find(|p| p.0 == i) {
                p.1.x = x - p.1.w / 2.0;
            }
        }
        let bottom = st.cfg.bar.edge == Edge::Bottom;
        let edge = if bottom { (0.5, 1.0) } else { (0.5, 0.0) };
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let first = self.bar.is_empty();
        let unseen = std::mem::take(&mut self.unseen);

        let mut old = std::mem::take(&mut self.bar);
        for (i, r) in &places {
            let what = panel.as_ref().map(|p| &p.what).filter(|_| grown.is_some_and(|(owner, _)| owner == *i)).cloned().unwrap_or(What::Island(*i));
            match old.iter().position(|b| b.0 == *i) {
                Some(k) => {
                    let (_, mut s) = old.remove(k);
                    let held = shown.held.is_some_and(|h| h.0 == *i);
                    let was_panel = !matches!(s.what, What::Island(_));
                    let is_panel = !matches!(what, What::Island(_));
                    let opens = !was_panel && is_panel;
                    // Growing swings a little, going back does not.
                    let spring = match panel {
                        _ if held || unseen => None,
                        None if r.w <= s.rect.w && r.h <= s.rect.h => motion.retreat(),
                        _ => motion.panel(),
                    };
                    s.update(&cx, &what, *r, dirty, spring)?;
                    if was_panel != is_panel {
                        s.redo(&cx, self.bar_style(&what))?;
                    }
                    if opens || held {
                        s.glass.lift(0.0, motion.feedback())?;
                        // Panels lie above the other islands.
                        if let Some((_, c)) = self.carriers.iter().find(|c| c.0 == *i) {
                            self.bars.Children()?.Remove(&c.visual)?;
                            self.bars.Children()?.InsertAtTop(&c.visual)?;
                        }
                    }
                    if *i == Island::Apps {
                        s.page.turn(&cx, panel.as_ref().is_some_and(|p| p.what == What::Start))?;
                    }
                    self.bar.push((*i, s));
                }
                None => {
                    let bar_style = self.bar_style(&what);
                    let s = Surface::new(&cx, bar_style, size, &what, *r, edge)?;
                    let c = Carrier::new(&self.gfx, &s.glass)?;
                    self.bars.Children()?.InsertAtTop(&c.visual)?;
                    if first || !self.side.shows(*i) {
                        c.stow()?;
                        s.glass.show()?;
                    } else {
                        s.glass.pop_in(px(*r, self.scale).center_point(), motion.popover())?;
                    }
                    self.carriers.push((*i, c));
                    self.bar.push((*i, s));
                }
            }
        }
        for (i, s) in old {
            s.glass.pop_out(motion.popover())?;
            let c = self.carriers.iter().position(|c| c.0 == i).map(|k| self.carriers.remove(k).1);
            self.leaving.push((s, c));
        }

        if first {
            self.carry(st, motion, None, |i| self.side.shows(i).then_some(true));
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };

        // What floats: at most one popover, one sheet, one menu, one tooltip.
        let floating = |p: &Option<Panel>, sheet: bool| p.clone().filter(|p| grown.is_none() && in_the_middle(&p.what) == sheet);
        let apps = places.iter().find(|i| i.0 == Island::Apps && st.cfg.bar.magnify).map(|i| i.1);
        let rect_of = |p: &Panel| {
            let s = views::size(st, &sh, cx.ctx, &p.what);
            match &p.what {
                w if in_the_middle(w) => layout::middle(cx.ctx, s),
                What::Menu(_) => layout::at(st, cx.ctx, p.from.x, p.from.y, s),
                // Magnified apps reach above the bar.
                What::Tip(_) => layout::above(st, cx.ctx, p.from, s, if apps.is_some_and(|a| a.contains(p.from.cx(), p.from.cy())) { 19.0 } else { 9.0 }),
                w if st.cfg.bar.floating_panels && panel_owner(w).is_some() => layout::popover(st, cx.ctx, p.from, s),
                _ => layout::above(st, cx.ctx, p.from, s, 10.0),
            }
        };
        let ui_style = self.live_panel_style.as_ref().or(self.live_style.as_ref()).unwrap_or(&self.style);
        let slots = [(&mut self.pop, floating(&panel, false), edge), (&mut self.sheet, floating(&panel, true), (0.5, 0.5)), (&mut self.menu, menu, (0.0, 0.0)), (&mut self.tip, tip, edge)];
        for (slot, want, anchor) in slots {
            match (slot.as_mut(), want) {
                (Some(s), Some(p)) => {
                    let r = rect_of(&p);
                    let jump = matches!(p.what, What::Menu(_)) && s.what != p.what;
                    // From one app to the next the pointer is waiting for the pictures.
                    let quick = s.what == p.what || matches!((&s.what, &p.what), (What::Windows(_), What::Windows(_)));
                    s.update(&cx, &p.what, r, dirty, if jump { None } else { motion.follow().filter(|_| quick).or(motion.panel()) })?;
                }
                (None, Some(p)) => {
                    let r = rect_of(&p);
                    let s = Surface::new(&cx, ui_style, size, &p.what, r, anchor)?;
                    self.panels.Children()?.InsertAtTop(&s.glass.root)?;
                    let at = match &p.what {
                        What::Menu(_) => (p.from.x, p.from.y),
                        _ if anchor == (0.5, 0.5) => (r.cx(), r.cy()),
                        _ => (p.from.cx(), if bottom { r.bottom() } else { r.y }),
                    };
                    let time = if p.what == What::Switcher { motion.popover().mul_f32(0.6) } else { motion.popover() };
                    s.glass.pop_in((at.0 * self.scale, at.1 * self.scale), time)?;
                    *slot = Some(s);
                }
                (Some(_), None) => {
                    let s = slot.take().unwrap();
                    s.glass.pop_out(motion.popover().mul_f32(0.8))?;
                    self.leaving.push((s, None));
                }
                (None, None) => {}
            }
        }
        self.haul(st, motion, shown.cargo.as_ref(), dirty)?;
        if self.cargo.is_none() {
            self.pictures(motion);
        }
        self.mask(st);
        if st.cfg.look.liquid_on {
            let (bx, by, bw, bh) = self.bar_region(st);
            let bar_fits = self.live_strip.as_ref().is_some_and(|s| s.1 <= bx && s.2 <= by && s.1 + s.3 >= bx + bw && s.2 + s.4 >= by + bh);
            let pr = self.panel_region();
            let panel_fits = match pr {
                None => self.live_panel_layer.is_none(),
                Some((px0, py0, pw, ph)) => self.live_panel_layer.as_ref().is_some_and(|s| s.1 == px0 && s.2 == py0 && s.3 == pw && s.4 == ph),
            };
            if !bar_fits || !panel_fits {
                let _ = self.update_live_strip(st, motion);
            }
        }
        Ok(())
    }

    /// The picture of a carried window, if any of it is on this screen.
    fn card(&self, c: &Cargo) -> Option<Rect> {
        let (x, y) = self.point(c.at.0 - self.m.x, c.at.1 - self.m.y);
        let (w, h) = views::widgets::PREVIEW;
        let r = rect(x - c.grip.0, y - c.grip.1, w, h);
        (r.right() > 0.0 && r.x < self.ctx.w && r.bottom() > 0.0 && r.y < self.ctx.h).then_some(r)
    }
    pub fn concerns(&self, c: &Cargo) -> bool {
        c.to.is_some_and(|l| l.monitor == self.m.id) || self.card(c).is_some()
    }
    /// The pointer moves with a window, or without one again. Screens next to each other each show
    /// their part of the picture.
    pub fn haul(&mut self, st: &State, motion: Motion, cargo: Option<&Cargo>, dirty: u32) -> Result<()> {
        if cargo.is_none() && self.cargo.is_none() && self.target.is_none() {
            return Ok(());
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let card = cargo.and_then(|c| Some((What::Carried(c.win), self.card(c)?)));
        match (self.cargo.as_mut(), &card) {
            (Some(s), Some((what, r))) => s.update(&cx, what, *r, dirty, None)?,
            (None, Some((what, r))) => {
                // At once: it takes the place of what the pointer was on.
                let ui_style = self.panel_style();
                let s = Surface::new(&cx, ui_style, size, what, *r, (0.0, 0.0))?;
                self.panels.Children()?.InsertAtTop(&s.glass.root)?;
                s.glass.show()?;
                self.cargo = Some(s);
            }
            (Some(_), None) => {
                let s = self.cargo.take().unwrap();
                s.glass.pop_out(motion.popover())?;
                self.leaving.push((s, None));
                self.thumbs.clear();
                self.thumbs_for.clear();
            }
            (None, None) => {}
        }
        if self.cargo.is_some() {
            self.thumbs_at = None;
            self.thumbs_for.clear();
            let list = self.wanted_pictures();
            self.thumbs.show(&list, 9.0 * self.scale);
        }

        let k = self.scale;
        let to = cargo.and_then(|c| c.to).filter(|l| l.monitor == self.m.id).map(|l| l.seen.offset(-self.m.x as f32, -self.m.y as f32).inset(3.0 * k, 3.0 * k));
        match (to, &self.target) {
            (Some(to), t) => {
                if t.is_none() {
                    let accent = st.pal.accent;
                    let f = [Frame::new(&self.gfx, size, (2.0 * k).round(), accent)?, Frame::new(&self.gfx, size, 0.0, accent.alpha(0.12))?];
                    for f in &f {
                        self.panels.Children()?.InsertAtBottom(&f.visual)?;
                    }
                    self.target = Some(f);
                }
                for f in self.target.iter().flatten() {
                    // It opens out of the picture.
                    if let (None, Some((_, r))) = (f.at(), &card) {
                        f.go(px(*r, k), 15.0 * k, None, motion.popover())?;
                    }
                    f.go(to, 11.0 * k, motion.follow(), motion.popover())?;
                }
            }
            (None, Some(t)) => {
                for f in t {
                    f.hide(motion.popover())?;
                }
            }
            (None, None) => {}
        }
        Ok(())
    }
    /// The open popover and what is between it and the edge, on the desktop.
    pub fn nest(&self, st: &State) -> Option<Rect> {
        let r = self.pop.as_ref()?.rect;
        let r = if st.cfg.bar.edge == Edge::Bottom { rect(r.x, r.y, r.w, self.ctx.h - r.y) } else { rect(r.x, 0.0, r.w, r.bottom()) };
        Some(px(r, self.scale).offset(self.m.x as f32, self.m.y as f32))
    }
    /// Drop the thumbnail composition device after a display or graphics reset and refresh any open preview.
    pub fn recover_thumbs(&mut self) {
        self.thumbs.recover();
        self.thumbs_for.clear();
        let list = self.wanted_pictures();
        if list.is_empty() {
            self.thumbs_at = None;
        } else {
            self.thumbs_for = list;
            self.thumbs_at = Some(Instant::now());
        }
    }
    /// Rebuild thumbnails only when their composition device has been lost.
    pub fn check_thumbs(&mut self) {
        if !self.thumbs.healthy() {
            self.recover_thumbs();
        }
    }
    /// Live pictures of windows belong to the compositor, not to our glass, so they are placed by hand. They
    /// cannot travel with it: they go when it sets out, and come when it is there.
    fn pictures(&mut self, motion: Motion) {
        let list = self.wanted_pictures();
        let now = Instant::now();
        let there = self.pop.as_ref().map_or(Duration::ZERO, |s| s.glass.left(now));
        let delay = if self.sheet.is_some() { motion.content_out() / 2 } else { motion.popover().max(there) };
        match plan_thumbs(&list, self.thumbs.shows(&list), self.thumbs_at, &self.thumbs_for, now, delay) {
            ThumbPlan::Clear => {
                self.thumbs.clear();
                self.thumbs_at = None;
                self.thumbs_for.clear();
            }
            ThumbPlan::Shown => {
                self.thumbs_at = None;
                self.thumbs_for.clear();
            }
            ThumbPlan::Keep => {}
            ThumbPlan::Wait(at) => {
                if !self.thumbs.any(&list) {
                    // The windows of another app, whose panel this was a moment ago.
                    self.thumbs.clear();
                }
                self.thumbs_for = list;
                self.thumbs_at = Some(at);
            }
        }
    }
    fn wanted_pictures(&self) -> Vec<(isize, Rect)> {
        let k = self.scale;
        [&self.sheet, &self.pop, &self.cargo].into_iter().flatten().flat_map(|s| s.page.out.thumbs.iter().map(move |(h, r)| (*h, px(r.offset(s.rect.x, s.rect.y), k)))).collect()
    }

    /// Take clicks exactly where there is glass.
    fn mask(&mut self, st: &State) {
        let k = self.scale;
        let mut v: Vec<_> = vec![];
        if self.side != Side::Here && !self.kept_off {
            // A thread at the edge brings the bar back.
            let strip = (2.0 * k).round().max(2.0) as i32;
            let y = if st.cfg.bar.edge == Edge::Bottom { self.m.h - strip } else { 0 };
            v.push((0, y, self.m.w, y + strip, 0));
        }
        let resting: Vec<Rect> = self.bar.iter().filter(|b| self.side.shows(b.0) && matches!(b.1.what, What::Island(_))).map(|b| self.to_the_edge(st, b.0, b.1.rect)).collect();
        for r in resting {
            let r = px(r, k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, 0));
        }
        for s in self.bar.iter().filter(|b| self.side.shows(b.0)).map(|b| &b.1).chain([&self.pop, &self.sheet, &self.menu].into_iter().flatten()) {
            let r = px(s.rect, k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, (views::radius(&s.what, s.rect.h) * k) as i32));
        }
        if v != self.region {
            let bounds = smooth_core::layout::input_bounds(&v, self.m.w, self.m.h);
            if bounds != self.input_bounds {
                win::place(self.input, self.m.x + bounds.0, self.m.y + bounds.1, bounds.2, bounds.3);
                self.input_bounds = bounds;
            }
            win::region(self.input, (bounds.0, bounds.1), &v);
            self.region = v;
        }
    }

    /// The part between the middle of an island and the edge of the screen. It belongs to the island
    /// too: the edge is easy to hit, and the pointer is there when it has called the bar. The button for the
    /// desktop has all of its corner.
    fn to_the_edge(&self, st: &State, i: Island, r: Rect) -> Rect {
        let corner = i == Island::ShowDesktop && r.right() > self.ctx.w - layout::MARGIN - 1.0;
        let r = if corner { rect(r.x, r.y, self.ctx.w - r.x, r.h) } else { r };
        match st.cfg.bar.edge {
            Edge::Bottom => rect(r.x, r.cy(), r.w, self.ctx.h - r.cy()),
            Edge::Top => rect(r.x, 0.0, r.w, r.cy()),
        }
    }

    /// The places whose list changed under its chrome since anyone asked.
    pub fn swapped(&mut self) -> Vec<Slot> {
        let mut out = vec![];
        for (i, s) in &mut self.bar {
            if std::mem::take(&mut s.swapped) {
                out.push(Slot::Bar(*i));
            }
        }
        for (slot, s) in [(Slot::Pop, &mut self.pop), (Slot::Sheet, &mut self.sheet), (Slot::Menu, &mut self.menu)] {
            if let Some(s) = s {
                if std::mem::take(&mut s.swapped) {
                    out.push(slot);
                }
            }
        }
        for s in [&mut self.tip, &mut self.cargo].into_iter().flatten() {
            s.swapped = false;
        }
        out
    }
    pub fn surface(&self, s: Slot) -> Option<&Surface> {
        match s {
            Slot::Menu => self.menu.as_ref(),
            Slot::Sheet => self.sheet.as_ref(),
            Slot::Pop => self.pop.as_ref(),
            Slot::Bar(i) => self.bar.iter().find(|b| b.0 == i).map(|b| &b.1),
        }
    }
    /// Do something to a surface that may paint.
    pub fn with<R>(&mut self, st: &State, motion: Motion, s: Slot, f: impl FnOnce(&Cx, &mut Surface) -> R) -> Option<R> {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let surface = match s {
            Slot::Menu => self.menu.as_mut(),
            Slot::Sheet => self.sheet.as_mut(),
            Slot::Pop => self.pop.as_mut(),
            Slot::Bar(i) => self.bar.iter_mut().find(|b| b.0 == i).map(|b| &mut b.1),
        }?;
        Some(f(&cx, surface))
    }
    /// What is at a point, from the top layer down.
    pub fn hit(&self, st: &State, x: f32, y: f32) -> Option<(Slot, Option<Place>)> {
        let mut slots = vec![Slot::Menu, Slot::Sheet, Slot::Pop];
        // An open panel covers its neighbours.
        let (open, rest): (Vec<_>, Vec<_>) = self.bar.iter().filter(|b| self.side.shows(b.0)).partition(|b| !matches!(b.1.what, What::Island(_)));
        slots.extend(open.into_iter().chain(rest).map(|b| Slot::Bar(b.0)));
        slots.into_iter().find_map(|s| {
            let f = self.surface(s)?;
            let below = || {
                let What::Island(i) = f.what else { return None };
                self.to_the_edge(st, i, f.rect).contains(x, y).then(|| ((x - f.rect.x).min(f.rect.w - 1.0), f.rect.h / 2.0))
            };
            let (lx, ly) = f.local(x, y).or_else(below)?;
            Some((s, f.page.hit(lx, ly)))
        })
    }
    pub fn spot(&self, s: Slot, p: Place) -> Option<(&Spot, Rect)> {
        let f = self.surface(s)?;
        Some((f.page.spot(p)?, f.page.place(p)?.offset(f.rect.x, f.rect.y)))
    }
    pub fn island(&self, i: Island) -> Option<Rect> {
        self.bar.iter().find(|b| b.0 == i).map(|b| b.1.rect)
    }

    /// The pointer is over the apps, at `x` in units of the interface, or no longer there.
    pub fn magnify(&self, x: Option<f32>, motion: Motion) {
        let _ = match x {
            Some(x) => {
                let left = self.island(Island::Apps).map_or(0.0, |r| r.x);
                self.lens.follow((x - left) * self.scale)
            }
            None => Ok(()),
        }
        .and_then(|_| self.lens.strength(x.is_some() as u8 as f32, motion.popover()));
    }
    pub fn lens_to(&self, x: f32) {
        let left = self.island(Island::Apps).map_or(0.0, |r| r.x);
        let _ = self.lens.follow((x - left) * self.scale);
    }

    pub fn levels(&self, v: &[f32; 5], time: Duration) {
        for (_, s) in &self.bar {
            s.page.levels(v, time);
        }
    }
    pub fn has_wave(&self) -> bool {
        self.bar.iter().any(|b| self.side.shows(b.0) && b.1.page.has_wave())
    }

    /// Send islands over the edge (`false`) or bring them back (`true`), in a wave that starts at
    /// `from`, a place along the bar, or ends there. Returns how long the last one is on its way.
    fn carry(&self, st: &State, motion: Motion, from: Option<f32>, which: impl Fn(Island) -> Option<bool>) -> Duration {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let x = from.unwrap_or(self.ctx.w / 2.0);
        let dy = if st.cfg.bar.edge == Edge::Bottom { 76.0 } else { -76.0 } * self.scale;
        // The pill alone comes out from below itself.
        let far = |r: Rect| if self.alone { 0.0 } else { (r.x - x).max(x - r.right()).max(0.0) };
        let list: Vec<_> = self.bar.iter().filter_map(|(i, s)| Some((*i, s, &self.carriers.iter().find(|c| c.0 == *i)?.1, which(*i)?))).collect();
        let (first, last) = list.iter().map(|l| far(l.1.rect)).fold((f32::MAX, 0.0f32), |a, f| (a.0.min(f), a.1.max(f)));
        let mut longest = Duration::ZERO;
        for (i, s, c, on) in list {
            let f = far(s.rect);
            // Gathered under the pointer, from where they spread out.
            let pull = if self.alone { 0.0 } else { ((x - s.rect.cx()) * 0.24).clamp(-150.0, 150.0) * self.scale };
            let _ = if on {
                let after = motion.wave(f - first);
                if i == Island::Apps {
                    let _ = s.page.emerge(&cx, x - s.rect.x, after);
                }
                // What grows from less swings further, so the place of the pointer stands out.
                let near = (1.0 - f / 600.0).max(0.0);
                c.enter(Away { x: pull, y: dy, scale: 0.66 - 0.36 * near }, motion.emerge(near), after, motion.content_out())
            } else {
                // The furthest go first, the last one is where the pointer was.
                let after = motion.wave((last - f) * 0.4);
                longest = longest.max(after);
                c.leave(Away { x: pull * 0.6, y: dy, scale: 0.72 }, motion.sink(), after, motion.popover())
            };
        }
        longest + motion.popover()
    }

    /// Step aside, or come back. `from`: where along the bar the pointer is, if it is on this screen.
    pub fn step_aside(&mut self, st: &State, motion: Motion, side: Side, from: Option<f32>) {
        let was = std::mem::replace(&mut self.side, side);
        if was == side {
            return;
        }
        if side.shows(Island::Pill) {
            let alone = side == Side::Pill;
            self.unseen |= !was.shows(Island::Pill) && self.alone != alone;
            self.alone = alone;
        }
        let time = self.carry(st, motion, from, |i| Some(side.shows(i)).filter(|on| *on != was.shows(i)));
        if side == Side::Gone {
            // Gone from the screen altogether, so the system can hand it to the video or the game.
            self.hide_at = Some(Instant::now() + time + Duration::from_millis(60));
            if !self.kept_off {
                win::raise(self.input);
            }
        } else if was == Side::Gone {
            self.wake();
        }
        self.mask(st);
    }
    fn wake(&mut self) {
        self.hide_at = None;
        win::visible(self.show, true);
        win::raise(self.show);
        win::raise(self.input);
    }
    /// Leave the edge to what is full screen: neither the pointer nor clicks end up with us there.
    pub fn keep_off(&mut self, st: &State, on: bool) {
        if std::mem::replace(&mut self.kept_off, on) != on {
            self.mask(st);
        }
    }
    /// The pointer touches the edge where the bar is hidden: answer at once.
    pub fn touched(&mut self, st: &State, motion: Motion, x: f32) {
        let time = motion.bloom();
        if time.is_zero() || self.side == Side::Here {
            return;
        }
        if self.side == Side::Gone {
            self.wake();
            self.hide_at = Some(Instant::now() + time);
        }
        let _ = self.touch.at(x * self.scale, if st.cfg.bar.edge == Edge::Bottom { self.m.h as f32 } else { 0.0 }, time);
    }
    /// An island rises to meet the pointer.
    pub fn lift(&self, st: &State, i: Island, up: bool, motion: Motion) {
        let Some(s) = self.surface(Slot::Bar(i)).filter(|s| i != Island::Apps && (!up || matches!(s.what, What::Island(_)))) else { return };
        let dy = if st.cfg.bar.edge == Edge::Bottom { -3.0 } else { 3.0 } * self.scale;
        let _ = s.glass.lift(if up && !motion.reduced { dy.round() } else { 0.0 }, motion.follow());
    }
    /// Would something of this size show here, with the pointer there on the desktop?
    pub fn touches(&self, (w, h): (f32, f32), at: (i32, i32)) -> bool {
        // As it leans, it takes a little more.
        let (x, y, r) = (at.0 - self.m.x, at.1 - self.m.y, (w.max(h) * self.scale) as i32 + 40);
        x > -r && x < self.m.w + r && y > -r && y < self.m.h + r
    }
    /// Something of the stash hangs on the pointer. Screens next to each other show their part of it.
    pub fn hold(&mut self, motion: Motion, b: &Bitmap, size: (f32, f32), at: (i32, i32), lean: f32) -> Result<()> {
        let k = self.scale;
        if self.held.is_none() {
            if !self.touches(size, at) {
                return Ok(());
            }
            let (w, h) = ((size.0 * k).round(), (size.1 * k).round());
            // By its lower part, so that the place it goes to can be seen.
            let v = Held::new(&self.gfx, b, (w, h), (w / 2.0, h * 0.86), k, motion.follow())?;
            self.panels.Children()?.InsertAtTop(&v.root)?;
            self.held = Some(v);
            // Over windows that stay on top as well.
            self.raise();
        }
        let v = self.held.as_ref().unwrap();
        v.at((at.0 - self.m.x) as f32, (at.1 - self.m.y) as f32)?;
        v.lean(lean, motion.swing())
    }
    /// The button is up. What was held goes into the program below, or is gone at once.
    pub fn let_go(&mut self, motion: Motion, gently: bool) {
        let Some(v) = self.held.take() else { return };
        let time = if gently { motion.popover() } else { Duration::ZERO };
        if !time.is_zero() {
            let _ = v.leave(motion.retreat(), time);
        }
        self.fading_drags.push((v.root, Instant::now() + time));
    }
    pub fn end_flight(&mut self) -> bool {
        let Some(v) = self.shot_flight.take() else { return false };
        let _ = self.panels.Children().and_then(|c| c.Remove(&v));
        true
    }
    /// The picture of a screenshot flies from the pointer into the pill. Says when it is there; `None`
    /// if it cannot go.
    pub fn fly(&mut self, st: &State, motion: Motion, f: &Flight) -> Option<Duration> {
        if st.pill() != Pill::Shot {
            return None;
        }
        let (b, at) = (&f.picture, f.at);
        let time = motion.flight();
        let k = self.scale;
        let pill = self.surface(Slot::Bar(Island::Pill)).filter(|s| !time.is_zero() && self.side.shows(Island::Pill) && matches!(s.what, What::Island(_)))?.rect;
        let to = px(views::bar::shot_place(st)?.offset(pill.x, pill.y), k);
        // As large as the pointer can hold, and all of it on the screen.
        let w = (f.width * k).min(self.m.w as f32 / 3.0);
        let h = w * to.h / to.w;
        let on = |at: i32, size: f32, all: i32| (at as f32 - size / 2.0).clamp(12.0 * k, (all as f32 - size - 12.0 * k).max(12.0 * k));
        let from = rect(on(at.0 - self.m.x, w, self.m.w), on(at.1 - self.m.y, h, self.m.h), w, h);
        let v = smooth_compose::play::fly(&self.gfx, b, k, from, to, views::bar::SHOT_ROUND * k, f.fresh, time).ok()?;
        self.panels.Children().and_then(|c| c.InsertAtTop(&v)).ok()?;
        self.shot_flight = Some(v);
        Some(time)
    }
    /// Something has landed in an island: it gives way for a moment.
    pub fn land(&self, i: Island, motion: Motion) {
        if let Some(s) = self.surface(Slot::Bar(i)).filter(|_| !motion.reduced && self.side.shows(i)) {
            let _ = s.glass.press(true, None).and_then(|_| s.glass.press(false, motion.bounce()));
        }
    }
    /// For games: not even the thread at the edge stays.
    pub fn vanish(&self, gone: bool) {
        win::visible(self.input, !gone);
    }

    /// Finish what was scheduled. Returns when to look again.
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let mut next: Option<Instant> = None;
        let mut soon = |t: Option<Instant>| {
            if let Some(t) = t {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        };
        for s in self.bar.iter_mut().map(|b| &mut b.1).chain([&mut self.pop, &mut self.sheet, &mut self.menu, &mut self.tip, &mut self.cargo].into_iter().flatten()) {
            soon(s.tick(now));
        }
        self.leaving.retain_mut(|(s, c)| {
            let t = s.tick(now);
            soon(t);
            // A surface on its way out lives until its glass is hidden.
            let keep = s.glass.leaving();
            if !keep {
                let _ = match c {
                    Some(c) => self.bars.Children().and_then(|k| k.Remove(&c.visual)),
                    None => self.panels.Children().and_then(|k| k.Remove(&s.glass.root)),
                };
            }
            keep
        });
        if self.thumbs_at.is_some_and(|t| now >= t) {
            self.thumbs_at = None;
            self.thumbs_for.clear();
            let list = self.wanted_pictures();
            self.thumbs.show(&list, 9.0 * self.scale);
        }
        soon(self.thumbs_at);
        let panels = &self.panels;
        self.fading_drags.retain(|(v, t)| {
            if now >= *t {
                let _ = panels.Children().and_then(|c| c.Remove(v));
            }
            now < *t
        });
        soon(self.fading_drags.iter().map(|f| f.1).min());
        if self.hide_at.is_some_and(|t| now >= t) {
            self.hide_at = None;
            win::visible(self.show, false);
        }
        soon(self.hide_at);
        next
    }
    pub fn raise(&self) {
        if self.side != Side::Gone {
            win::raise(self.show);
            win::raise(self.input);
        } else if !self.kept_off {
            win::raise(self.input);
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.thumbs.clear();
        self.strip = None;
        crate::uia::forget(self.input);
        crate::drop::refuse(self.input);
        win::destroy(self.input);
        win::destroy(self.show);
    }
}

#[derive(Debug, PartialEq)]
enum ThumbPlan {
    Clear,
    Shown,
    Keep,
    Wait(Instant),
}

/// Decide whether live window previews need a new reveal timer. Repeated refreshes while a popover
/// is still opening must keep the first deadline instead of pushing it forward indefinitely.
fn plan_thumbs(list: &[(isize, Rect)], shown: bool, pending_at: Option<Instant>, pending_for: &[(isize, Rect)], now: Instant, delay: Duration) -> ThumbPlan {
    if list.is_empty() {
        return ThumbPlan::Clear;
    }
    if shown {
        return ThumbPlan::Shown;
    }
    if pending_at.is_some() && pending_for == list {
        return ThumbPlan::Keep;
    }
    ThumbPlan::Wait(now + delay)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refreshes_do_not_starve_pending_window_previews() {
        let t0 = Instant::now();
        let delay = Duration::from_millis(180);
        let a = [(1, rect(10.0, 20.0, 160.0, 90.0))];
        let b = [(2, rect(10.0, 20.0, 160.0, 90.0))];

        assert_eq!(plan_thumbs(&a, false, None, &[], t0, delay), ThumbPlan::Wait(t0 + delay));
        // Another refresh arrives before the reveal deadline: keep the original deadline.
        assert_eq!(plan_thumbs(&a, false, Some(t0 + delay), &a, t0 + Duration::from_millis(80), delay), ThumbPlan::Keep);
        // Once shown on a healthy device, no extra timer is armed.
        assert_eq!(plan_thumbs(&a, true, None, &[], t0 + delay, delay), ThumbPlan::Shown);
        // Switching to another app reschedules for the new target.
        assert_eq!(plan_thumbs(&b, false, Some(t0 + delay), &a, t0 + Duration::from_millis(100), delay), ThumbPlan::Wait(t0 + Duration::from_millis(100) + delay));
        // If the preview device is lost (`shown == false`), a refresh schedules recovery immediately.
        assert_eq!(plan_thumbs(&a, false, None, &[], t0 + Duration::from_secs(5), delay), ThumbPlan::Wait(t0 + Duration::from_secs(5) + delay));
        assert_eq!(plan_thumbs(&[], false, Some(t0 + delay), &a, t0, delay), ThumbPlan::Clear);
    }
    #[test]
    fn floating_panels_leave_their_islands_in_place() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        for floating in [false, true, false] {
            st.cfg.bar.floating_panels = floating;
            for what in [What::Start, What::Home, What::Clips, What::Code, What::Shot, What::Update] {
                assert_eq!(grows_from(&st, &what), (!floating).then_some(Island::Pill));
            }
            assert_eq!(grows_from(&st, &What::Quick(Quick::Main)), (!floating).then_some(Island::Status));
            assert_eq!(grows_from(&st, &What::Widget(Island::Github)), None);
        }
    }
    #[test]
    fn the_bar_leaves_only_when_nobody_needs_it() {
        let away = Scene { away: true, ..Default::default() };
        assert_eq!(Side::of(Scene { news: true, middle: true, ..Default::default() }), Side::Here);
        assert_eq!(Side::of(away), Side::Gone);
        assert_eq!(Side::of(Scene { revealed: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { used: true, news: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { news: true, middle: true, ..away }), Side::Pill);
        assert_eq!(Side::of(Scene { middle: true, ..away }), Side::Panel);
        assert!(Side::Pill.shows(Island::Pill) && !Side::Pill.shows(Island::Apps));
    }
    #[test]
    fn scrim_protects_text_on_opposing_backgrounds() {
        // Dark theme over pure dark keeps glass clear; over white applies dark smoke scrim.
        assert_eq!(scrim_for(true, 0.1, true).a, 0.0);
        assert!(scrim_for(true, 0.95, true).a > 0.55);
        assert_eq!(scrim_for(true, 0.95, true).r, 0.0);
        // Light theme over pure white keeps glass clear; over dark applies light frosted scrim.
        assert_eq!(scrim_for(false, 0.9, true).a, 0.0);
        assert!(scrim_for(false, 0.05, true).a > 0.55);
        assert_eq!(scrim_for(false, 0.05, true).r, 1.0);
        // Large text panels always maintain a strong frosted readability scrim.
        let dp_dark = panel_scrim_for(true, 0.0);
        let dp_light = panel_scrim_for(true, 1.0);
        assert_eq!(dp_dark.r, 0.0);
        assert!(dp_dark.a >= 0.62 && dp_light.a >= dp_dark.a && dp_light.a <= 0.78);
        let lp_light = panel_scrim_for(false, 1.0);
        let lp_dark = panel_scrim_for(false, 0.0);
        assert_eq!(lp_light.r, 1.0);
        assert!(lp_light.a >= 0.68 && lp_dark.a >= lp_light.a && lp_dark.a <= 0.82);
    }
}

/// Fast sampled average relative luminance (0.0 = black, 1.0 = white) of a BGRA sub-rectangle.
fn rect_lum(bgra: &[u8], bw: i32, bh: i32, rx: i32, ry: i32, rw: i32, rh: i32) -> f32 {
    if bw <= 0 || bh <= 0 || bgra.len() < (bw * bh * 4) as usize {
        return 0.5;
    }
    let x0 = rx.clamp(0, bw - 1);
    let y0 = ry.clamp(0, bh - 1);
    let x1 = (rx + rw).clamp(x0 + 1, bw);
    let y1 = (ry + rh).clamp(y0 + 1, bh);
    let step_x = ((x1 - x0) / 16).max(1) as usize;
    let step_y = ((y1 - y0) / 12).max(1) as usize;
    let (mut sum, mut n) = (0.0f32, 0u32);
    for y in (y0 as usize..y1 as usize).step_by(step_y) {
        let row = y * bw as usize * 4;
        for x in (x0 as usize..x1 as usize).step_by(step_x) {
            let at = row + x * 4;
            let (b, g, r) = (bgra[at] as f32, bgra[at + 1] as f32, bgra[at + 2] as f32);
            sum += (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0;
            n += 1;
        }
    }
    if n == 0 {
        0.5
    } else {
        sum / n as f32
    }
}

/// Computes a smooth dark or light readability scrim so text stays sharp even when `tint = 0`.
fn scrim_for(dark: bool, lum: f32, liquid: bool) -> Color {
    let lum = lum.clamp(0.0, 1.0);
    if dark {
        let (start, end, max_a) = if liquid { (0.25, 0.88, 0.68) } else { (0.42, 0.92, 0.58) };
        let t = ((lum - start) / (end - start)).clamp(0.0, 1.0);
        Color::BLACK.alpha(t * max_a)
    } else {
        let (start, end, max_a) = if liquid { (0.75, 0.12, 0.68) } else { (0.52, 0.08, 0.58) };
        let t = ((start - lum) / (start - end)).clamp(0.0, 1.0);
        Color::WHITE.alpha(t * max_a)
    }
}

/// Fast 3-pass in-place box blur reusing a caller-owned scratch buffer (zero per-frame allocs).
fn blur_bgra(bgra: &mut [u8], w: usize, h: usize, radius: usize, tmp: &mut Vec<u8>) {
    if w == 0 || h == 0 || radius == 0 || bgra.len() < w * h * 4 {
        return;
    }
    let len = w * h * 4;
    if tmp.len() != len {
        tmp.resize(len, 0);
    }
    let pass = |src: &[u8], dst: &mut [u8], n: usize, lines: usize, step: usize, line: usize| {
        for l in 0..lines {
            let at = |i: isize| l * line + (i.clamp(0, n as isize - 1) as usize) * step;
            for c in 0..3 {
                let r = radius as isize;
                let mut sum: u32 = (-r..=r).map(|i| src[at(i) + c] as u32).sum();
                for i in 0..n as isize {
                    dst[at(i) + c] = (sum / (2 * r as u32 + 1)) as u8;
                    sum = sum + src[at(i + r + 1) + c] as u32 - src[at(i - r) + c] as u32;
                }
            }
            for i in 0..n {
                dst[l * line + i * step + 3] = 255;
            }
        }
    };
    for _ in 0..3 {
        pass(&bgra[..len], &mut tmp[..len], w, h, 4, w * 4);
        pass(&tmp[..len], &mut bgra[..len], h, w, w * 4, 4);
    }
}

/// Strong frosted readability scrim for large text panels (Start, Settings, Quick, menus) over busy windows.
fn panel_scrim_for(dark: bool, lum: f32) -> Color {
    let lum = lum.clamp(0.0, 1.0);
    if dark {
        Color::BLACK.alpha((0.62 + 0.16 * lum).clamp(0.62, 0.78))
    } else {
        Color::WHITE.alpha((0.68 + 0.14 * (1.0 - lum)).clamp(0.68, 0.82))
    }
}
