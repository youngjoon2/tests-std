use crate::state::{LayoutState, Rect, Region};

// T055/T009 local design dimensions, in UI rem. No external settings are read. The title bar
// and the status bar are the kit's height steps (package UXR-VIS, review L3).
pub(crate) const TITLE: hbs_ui::metrics::Height = hbs_ui::metrics::Height::Wide;
pub(crate) const STATUS: hbs_ui::metrics::Height = hbs_ui::metrics::Height::Control;
pub(crate) const CENTER_W: f32 = 20.;
pub(crate) const CENTER_H: f32 = 10.;
pub(crate) const SIDE_MIN: [f32; 2] = [10., 12.];
pub(crate) const LOWER_MIN: f32 = 7.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Open,
    Closed,
    SpaceLimited,
    /// Open, and hidden behind the maximized area (package UXR-WORK, `ux.md` 1 「영역
    /// 최대화」): not a lack of space.
    BehindMaximized,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub title: Rect,
    pub status: Rect,
    pub body: Rect,
    pub regions: [Option<Rect>; 5],
    pub visibility: [Visibility; 5],
    /// Left, right, lower and auxiliary separators, respectively.
    pub splitters: [Option<Rect>; 4],
    pub too_small: bool,
}
impl Layout {
    pub(crate) fn calculate(width: f32, height: f32, rem: f32, state: &LayoutState) -> Self {
        let title_h = TITLE.at(rem).min(height.max(0.));
        let status_h = STATUS.at(rem).min((height - title_h).max(0.));
        let body_h = (height - title_h - status_h).max(0.);
        let mut out = Self {
            title: Rect::new(0., 0., width, title_h),
            status: Rect::new(0., height - status_h, width, status_h),
            body: Rect::new(0., title_h, width, body_h),
            regions: [None; 5],
            visibility: std::array::from_fn(|i| {
                if state.regions[i].open {
                    Visibility::SpaceLimited
                } else {
                    Visibility::Closed
                }
            }),
            splitters: [None; 4],
            too_small: false,
        };
        if !width.is_finite()
            || !height.is_finite()
            || width < CENTER_W * rem
            || body_h < CENTER_H * rem
        {
            out.too_small = true;
            return out;
        }
        let open = |r: Region| state.regions[r.index()].open;
        let pref = |r: Region| f64::from(state.regions[r.index()].preferred.value());
        let mut left = open(Region::Left);
        let mut right = open(Region::Right) || open(Region::Auxiliary);
        let w = width / rem;
        let gap = 1.;
        let split = gap / rem;
        let minimum = |l: bool, r: bool| {
            CENTER_W
                + if l { SIDE_MIN[0] + split } else { 0. }
                + if r { SIDE_MIN[1] + split } else { 0. }
        };
        if minimum(left, right) > w {
            right = false;
        }
        if minimum(left, right) > w {
            left = false;
        }
        let left_min = if left { SIDE_MIN[0] } else { 0. };
        let right_min = if right { SIDE_MIN[1] } else { 0. };
        let le = if left {
            (pref(Region::Left) - f64::from(left_min)).max(0.)
        } else {
            0.
        };
        let re = if right {
            (pref(Region::Right) - f64::from(right_min)).max(0.)
        } else {
            0.
        };
        let spare = f64::from((w - minimum(left, right)).max(0.));
        let ratio = if le + re > spare {
            spare / (le + re)
        } else {
            1.
        };
        let lw = (f64::from(left_min) + le * ratio) as f32 * rem;
        let rw = (f64::from(right_min) + re * ratio) as f32 * rem;
        let hit = 0.5 * rem;
        let inset = (hit - gap) * 0.5;
        let center_x = if left { lw + gap } else { 0. };
        let center_w = width - center_x - if right { rw + gap } else { 0. };
        let y = title_h;
        if left {
            out.regions[0] = Some(Rect::new(0., y, lw, body_h));
            out.splitters[0] = Some(Rect::new(lw - inset, y, hit, body_h));
        }
        let bottom = open(Region::Bottom) && body_h >= (CENTER_H + LOWER_MIN + split) * rem;
        let bh = if bottom {
            (pref(Region::Bottom) * f64::from(rem))
                .min(f64::from(body_h - (CENTER_H + split) * rem)) as f32
        } else {
            0.
        };
        let ch = body_h - if bottom { bh + gap } else { 0. };
        if open(Region::Center) {
            out.regions[1] = Some(Rect::new(center_x, y, center_w, ch));
        }
        if bottom {
            out.splitters[2] = Some(Rect::new(center_x, y + ch - inset, center_w, hit));
            out.regions[3] = Some(Rect::new(center_x, y + ch + gap, center_w, bh));
        }
        if right {
            let x = width - rw;
            out.splitters[1] = Some(Rect::new(x - gap - inset, y, hit, body_h));
            let upper = open(Region::Right);
            let aux =
                open(Region::Auxiliary) && (!upper || body_h >= (2. * LOWER_MIN + split) * rem);
            let ah = if aux {
                if upper {
                    (pref(Region::Auxiliary) * f64::from(rem))
                        .min(f64::from(body_h - (LOWER_MIN + split) * rem))
                        as f32
                } else {
                    body_h
                }
            } else {
                0.
            };
            let uh = body_h - if aux && upper { ah + gap } else { ah };
            if upper {
                out.regions[2] = Some(Rect::new(x, y, rw, uh));
            }
            if aux {
                out.regions[4] = Some(Rect::new(x, y + body_h - ah, rw, ah));
            }
            if upper && aux {
                out.splitters[3] = Some(Rect::new(x, y + uh - inset, rw, hit));
            }
        }
        for r in Region::ALL {
            if out.regions[r.index()].is_some() {
                out.visibility[r.index()] = Visibility::Open;
            }
        }
        out
    }

    /// The layout with `region` maximized (`ux.md` 1 「영역 최대화」): it fills the body between
    /// the title bar and the status bar, which stay, and every other region is hidden behind
    /// it without a splitter. Nothing changes for a window too small or a region that is
    /// closed.
    pub(crate) fn maximize(mut self, region: Region) -> Self {
        if self.too_small || self.visibility[region.index()] == Visibility::Closed {
            return self;
        }
        for r in Region::ALL {
            if r == region {
                self.regions[r.index()] = Some(self.body);
                self.visibility[r.index()] = Visibility::Open;
            } else {
                self.regions[r.index()] = None;
                if self.visibility[r.index()] != Visibility::Closed {
                    self.visibility[r.index()] = Visibility::BehindMaximized;
                }
            }
        }
        self.splitters = [None; 4];
        self
    }
}
