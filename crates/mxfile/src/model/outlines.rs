//! Outlines: the `Geometry` sections a shape's name and style give it, as formulas of `Width` and `Height`, and
//! the corner `Rounding`.
//!
//! **The shapes are built in draw.io's own frame**, as shares of the box from its top-left corner with y down (the table of lists them so), and written in the model's: a share
//! `x` of the width is the formula `Width*x` (the bare `Width` for 1, the constant 0 for 0) and a share `y` down is `Height*(1 - y)` up, so that a resize in DiaCraft keeps the shape. A
//! `direction` of `south`, `west` or `north` turns the points a quarter, half or three quarters about the box's centre **after** the shape is built in a box of swapped sides when it
//! is a quarter (`south` and `north` fill the box again, the text stays upright); a group's `flipH` and `flipV` mirror them. The `size` of a shape is a share of
//! the side it runs along, or px with `fixedSize=1`, held to what keeps the outline inside its box.
//!
//! A path is closed by ending on its first point: no row closes a path. Rows are numbered from 1 and the sections from 0, as VSDX files number them. A cubic curve (the `cloud`) is a
//! `RelCubBezTo` row, whose points are plain shares of the box, so that a resize stretches it as it does the formulas.
//!
//! A measure that draw.io keeps in px when the shape is resized (the jetties of a `module`, the tab of a `folder`) is a length in inches, not a share ([`Spot`], [`lengths`](super::lengths)).
//! `note`, `card` and the cylinders turn theirs into shares of the box as it was read.
//!
//! The `cloud`, the `singleArrow`, the `doubleArrow`, the `curlyBracket`, the `module`, the `folder`, the `cube`, the `umlFrame`, the `callout` and the `umlLifeline` are adapted from
//! draw.io (Apache License 2.0), as [`CLOUD_CURVES`], [`single_arrow`], [`double_arrow`], [`curly_bracket`], [`module`], [`folder`], [`cube`], [`uml_frame`], [`callout`] and
//! [`lifeline`] say.
//!
//! Where draw.io lays a label out in a part of such a shape, [`label_inset`] says which, as lengths too.

use std::sync::Arc;

use diacraft_doc::{Cell, Section};

use super::kit::{self, Forms, plain, put, row};
use super::lengths::Len;
use crate::error::DrawioError;
use crate::geom::clamp_px;
use crate::style::{Corners, Direction, Key, Radius, Style};

/// What a shape's name says it is (the table): the outline it gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Family {
    /// No name, `label`, `rectangle`, `rect`, `text` and `table`: the box.
    Box,
    Ellipse,
    DoubleEllipse,
    Rhombus,
    Triangle,
    Hexagon,
    Parallelogram,
    Trapezoid,
    Step,
    Process,
    Note,
    Card,
    /// `cylinder3`, `cylinder2`, `cylinder` and `datastore`.
    Cylinder,
    Document,
    /// `cloud`: six cubic curves, [`cloud`].
    Cloud,
    /// `singleArrow`: a shaft and one head, [`single_arrow`].
    SingleArrow,
    /// `doubleArrow`: a shaft and a head at each end, [`double_arrow`].
    DoubleArrow,
    /// `curlyBracket`: an open line with its point at the middle of its left side, never filled, [`curly_bracket`].
    CurlyBracket,
    /// `module`: a box with two jetties on its left side, [`module`].
    Module,
    /// `folder`: a box with a tab on its top, [`folder`].
    Folder,
    /// `cube`: a box seen from its front, its depth to the top left, [`cube`].
    Cube,
    /// `umlFrame`: the line of a box with a filled tab in its top left corner, [`uml_frame`].
    UmlFrame,
    /// `callout`: a box with a tail on its bottom, inside the shape's own box, [`callout`].
    Callout,
    /// `umlLifeline`: a head with a stem down to the foot of the box, [`lifeline`].
    Lifeline,
    Line,
    PartialRect,
    Waypoint,
    Swimlane,
    /// `shape=image`: a picture, which M-IMAGE makes; until then it is the box.
    Image,
    /// `shape=stencil(...)`: an inline stencil, which [`stencil`](super::stencil) draws (M-STENCIL); the box when it cannot.
    Stencil,
    /// Any other name, `mxgraph.*` included: the box as a stand-in (S-R13), counted by its name.
    Stand,
}

impl Family {
    /// The family of a `shape` value (`None` when the style names none, or `none` took it away).
    pub(super) fn of(name: Option<&str>) -> Family {
        match name {
            None | Some("label" | "rectangle" | "rect" | "text" | "table") => Family::Box,
            Some("ellipse") => Family::Ellipse,
            Some("doubleEllipse") => Family::DoubleEllipse,
            Some("rhombus") => Family::Rhombus,
            Some("triangle") => Family::Triangle,
            Some("hexagon") => Family::Hexagon,
            Some("parallelogram") => Family::Parallelogram,
            Some("trapezoid") => Family::Trapezoid,
            Some("step") => Family::Step,
            Some("process") => Family::Process,
            Some("note") => Family::Note,
            Some("card") => Family::Card,
            Some("cylinder3" | "cylinder2" | "cylinder" | "datastore") => Family::Cylinder,
            Some("document") => Family::Document,
            Some("cloud") => Family::Cloud,
            Some("singleArrow") => Family::SingleArrow,
            Some("doubleArrow") => Family::DoubleArrow,
            Some("curlyBracket") => Family::CurlyBracket,
            Some("module") => Family::Module,
            Some("folder") => Family::Folder,
            Some("cube") => Family::Cube,
            Some("umlFrame") => Family::UmlFrame,
            Some("callout") => Family::Callout,
            Some("umlLifeline") => Family::Lifeline,
            Some("line") => Family::Line,
            Some("partialRectangle") => Family::PartialRect,
            Some("waypoint") => Family::Waypoint,
            Some("swimlane") => Family::Swimlane,
            Some("image") => Family::Image,
            Some(other) if crate::style::keys::stencil_payload(other).is_some() => Family::Stencil,
            Some(_) => Family::Stand,
        }
    }

    /// What kind of corners `rounded=1` rounds (S-R19): `None` for the shapes that have none.
    pub(super) fn corners(self) -> Option<Corners> {
        match self {
            Family::Box | Family::Process | Family::Swimlane | Family::PartialRect | Family::Stand | Family::Image => Some(Corners::Box),
            Family::Rhombus
            | Family::Triangle
            | Family::Hexagon
            | Family::Parallelogram
            | Family::Trapezoid
            | Family::Step
            | Family::Note
            | Family::Card
            | Family::Document
            | Family::SingleArrow
            | Family::DoubleArrow
            | Family::CurlyBracket => Some(Corners::Polygon),
            // A stencil draws its own corners; draw.io rounds none of them for `rounded=1`. A folder's are rows of its body, since its tab has none,
            // and a callout's are rows too, since the tip of its tail has none, and a lifeline's, which go by the sides of its head.
            Family::Ellipse
            | Family::DoubleEllipse
            | Family::Cylinder
            | Family::Cloud
            | Family::Module
            | Family::Folder
            | Family::Cube
            | Family::UmlFrame
            | Family::Callout
            | Family::Lifeline
            | Family::Line
            | Family::Waypoint
            | Family::Stencil => None,
        }
    }
}

/// The disc a full ellipse row draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Disc {
    /// The ellipse that fills the box, less `inset` px on each side.
    Fill { inset: f64 },
    /// A disc of `radius` px about the centre.
    Dot { radius: f64 },
}

/// A point in shares of the frame, y down.
type Share = (f64, f64);

/// A line from a point to a point.
type Line = (Share, Share);

/// A point whose coordinates are lengths from the frame's top-left corner, y down.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Spot {
    x: Len,
    y: Len,
}

impl Spot {
    fn new(x: &Len, y: &Len) -> Spot {
        Spot { x: x.clone(), y: y.clone() }
    }

    /// Where it is in a box of `w` by `h` inches.
    pub(super) fn at(&self, w: f64, h: f64) -> (f64, f64) {
        (self.x.value(w, h), self.y.value(w, h))
    }

    /// The point turned by `direction` and mirrored by `flip`, as [`orient`] turns a share: the lengths already name the sides of the box ([`Ctx::sides`]).
    fn oriented(&self, direction: Direction, flip: (bool, bool)) -> Spot {
        let (u, v) = (&self.x, &self.y);
        let (x, y) = match direction {
            Direction::East => (u.clone(), v.clone()),
            Direction::South => (Len::WIDTH.minus(v), u.clone()),
            Direction::West => (Len::WIDTH.minus(u), Len::HEIGHT.minus(v)),
            Direction::North => (v.clone(), Len::HEIGHT.minus(u)),
        };
        Spot { x: if flip.0 { Len::WIDTH.minus(&x) } else { x }, y: if flip.1 { Len::HEIGHT.minus(&y) } else { y } }
    }
}

/// A piece of a path, in shares of the frame, y down, or in lengths from its top-left corner (the pieces of a [`Spot`]).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Seg {
    Move(f64, f64),
    Line(f64, f64),
    /// An arc of an ellipse from the pen to `to` through `via`, whose half-axes along the frame's x and y are `rx` of its width and `ry` of its height.
    Arc {
        to: (f64, f64),
        via: (f64, f64),
        rx: f64,
        ry: f64,
    },
    Ellipse(Disc),
    /// A cubic curve from the pen to `to`, pulled by the control points `c1` (from the pen) and `c2` (into `to`): a `RelCubBezTo`.
    Cubic {
        c1: (f64, f64),
        c2: (f64, f64),
        to: (f64, f64),
    },
    MoveAt(Spot),
    LineAt(Spot),
    /// An arc of a circle from the pen to `to` through `via`: a rounded corner, whose radius is a length.
    CornerAt {
        via: Spot,
        to: Spot,
    },
    /// An ellipse by its centre and the ends of two of its half-axes, one along each side of the box.
    EllipseAt {
        centre: Spot,
        a: Spot,
        b: Spot,
    },
}

/// `MIN(Width*w, Height*h)`, the scale of a stencil that keeps its ratio and of the corners of a stencil's `roundrect`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Scale {
    pub(super) w: f64,
    pub(super) h: f64,
}

impl Scale {
    /// No scale: no coordinate counts in it.
    pub(super) const NONE: Scale = Scale { w: 0.0, h: 0.0 };
}

/// A coordinate of a stencil's point along a side of the box: `k` of that side, and `u` of the section's [`Scale`]. A stencil may draw outside its box, so neither is held to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Coord {
    pub(super) k: f64,
    pub(super) u: f64,
}

/// A point of a stencil in the model's own frame: `x` from the left, `y` up from the bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pnt {
    pub(super) x: Coord,
    pub(super) y: Coord,
}

/// The ratio `D` of a stencil's arc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Ratio {
    Constant(f64),
    /// Half-axes along the box's x and y that stretch with it, as shares of its width and height, with the value they give at the box's size: `(Width*x)/(Height*y)`.
    Sides(f64, f64, f64),
    /// An ellipse tilted against the box, which stretches with it: the angle and the ratio are both formulas of the size. With `s` the box's width over its height times `aspect`,
    /// it is the ellipse of the matrix [[s², cross·s], [cross·s, 1]]; `major` says whether the angle is that of the longer axis; `ratio` is the value at the box's size.
    Tilted {
        aspect: f64,
        cross: f64,
        major: bool,
        ratio: f64,
    },
}

/// A row of a stencil's section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum FreeRow {
    Move(Pnt),
    Line(Pnt),
    /// A `RelQuadBezTo`: its control point and its end.
    Quad {
        c: Pnt,
        to: Pnt,
    },
    /// A `RelCubBezTo`: the control point at its start, the one at its end, and its end.
    Cubic {
        c1: Pnt,
        c2: Pnt,
        to: Pnt,
    },
    /// An `EllipticalArcTo`: its end, a point on the way, the angle `C` of its axis in radians and its ratio.
    Arc {
        to: Pnt,
        via: Pnt,
        angle: f64,
        ratio: Ratio,
    },
    /// An `Ellipse`: its centre and a point on each of two axes.
    Ellipse {
        centre: Pnt,
        a: Pnt,
        b: Pnt,
    },
}

/// The rows of one section of a stencil (M-STENCIL), which the table's shares of the box cannot say.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Free {
    pub(super) scale: Scale,
    pub(super) rows: Vec<FreeRow>,
}

/// One path: a `Geometry` section.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Path {
    /// Whether it takes the shape's fill (`NoFill` 0).
    pub(super) fill: bool,
    /// Whether it draws the shape's line (`NoLine` 0).
    pub(super) line: bool,
    pub(super) segs: Vec<Seg>,
    /// The rows of a stencil's section, written in place of `segs`.
    pub(super) free: Option<Free>,
}

impl Path {
    fn new(fill: bool, line: bool, segs: Vec<Seg>) -> Path {
        Path { fill, line, segs, free: None }
    }

    /// A section of a stencil.
    pub(super) fn free(fill: bool, line: bool, free: Free) -> Path {
        Path { fill, line, segs: Vec::new(), free: Some(free) }
    }

    /// A closed polygon: a move to its first point, a line to each of the others and a line back to the first.
    fn polygon(points: &[(f64, f64)]) -> Path {
        let mut segs = Vec::with_capacity(points.len() + 1);
        for (i, p) in points.iter().chain(points.first()).enumerate() {
            segs.push(if i == 0 { Seg::Move(p.0, p.1) } else { Seg::Line(p.0, p.1) });
        }
        Path::new(true, true, segs)
    }

    /// Lines, each from a point to a point, with no fill.
    fn lines(lines: &[Line]) -> Path {
        let mut segs = Vec::with_capacity(lines.len() * 2);
        for (from, to) in lines {
            segs.push(Seg::Move(from.0, from.1));
            segs.push(Seg::Line(to.0, to.1));
        }
        Path::new(false, true, segs)
    }
}

/// The box.
const BOX: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// What an outline is built from: the style, the box of the shape and which way it is turned, and the place of a swimlane's body fill.
pub(super) struct Ctx<'a> {
    pub(super) style: &'a Style,
    /// The box in px.
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) direction: Direction,
    /// Whether the body of a swimlane or of a frame takes the fill (its colour is the header's or the tab's).
    pub(super) body_filled: bool,
}

impl Ctx<'_> {
    /// Whether `direction` turns the outline a quarter: the shape is then built in a box of swapped sides.
    pub(super) fn quarter(&self) -> bool {
        matches!(self.direction, Direction::South | Direction::North)
    }

    /// The box the shape is built in: the box, with its sides swapped for a quarter turn.
    fn frame(&self) -> (f64, f64) {
        if self.quarter() { (self.h, self.w) } else { (self.w, self.h) }
    }

    /// The width and the height of the box the shape is built in, as lengths of the sides of the shape's own.
    fn sides(&self) -> (Len, Len) {
        if self.quarter() { (Len::HEIGHT, Len::WIDTH) } else { (Len::WIDTH, Len::HEIGHT) }
    }
}

/// `a` over `b` when `b` is above 0, else 0: a share of a side of no size is nothing.
fn over(a: f64, b: f64) -> f64 {
    if b > 0.0 && a.is_finite() { a / b } else { 0.0 }
}

/// The `size` of a shape as a share of `extent` (S-R11): the style's number as a share, or as px with `fixedSize=1`, the default of either when the style names none, held to
/// `0` to `most`.
fn size_share(style: &Style, default_share: f64, default_px: f64, extent: f64, most: f64) -> f64 {
    let share = if style.flag(Key::FixedSize) {
        over(style.num(Key::Size).unwrap_or(default_px), extent)
    } else {
        style.num(Key::Size).unwrap_or(default_share)
    };
    share.clamp(0.0, most)
}

/// A size in px that is always px (`note`, `card` and the cylinders), as a share of `extent`, at most the whole.
fn px_share(style: &Style, default_px: f64, extent: f64) -> f64 {
    over(style.num(Key::Size).unwrap_or(default_px).max(0.0), extent).min(1.0)
}

/// The point of a quadratic curve at `t`.
fn quad(p0: (f64, f64), c: (f64, f64), p2: (f64, f64), t: f64) -> (f64, f64) {
    let (a, b, d) = ((1.0 - t) * (1.0 - t), 2.0 * (1.0 - t) * t, t * t);
    (a * p0.0 + b * c.0 + d * p2.0, a * p0.1 + b * c.1 + d * p2.1)
}

/// The rows a quadratic curve is drawn as: 16 lines to its points.
const CURVE_ROWS: u32 = 16;

/// The wave of a `document`: two quadratic curves from the bottom right to the bottom left, drawn as 16 line rows each.
fn wave(h: f64) -> Vec<Seg> {
    let half = 1.0 - h / 2.0;
    let curves = [((1.0, half), (0.75, 1.0 - 1.4 * h), (0.5, half)), ((0.5, half), (0.25, 1.0 + 0.4 * h), (0.0, half))];
    let mut segs = Vec::new();
    for (p0, c, p2) in curves {
        for i in 1..=CURVE_ROWS {
            let p = quad(p0, c, p2, f64::from(i) / f64::from(CURVE_ROWS));
            segs.push(Seg::Line(p.0, p.1));
        }
    }
    segs
}

/// The lid and the body of a cylinder of depth `dh` (a share of the height): the outline from (0, d) up over the top half-ellipse to (1, d), down to (1, 1 - d), along the bottom
/// half-ellipse to (0, 1 - d) and up; and the front of the lid, the lower half of its ellipse, with no fill.
fn cylinder(dh: f64) -> Vec<Path> {
    if dh <= 0.0 {
        return vec![Path::polygon(&BOX)];
    }
    let arc = |to: (f64, f64), via: (f64, f64)| Seg::Arc { to, via, rx: 0.5, ry: dh };
    vec![
        Path::new(
            true,
            true,
            vec![Seg::Move(0.0, dh), arc((1.0, dh), (0.5, 0.0)), Seg::Line(1.0, 1.0 - dh), arc((0.0, 1.0 - dh), (0.5, 1.0)), Seg::Line(0.0, dh)],
        ),
        Path::new(false, true, vec![Seg::Move(1.0, dh), arc((0.0, dh), (0.5, 2.0 * dh))]),
    ]
}

/// A swimlane: the header, a box `startSize` px tall at the top (wide at the left with `horizontal=0`) with the fill, and the whole box as the body's outline, filled only when the
/// body's colour is the header's. `swimlaneLine=0` drops the header's line.
fn swimlane(cx: &Ctx<'_>, (w, h): (f64, f64)) -> Vec<Path> {
    let start = cx.style.header_size().max(0.0);
    let header = if cx.style.flag(Key::Horizontal) {
        let s = over(start, h).min(1.0);
        Path::polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, s), (0.0, s)])
    } else {
        let s = over(start, w).min(1.0);
        Path::polygon(&[(0.0, 0.0), (s, 0.0), (s, 1.0), (0.0, 1.0)])
    };
    let header = Path { line: cx.style.flag(Key::SwimlaneLine), ..header };
    let body = Path { fill: cx.body_filled, ..Path::polygon(&BOX) };
    vec![header, body]
}

/// The sides a `partialRectangle` keeps, each a line, in the order top, right, bottom, left.
fn sides(style: &Style) -> Option<Path> {
    let all = [
        (Key::Top, ((0.0, 0.0), (1.0, 0.0))),
        (Key::Right, ((1.0, 0.0), (1.0, 1.0))),
        (Key::Bottom, ((1.0, 1.0), (0.0, 1.0))),
        (Key::Left, ((0.0, 1.0), (0.0, 0.0))),
    ];
    let kept: Vec<Line> = all.iter().filter(|(key, _)| style.flag(*key)).map(|(_, line)| *line).collect();
    (!kept.is_empty()).then(|| Path::lines(&kept))
}

/// The paths of a shape of `family` in its frame, before the direction and the flips turn them (the table).
fn paths_of(family: Family, cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = cx.frame();
    let style = cx.style;
    match family {
        Family::Box | Family::Image | Family::Stencil | Family::Stand => vec![Path::polygon(&BOX)],
        Family::Ellipse => vec![Path::new(true, true, vec![Seg::Ellipse(Disc::Fill { inset: 0.0 })])],
        Family::DoubleEllipse => {
            let margin = style.num(Key::Margin).unwrap_or(4.0).clamp(0.0, w.min(h) / 2.0);
            vec![
                Path::new(true, true, vec![Seg::Ellipse(Disc::Fill { inset: 0.0 })]),
                Path::new(false, true, vec![Seg::Ellipse(Disc::Fill { inset: margin })]),
            ]
        }
        Family::Rhombus => vec![Path::polygon(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)])],
        Family::Triangle => vec![Path::polygon(&[(0.0, 0.0), (1.0, 0.5), (0.0, 1.0)])],
        Family::Hexagon => {
            let s = size_share(style, 0.25, 20.0, w, 0.5);
            vec![Path::polygon(&[(s, 0.0), (1.0 - s, 0.0), (1.0, 0.5), (1.0 - s, 1.0), (s, 1.0), (0.0, 0.5)])]
        }
        Family::Parallelogram => {
            let s = size_share(style, 0.2, 20.0, w, 1.0);
            vec![Path::polygon(&[(0.0, 1.0), (s, 0.0), (1.0, 0.0), (1.0 - s, 1.0)])]
        }
        Family::Trapezoid => {
            let s = size_share(style, 0.2, 20.0, w, 0.5);
            vec![Path::polygon(&[(0.0, 1.0), (s, 0.0), (1.0 - s, 0.0), (1.0, 1.0)])]
        }
        Family::Step => {
            let s = size_share(style, 0.2, 20.0, w, 1.0);
            vec![Path::polygon(&[(0.0, 0.0), (1.0 - s, 0.0), (1.0, 0.5), (1.0 - s, 1.0), (0.0, 1.0), (s, 0.5)])]
        }
        Family::Process => {
            let s = size_share(style, 0.1, 20.0, w, 0.5);
            vec![Path::polygon(&BOX), Path::lines(&[((s, 0.0), (s, 1.0)), ((1.0 - s, 0.0), (1.0 - s, 1.0))])]
        }
        Family::Note => {
            let (dx, dy) = (px_share(style, 30.0, w), px_share(style, 30.0, h));
            vec![
                Path::polygon(&[(0.0, 0.0), (1.0 - dx, 0.0), (1.0, dy), (1.0, 1.0), (0.0, 1.0)]),
                Path::new(false, true, vec![Seg::Move(1.0 - dx, 0.0), Seg::Line(1.0 - dx, dy), Seg::Line(1.0, dy)]),
            ]
        }
        Family::Card => {
            let (dx, dy) = (px_share(style, 30.0, w), px_share(style, 30.0, h));
            vec![Path::polygon(&[(dx, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, dy)])]
        }
        Family::Cylinder => cylinder(px_share(style, 15.0, h).min(0.5)),
        Family::Document => {
            let hs = size_share(style, 0.3, 30.0, h, 1.0);
            let mut segs = vec![Seg::Move(0.0, 0.0), Seg::Line(1.0, 0.0), Seg::Line(1.0, 1.0 - hs / 2.0)];
            segs.extend(wave(hs));
            segs.push(Seg::Line(0.0, 0.0));
            vec![Path::new(true, true, segs)]
        }
        Family::Line => vec![Path::new(false, true, vec![Seg::Move(0.0, 0.5), Seg::Line(1.0, 0.5)])],
        Family::PartialRect => {
            let mut paths = vec![Path { line: false, ..Path::polygon(&BOX) }];
            paths.extend(sides(style));
            paths
        }
        Family::Waypoint => vec![Path::new(true, true, vec![Seg::Ellipse(Disc::Dot { radius: 3.0 })])],
        Family::Swimlane => swimlane(cx, (w, h)),
        Family::Cloud => vec![cloud()],
        Family::SingleArrow => vec![Path::polygon(&single_arrow(style))],
        Family::DoubleArrow => vec![Path::polygon(&double_arrow(style))],
        Family::CurlyBracket => vec![curly_bracket(style)],
        Family::Module => module(style, &cx.sides()),
        Family::Folder => folder(style, &cx.sides()),
        Family::Cube => cube(style, &cx.sides()),
        Family::UmlFrame => uml_frame(style, &cx.sides(), cx.body_filled),
        Family::Callout => vec![callout(style, &cx.sides())],
        Family::Lifeline => lifeline(style, &cx.sides()),
    }
}

/// A measure in px that the key `key` of a shape gives: the style's number, or `default` when it gives none or no finite number.
fn px_of(style: &Style, key: Key, default: f64) -> f64 {
    clamp_px(style.num(key).filter(|n| n.is_finite()).unwrap_or(default))
}

/// Lines through `points`.
fn through(points: &[(&Len, &Len)]) -> Vec<Seg> {
    points.iter().enumerate().map(|(i, (x, y))| if i == 0 { Seg::MoveAt(Spot::new(x, y)) } else { Seg::LineAt(Spot::new(x, y)) }).collect()
}

/// A box as wide as the frame, from `top` down to `bottom`, whose corners are arcs of the radius `r`.
fn round_box(w: &Len, (top, bottom): (&Len, &Len), r: &Len) -> Vec<Seg> {
    let zero = &Len::ZERO;
    // The middle of a corner's arc is this much of its radius in from each side.
    let off = &r.times(1.0 - std::f64::consts::FRAC_1_SQRT_2);
    let (right, high, low) = (&w.minus(r), &top.plus(r), &bottom.minus(r));
    let (far, near, deep) = (&w.minus(off), &top.plus(off), &bottom.minus(off));
    let arc = |via: (&Len, &Len), to: (&Len, &Len)| Seg::CornerAt { via: Spot::new(via.0, via.1), to: Spot::new(to.0, to.1) };
    let line = |x: &Len, y: &Len| Seg::LineAt(Spot::new(x, y));
    vec![
        Seg::MoveAt(Spot::new(zero, high)),
        arc((off, near), (r, top)),
        line(right, top),
        arc((far, near), (w, high)),
        line(w, low),
        arc((far, deep), (right, bottom)),
        line(r, bottom),
        arc((off, deep), (zero, low)),
        line(zero, high),
    ]
}

/// What a `module`'s `jettyWidth` and `jettyHeight` are when the style says nothing, in px.
const JETTY: (f64, f64) = (20.0, 10.0);

/// The paths of a `module` in a frame of `w` by `h`: its body, half a jetty in from the left side, with the outer halves of its two jetties; and the inner halves, with no fill. The
/// jetties are `jettyWidth` by `jettyHeight` px at any size of the box. As in draw.io, their height is held in a box too low for them and their width is not held.
///
/// Adapted from draw.io's `ModuleShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same
/// points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
fn module(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let width = px_of(style, Key::JettyWidth, JETTY.0);
    let (x0, x1) = (Len::px(width / 2.0), Len::px(width));
    let dy = Len::px(px_of(style, Key::JettyHeight, JETTY.1));
    let low = h.minus(&dy);
    let top = dy.min(&low);
    let second = top.plus(&dy.times(2.0)).min(&low);
    let (top_end, second_end) = (top.plus(&dy), second.plus(&dy));
    let zero = &Len::ZERO;
    let body = through(&[
        (&x0, zero),
        (w, zero),
        (w, h),
        (&x0, h),
        (&x0, &second_end),
        (zero, &second_end),
        (zero, &second),
        (&x0, &second),
        (&x0, &top_end),
        (zero, &top_end),
        (zero, &top),
        (&x0, &top),
        (&x0, zero),
    ]);
    let mut inner = through(&[(&x0, &top), (&x1, &top), (&x1, &top_end), (&x0, &top_end)]);
    inner.extend(through(&[(&x0, &second), (&x1, &second), (&x1, &second_end), (&x0, &second_end)]));
    vec![Path::new(true, true, body), Path::new(false, true, inner)]
}

/// What a `folder`'s `tabWidth` and `tabHeight` are when the style says nothing, in px.
const TAB: (f64, f64) = (60.0, 20.0);

/// What a `folder`'s `arcSize` is when the style says nothing: a share of the shorter side (not a percentage, as a rectangle's is), or px with `absoluteArcSize`.
const FOLDER_ARC: f64 = 0.1;

/// A `folder`'s `arcSize`, at least nothing.
fn folder_arc(style: &Style) -> f64 {
    style.num(Key::ArcSize).filter(|n| n.is_finite()).map_or(FOLDER_ARC, |n| clamp_px(n).max(0.0))
}

/// The radius of the corners of a `folder`'s body in a frame of `w` by `h` with a tab `base` high, held to half the width and half the body.
fn folder_corner(style: &Style, (w, h): (&Len, &Len), base: &Len) -> Len {
    let size = folder_arc(style);
    let corner = if style.flag(Key::AbsoluteArcSize) { Len::px(size) } else { w.times(size).min(&h.times(size)) };
    corner.min(&w.times(0.5)).min(&h.minus(base).times(0.5))
}

/// The paths of a `folder` in a frame of `w` by `h`: the tab and the body in one section, and the triangle of `folderSymbol=triangle`, with no fill. The tab is `tabWidth` by
/// `tabHeight` px at any size of the box, held in it as draw.io holds it: with room for a corner of the body at each end, rounded or not. `rounded=1` rounds the body's corners alone.
///
/// The rows are the same at every size of the box: only the style says whether a corner is an arc.
///
/// Adapted from draw.io's `FolderShape.prototype.paintVertexShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the
/// same points, as lengths in the box. draw.io leaves the tab open along the body's top, whose line is drawn there; here it is closed, so that each of the two is a ring of the fill. See
/// `NOTICE` and `docs/provenance.md`.
fn folder(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let zero = &Len::ZERO;
    let held = |key: Key, default: f64, side: &Len| Len::px(px_of(style, key, default).max(0.0)).min(side);
    let base = held(Key::TabHeight, TAB.1, h);
    let corner = folder_corner(style, (w, h), &base);
    let tab = held(Key::TabWidth, TAB.0, w).max(&corner).min(&w.minus(&corner));
    let round = style.flag(Key::Rounded) && folder_arc(style) > 0.0;
    let r = if round { corner } else { Len::ZERO };
    let (from, to) = if style.text(Key::TabPosition) == Some("left") { (r.clone(), tab) } else { (w.minus(&tab), w.minus(&r)) };
    let mut segs = through(&[(&from, &base), (&from, zero), (&to, zero), (&to, &base), (&from, &base)]);
    if round {
        segs.extend(round_box(w, (&base, h), &r));
    } else {
        segs.extend(through(&[(zero, &base), (w, &base), (w, h), (zero, h), (zero, &base)]));
    }
    let mut paths = vec![Path::new(true, true, segs)];
    if style.text(Key::FolderSymbol) == Some("triangle") {
        let [left, middle, right] = [30.0, 20.0, 10.0].map(|px| w.minus(&Len::px(px)));
        let (foot, tip) = (base.plus(&Len::px(20.0)), base.plus(&Len::px(10.0)));
        paths.push(Path::new(false, true, through(&[(&left, &foot), (&middle, &tip), (&right, &foot), (&left, &foot)])));
    }
    paths
}

/// What a `cube`'s `size` is when the style says nothing: its depth in px.
const CUBE_SIZE: f64 = 20.0;

/// The paths of a `cube` in a frame of `w` by `h`: its outline, whose depth of `size` px goes to the top left, and the three edges that meet at the front's corner, with no fill. The
/// depth is held to the shorter side. draw.io shades the top and the left side by `darkOpacity` and `darkOpacity2`: a shape here has one fill, so they are kept for the save alone.
///
/// Adapted from draw.io's `CubeShape.prototype.paintVertexShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the
/// same points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
fn cube(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let zero = &Len::ZERO;
    let s = &Len::px(px_of(style, Key::Size, CUBE_SIZE).max(0.0)).min(w).min(h);
    let outline = through(&[(zero, zero), (&w.minus(s), zero), (w, s), (w, h), (s, h), (zero, &h.minus(s)), (zero, zero)]);
    let mut edges = through(&[(s, h), (s, s), (zero, zero)]);
    edges.extend(through(&[(s, s), (w, s)]));
    vec![Path::new(true, true, outline), Path::new(false, true, edges)]
}

/// What the `width` and the `height` of a `umlFrame`'s tab are when the style says nothing, in px.
const FRAME_TAB: (f64, f64) = (60.0, 30.0);

/// How much of a `umlFrame`'s tab its cut corner takes, across and up, in px: the least the tab is.
const FRAME_CUT: (f64, f64) = (10.0, 15.0);

/// The paths of a `umlFrame` in a frame of `w` by `h`: its tab, `width` by `height` px with the bottom right corner cut, and the line of the rest of the box, with no fill, so that what
/// the frame holds shows. `body_filled` adds the body, filled and with no line: draw.io fills it with `swimlaneFillColor`, and a shape here has one fill. It goes round the tab,
/// since two fills of one shape that lie over each other leave a hole.
///
/// Adapted from draw.io's `UmlFrame.prototype.paintBackground` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same
/// points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
fn uml_frame(style: &Style, (w, h): &(Len, Len), body_filled: bool) -> Vec<Path> {
    let zero = &Len::ZERO;
    let wide = &Len::px(px_of(style, Key::Width, FRAME_TAB.0).max(FRAME_CUT.0)).min(w);
    let high = &Len::px(px_of(style, Key::Height, FRAME_TAB.1).max(FRAME_CUT.1)).min(h);
    let (across, up) = (&wide.minus(&Len::px(FRAME_CUT.0)).max(zero), &high.minus(&Len::px(FRAME_CUT.1)).max(zero));
    let tab = through(&[(zero, zero), (wide, zero), (wide, up), (across, high), (zero, high), (zero, zero)]);
    let rest = through(&[(wide, zero), (w, zero), (w, h), (zero, h), (zero, high)]);
    let mut paths = Vec::new();
    if body_filled {
        let body = through(&[(wide, zero), (w, zero), (w, h), (zero, h), (zero, high), (across, high), (wide, up), (wide, zero)]);
        paths.push(Path::new(true, false, body));
    }
    paths.extend([Path::new(true, true, tab), Path::new(false, true, rest)]);
    paths
}

/// What a `callout`'s `size` and `base` are when the style says nothing, in px: how high its tail is, and how wide at its root.
const CALLOUT_TAIL: (f64, f64) = (30.0, 20.0);

/// What a `callout`'s `position` and `position2` are when the style says nothing: the shares of the width where the root of its tail begins and where its tip is.
const CALLOUT_PLACE: f64 = 0.5;

/// What the `arcSize` of a `callout` is when the style says nothing: twice the radius of a corner in px, as a polygon's is.
const CALLOUT_ARC: f64 = 20.0;

/// The outline of a `callout` in a frame of `w` by `h`: its body, and on the bottom of it the tail, `size` px high, whose root begins at `position` of the width and is `base` px wide,
/// and whose tip is at `position2` of the width on the bottom of the box. `rounded=1` rounds the four corners of the body, each held to half the sides that meet there, and never the
/// tip; draw.io softens the two bends at the root too, which are left sharp here.
///
/// The rows are the same at every size of the box: only the style says whether a corner is an arc.
///
/// Adapted from draw.io's `CalloutShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same
/// points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
fn callout(style: &Style, (w, h): &(Len, Len)) -> Path {
    let zero = &Len::ZERO;
    let held = |key: Key, default: f64, side: &Len| Len::px(px_of(style, key, default).max(0.0)).min(side);
    let body = &h.minus(&held(Key::Size, CALLOUT_TAIL.0, h));
    let from = &w.times(share_of(style, Key::Position, CALLOUT_PLACE));
    let to = &from.plus(&held(Key::Base, CALLOUT_TAIL.1, w)).min(w);
    let tip = &w.times(share_of(style, Key::Position2, CALLOUT_PLACE));
    let radius = style.num(Key::ArcSize).filter(|n| n.is_finite()).map_or(CALLOUT_ARC, |n| clamp_px(n).max(0.0)) / 2.0;
    if !(style.flag(Key::Rounded) && radius > 0.0) {
        return Path::new(true, true, through(&[(zero, zero), (w, zero), (w, body), (to, body), (tip, h), (from, body), (zero, body), (zero, zero)]));
    }
    let r = &Len::px(radius).min(&w.times(0.5)).min(&body.times(0.5));
    // The corners beside the tail have half of what is left of the bottom.
    let (right, left) = (&r.min(&w.minus(to).times(0.5)), &r.min(&from.times(0.5)));
    // The middle of a corner's arc is this much of its radius in from each side.
    let off = |r: &Len| r.times(1.0 - std::f64::consts::FRAC_1_SQRT_2);
    let arc = |via: (&Len, &Len), to: (&Len, &Len)| Seg::CornerAt { via: Spot::new(via.0, via.1), to: Spot::new(to.0, to.1) };
    let line = |x: &Len, y: &Len| Seg::LineAt(Spot::new(x, y));
    Path::new(
        true,
        true,
        vec![
            Seg::MoveAt(Spot::new(zero, r)),
            arc((&off(r), &off(r)), (r, zero)),
            line(&w.minus(r), zero),
            arc((&w.minus(&off(r)), &off(r)), (w, r)),
            line(w, &body.minus(right)),
            arc((&w.minus(&off(right)), &body.minus(&off(right))), (&w.minus(right), body)),
            line(to, body),
            line(tip, h),
            line(from, body),
            line(left, body),
            arc((&off(left), &body.minus(&off(left))), (zero, &body.minus(left))),
            line(zero, r),
        ],
    )
}

/// What a `umlLifeline`'s `size` is when the style says nothing: how high its head is, in px.
const LIFELINE_HEAD: f64 = 40.0;

/// How high the head of a `umlLifeline` is in a frame `h` high: `size` px, held to the frame, or to half of it with `lifelineMirror=1`, so that the head and the foot never lie over
/// each other.
fn lifeline_head(style: &Style, h: &Len) -> Len {
    let most = if style.flag(Key::LifelineMirror) { h.times(0.5) } else { h.clone() };
    Len::px(px_of(style, Key::Size, LIFELINE_HEAD).max(0.0)).min(&most)
}

/// The one `participant` of a `umlLifeline` that is drawn as its head in place of a box.
const ACTOR: &str = "umlActor";

/// Whether the head of a `umlLifeline` is drawn as the style says: draw.io draws any of its shapes there, and this one a box and the actor.
pub(super) fn lifeline_head_is_drawn(style: &Style) -> bool {
    style.text(Key::Participant).is_none_or(|participant| participant == ACTOR)
}

/// The paths of a `umlLifeline` in a frame of `w` by `h`: its head, a box (with the corners of a rectangle for `rounded=1`) or the actor of `participant=umlActor`; the same at its foot
/// with `lifelineMirror=1`; and last its stem, with no fill. draw.io draws the stem dashed, unless `lifelineDashed=0`, and in `lifelineColor`: a shape here has one line for all of
/// it, so the stem has the head's, and the two are kept for the save alone. So is the copy of the label at a mirrored foot not drawn: a shape has one text.
///
/// The rows are the same at every size of the box: only the style says which there are.
///
/// Adapted from draw.io's `UmlLifeline.prototype.paintBackground` and `UmlActorShape.prototype.paintBackground` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0,
/// Copyright (c) 2006-2015, JGraph Holdings Ltd): the same points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
fn lifeline(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let zero = &Len::ZERO;
    let size = &lifeline_head(style, h);
    let foot = &h.minus(size);
    let head = |top: &Len, bottom: &Len| -> Vec<Path> {
        if style.text(Key::Participant) == Some(ACTOR) {
            return actor(w, top, size);
        }
        let corner = style.corner(Corners::Box).map(|radius| match radius {
            Radius::Percent(p) => w.times(p / 100.0).min(&size.times(p / 100.0)),
            Radius::Px(px) => Len::px(clamp_px(px)).min(&w.times(0.5)).min(&size.times(0.5)),
        });
        let segs = match corner {
            Some(r) => round_box(w, (top, bottom), &r),
            None => through(&[(zero, top), (w, top), (w, bottom), (zero, bottom), (zero, top)]),
        };
        vec![Path::new(true, true, segs)]
    };
    let mut paths = head(zero, size);
    let mirrored = style.flag(Key::LifelineMirror);
    if mirrored {
        paths.extend(head(foot, h));
    }
    let middle = &w.times(0.5);
    paths.push(Path::new(false, true, through(&[(middle, size), (middle, if mirrored { foot } else { h })])));
    paths
}

/// The stick figure of draw.io's `umlActor`, as wide as a frame of the width `w` and `size` high from `top` down: its face, and its body, arms and legs, with no fill.
fn actor(w: &Len, top: &Len, size: &Len) -> Vec<Path> {
    let zero = &Len::ZERO;
    let down = |share: f64| top.plus(&size.times(share));
    let (middle, face, neck, arms, hip, feet) = (&w.times(0.5), &down(0.125), &down(0.25), &down(1.0 / 3.0), &down(2.0 / 3.0), &down(1.0));
    let circle = Seg::EllipseAt { centre: Spot::new(middle, face), a: Spot::new(&w.times(0.75), face), b: Spot::new(middle, top) };
    let strokes = [
        [(middle, neck), (middle, hip)],
        [(middle, arms), (zero, arms)],
        [(middle, arms), (w, arms)],
        [(middle, hip), (zero, feet)],
        [(middle, hip), (w, feet)],
    ];
    let body = strokes.iter().flat_map(|stroke| through(stroke)).collect();
    vec![Path::new(true, true, vec![circle]), Path::new(false, true, body)]
}

/// How far in from each side of a shape's box its label is laid out, as lengths.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Inset {
    pub(super) left: Len,
    pub(super) top: Len,
    pub(super) right: Len,
    pub(super) bottom: Len,
}

impl Inset {
    /// The sides turned by `direction` and mirrored by `flip`, as [`orient`] turns a point: the lengths already name the sides of the box ([`Ctx::sides`]).
    fn oriented(self, direction: Direction, flip: (bool, bool)) -> Inset {
        let Inset { left, top, right, bottom } = self;
        let (left, top, right, bottom) = match direction {
            Direction::East => (left, top, right, bottom),
            Direction::South => (bottom, left, top, right),
            Direction::West => (right, bottom, left, top),
            Direction::North => (top, right, bottom, left),
        };
        let (left, right) = if flip.0 { (right, left) } else { (left, right) };
        let (top, bottom) = if flip.1 { (bottom, top) } else { (top, bottom) };
        Inset { left, top, right, bottom }
    }

    /// The width and the height of what is left of the box, at least nothing.
    pub(super) fn size(&self) -> (Len, Len) {
        let left = |side: &Len, a: &Len, b: &Len| side.minus(a).minus(b).max(&Len::ZERO);
        (left(&Len::WIDTH, &self.left, &self.right), left(&Len::HEIGHT, &self.top, &self.bottom))
    }

    /// The middle of it in the model's own frame, `y` up from the bottom of the box.
    pub(super) fn middle(&self) -> (Len, Len) {
        let half = |side: &Len, from: &Len, to: &Len| side.plus(from).minus(to).times(0.5);
        (half(&Len::WIDTH, &self.left, &self.right), half(&Len::HEIGHT, &self.bottom, &self.top))
    }

    /// The left, the top, the right and the bottom in a box of `w` by `h` inches.
    pub(super) fn values(&self, w: f64, h: f64) -> [f64; 4] {
        [&self.left, &self.top, &self.right, &self.bottom].map(|side| side.value(w, h))
    }
}

/// What `tabWidth` and `tabHeight` count for in the place of a `folder`'s label when the style says nothing, in px: not what the tab is drawn with then ([`TAB`]).
const LABEL_TAB: f64 = 15.0;

/// Where draw.io lays out the label of a shape of `family`, turned and mirrored as [`paths`] turns the outline; `None` for the whole box. With `boundedLbl=1` the label of a `cube` is
/// on its front, and that of a `folder` in its body, or in its tab with `labelInHeader=1`. That of a `umlFrame` is always in its tab, that of a `callout`
/// in its body, and that of a `umlLifeline` in its head.
///
/// Adapted from draw.io's `getLabelMargins` of `CubeShape`, `FolderShape`, `UmlFrame` and `CalloutShape` and `getLabelBounds` of `UmlLifeline`
/// (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same margins, as lengths in the box, not rounded to a whole px.
/// A folder or a frame turned a quarter has its label in its turned tab, where draw.io measures the tab along the other side of the box; a lifeline turned or mirrored has it in its
/// head, where draw.io leaves it at the top of the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn label_inset(family: Family, cx: &Ctx<'_>, flip: (bool, bool)) -> Option<Inset> {
    let style = cx.style;
    if !matches!(family, Family::UmlFrame | Family::Callout | Family::Lifeline) && !style.flag(Key::BoundedLbl) {
        return None;
    }
    let (w, h) = &cx.sides();
    let held = |key: Key, default: f64, side: &Len| Len::px(px_of(style, key, default).max(0.0)).min(side);
    let none = Len::ZERO;
    let inset = match family {
        Family::Cube => Inset { left: held(Key::Size, CUBE_SIZE, w), top: held(Key::Size, CUBE_SIZE, h), right: none.clone(), bottom: none },
        Family::Folder => {
            let base = held(Key::TabHeight, LABEL_TAB, h);
            if style.flag(Key::LabelInHeader) {
                let rest = w.minus(&held(Key::TabWidth, LABEL_TAB, w));
                let corner = if style.flag(Key::Rounded) { folder_corner(style, (w, h), &base) } else { none.clone() };
                let (left, right) = if style.text(Key::TabPosition) == Some("left") { (corner, rest) } else { (rest, corner) };
                Inset { left, top: none, right, bottom: h.minus(&base) }
            } else {
                Inset { left: none.clone(), top: base, right: none.clone(), bottom: none }
            }
        }
        Family::UmlFrame => Inset {
            left: none.clone(),
            top: none,
            right: w.minus(&held(Key::Width, FRAME_TAB.0, w)),
            bottom: h.minus(&held(Key::Height, FRAME_TAB.1, h)),
        },
        Family::Callout => Inset { left: none.clone(), top: none.clone(), right: none, bottom: held(Key::Size, CALLOUT_TAIL.0, h) },
        Family::Lifeline => Inset { left: none.clone(), top: none.clone(), right: none, bottom: h.minus(&lifeline_head(style, h)) },
        _ => return None,
    };
    Some(inset.oriented(cx.direction, flip))
}

/// What a `curlyBracket`'s `size` is when the style says nothing: the stem's share of the width from the left.
const BRACKET_SIZE: f64 = 0.5;

/// The line of a `curlyBracket` opening east, from its top right corner: along the top to the stem at `size` of the width (a share, held to 0 to 1, which `fixedSize`
/// does not make px), down to the middle, out to the point on the left side and back over itself, down, and along the bottom. It never takes the fill, and the
/// `Rounding` of a polygon rounds its four bends (the fold at the point has no corner to round).
///
/// Adapted from draw.io's `CurlyBracketShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings
/// Ltd): the same points, as shares of the box. See `NOTICE` and `docs/provenance.md`.
fn curly_bracket(style: &Style) -> Path {
    let stem = share_of(style, Key::Size, BRACKET_SIZE);
    let points = [(1.0, 0.0), (stem, 0.0), (stem, 0.5), (0.0, 0.5), (stem, 0.5), (stem, 1.0), (1.0, 1.0)];
    let segs = points.iter().enumerate().map(|(i, p)| if i == 0 { Seg::Move(p.0, p.1) } else { Seg::Line(p.0, p.1) }).collect();
    Path::new(false, true, segs)
}

/// A share that the key `key` of a shape gives: the style's number, or `default` when it gives none or no finite number, held to 0 to 1 as draw.io holds it.
fn share_of(style: &Style, key: Key, default: f64) -> f64 {
    style.num(key).filter(|n| n.is_finite()).unwrap_or(default).clamp(0.0, 1.0)
}

/// What the arrows' `arrowWidth` is when the style says nothing: the shaft's share of the height.
const ARROW_WIDTH: f64 = 0.3;

/// What the arrows' `arrowSize` is when the style says nothing: a head's share of the width.
const ARROW_SIZE: f64 = 0.2;

/// The top and the bottom of an arrow's shaft, centred, and the length of a head, as shares of the box: `arrowWidth` of the height and `arrowSize` of the width.
fn arrow_measures(style: &Style) -> (f64, f64, f64) {
    let width = share_of(style, Key::ArrowWidth, ARROW_WIDTH);
    let top = (1.0 - width) / 2.0;
    (top, top + width, share_of(style, Key::ArrowSize, ARROW_SIZE))
}

/// The corners of a `singleArrow` pointing east, from the shaft's top-left corner.
///
/// Adapted from draw.io's `SingleArrowShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings
/// Ltd): the same corners, as shares of the box. See `NOTICE` and `docs/provenance.md`.
fn single_arrow(style: &Style) -> [(f64, f64); 7] {
    let (top, bottom, head) = arrow_measures(style);
    let neck = 1.0 - head;
    [(0.0, top), (neck, top), (neck, 0.0), (1.0, 0.5), (neck, 1.0), (neck, bottom), (0.0, bottom)]
}

/// The corners of a `doubleArrow` lying east and west, from its west point.
///
/// Adapted from draw.io's `DoubleArrowShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings
/// Ltd): the same corners, as shares of the box. See `NOTICE` and `docs/provenance.md`.
fn double_arrow(style: &Style) -> [(f64, f64); 10] {
    let (top, bottom, head) = arrow_measures(style);
    let neck = 1.0 - head;
    [(0.0, 0.5), (head, 0.0), (head, top), (neck, top), (neck, 0.0), (1.0, 0.5), (neck, 1.0), (neck, bottom), (head, bottom), (head, 1.0)]
}

/// The curves of a `cloud`, each its control point from the pen, its control point into its end and its end, from the start [`CLOUD_START`] back to it.
///
/// Adapted from draw.io's `mxCloud.redrawPath` (`src/main/webapp/mxgraph/src/shape/mxCloud.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and
/// draw.io AG): the same points, written as shares of the box. See `NOTICE` and `docs/provenance.md`.
const CLOUD_CURVES: [[(f64, f64); 3]; 6] = [
    [(0.05, 0.25), (0.0, 0.5), (0.16, 0.55)],
    [(0.0, 0.66), (0.18, 0.9), (0.31, 0.8)],
    [(0.4, 1.0), (0.7, 1.0), (0.8, 0.8)],
    [(1.0, 0.8), (1.0, 0.6), (0.875, 0.5)],
    [(1.0, 0.3), (0.8, 0.1), (0.625, 0.2)],
    [(0.5, 0.05), (0.3, 0.05), (0.25, 0.25)],
];

/// Where a `cloud`'s outline begins and ends.
const CLOUD_START: (f64, f64) = (0.25, 0.25);

/// The outline of a `cloud`: one filled path of six cubic curves, which a resize stretches with the box as draw.io does.
fn cloud() -> Path {
    let mut segs = Vec::with_capacity(CLOUD_CURVES.len() + 1);
    segs.push(Seg::Move(CLOUD_START.0, CLOUD_START.1));
    segs.extend(CLOUD_CURVES.iter().map(|&[c1, c2, to]| Seg::Cubic { c1, c2, to }));
    Path::new(true, true, segs)
}

/// A point of a path turned by `direction` and mirrored by `flip`, in shares of the box: `south` is a quarter turn clockwise on the page, `west` a half and
/// `north` three quarters, about the centre of the box; the mirror follows the turn.
fn orient(p: (f64, f64), direction: Direction, flip: (bool, bool)) -> (f64, f64) {
    let (u, v) = p;
    let (x, y) = match direction {
        Direction::East => (u, v),
        Direction::South => (1.0 - v, u),
        Direction::West => (1.0 - u, 1.0 - v),
        Direction::North => (v, 1.0 - u),
    };
    (if flip.0 { 1.0 - x } else { x }, if flip.1 { 1.0 - y } else { y })
}

/// The paths of a shape of `family`, turned and mirrored, in shares of the box.
pub(super) fn paths(family: Family, cx: &Ctx<'_>, flip: (bool, bool)) -> Vec<Path> {
    let mut paths = paths_of(family, cx);
    if cx.direction == Direction::East && flip == (false, false) {
        return paths;
    }
    for path in &mut paths {
        for seg in &mut path.segs {
            *seg = match *seg {
                Seg::Move(x, y) => {
                    let p = orient((x, y), cx.direction, flip);
                    Seg::Move(p.0, p.1)
                }
                Seg::Line(x, y) => {
                    let p = orient((x, y), cx.direction, flip);
                    Seg::Line(p.0, p.1)
                }
                Seg::Arc { to, via, rx, ry } => Seg::Arc { to: orient(to, cx.direction, flip), via: orient(via, cx.direction, flip), rx, ry },
                Seg::Cubic { c1, c2, to } => {
                    Seg::Cubic { c1: orient(c1, cx.direction, flip), c2: orient(c2, cx.direction, flip), to: orient(to, cx.direction, flip) }
                }
                Seg::MoveAt(ref p) => Seg::MoveAt(p.oriented(cx.direction, flip)),
                Seg::LineAt(ref p) => Seg::LineAt(p.oriented(cx.direction, flip)),
                Seg::CornerAt { ref via, ref to } => Seg::CornerAt { via: via.oriented(cx.direction, flip), to: to.oriented(cx.direction, flip) },
                Seg::EllipseAt { ref centre, ref a, ref b } => {
                    let [centre, a, b] = [centre, a, b].map(|p| p.oriented(cx.direction, flip));
                    Seg::EllipseAt { centre, a, b }
                }
                // A disc and an ellipse are the same turned and mirrored.
                Seg::Ellipse(disc) => Seg::Ellipse(disc),
            };
        }
    }
    paths
}

/// What the sections of a shape are marked with: the shape's style takes the fill or the line away (`NoFill` and `NoLine`), and the cell is hidden (`NoShow`).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Marks {
    pub(super) no_fill: bool,
    pub(super) no_line: bool,
    pub(super) hidden: bool,
}

/// The size of the box the rows are written for, in inches, and whether it was turned a quarter.
#[derive(Clone, Copy, Debug)]
pub(super) struct Box2 {
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) quarter: bool,
}

/// The formula of a length of `inches` added to or taken off `base`.
fn plus(base: &str, inches: f64) -> String {
    if inches < 0.0 { format!("{base}-{}", kit::value(-inches).text()) } else { format!("{base}+{}", kit::value(inches).text()) }
}

/// The row of an ellipse: the centre and a point on the right and a point on top, as formulas of the box.
fn ellipse_row(forms: &mut Forms<'_>, ix: u32, disc: Disc, b: Box2) -> Result<Arc<diacraft_doc::Row>, DrawioError> {
    let (a, d) = match disc {
        Disc::Fill { inset } if inset <= 0.0 => (forms.share("Width", 1.0, b.w)?, forms.share("Height", 1.0, b.h)?),
        Disc::Fill { inset } => {
            let inset = inset / 100.0;
            (
                forms.length(&format!("Width-{}", kit::value(inset).text()), b.w - inset)?,
                forms.length(&format!("Height-{}", kit::value(inset).text()), b.h - inset)?,
            )
        }
        Disc::Dot { radius } => {
            let r = radius / 100.0;
            (forms.length(&plus("Width*0.5", r), b.w * 0.5 + r)?, forms.length(&plus("Height*0.5", r), b.h * 0.5 + r)?)
        }
    };
    Ok(row(
        ix,
        Some("Ellipse"),
        vec![
            ("X", forms.share("Width", 0.5, b.w)?),
            ("Y", forms.share("Height", 0.5, b.h)?),
            ("A", a),
            ("B", forms.share("Height", 0.5, b.h)?),
            ("C", forms.share("Width", 0.5, b.w)?),
            ("D", d),
        ],
    ))
}

/// The ratio `D` of an arc whose half-axes are `rx` of the frame's width and `ry` of its height (the axis along `C`, here the box's x, over the other). In a frame turned a
/// quarter the axes have changed places, so the half-axis along the box's x is `ry` of `Width`, and the one along its y `rx` of `Height`. A formula of the two, so that the arc stays a
/// half-ellipse as the box is resized.
fn ratio(forms: &mut Forms<'_>, rx: f64, ry: f64, b: Box2) -> Result<Cell, DrawioError> {
    let (xs, ys) = if b.quarter { (ry, rx) } else { (rx, ry) };
    let (along_x, along_y) = (xs * b.w, ys * b.h);
    if along_y <= 0.0 || along_x <= 0.0 {
        return Ok(plain(1.0));
    }
    let source = format!("(Width*{})/(Height*{})", kit::value(xs).text(), kit::value(ys).text());
    forms.formula(&source, along_x / along_y, None)
}

/// The row of one piece of a path.
fn seg_row(forms: &mut Forms<'_>, ix: u32, seg: &Seg, b: Box2) -> Result<Arc<diacraft_doc::Row>, DrawioError> {
    // The model's y grows up: a share down is a share up from the bottom of what is left.
    let at = |forms: &mut Forms<'_>, (x, y): (f64, f64)| -> Result<_, DrawioError> {
        Ok((forms.share("Width", x, b.w)?, forms.share("Height", 1.0 - y, b.h)?))
    };
    let spot = |forms: &mut Forms<'_>, p: &Spot| -> Result<_, DrawioError> {
        Ok((p.x.cell(forms, b.w, b.h)?, Len::HEIGHT.minus(&p.y).cell(forms, b.w, b.h)?))
    };
    match *seg {
        Seg::Move(x, y) | Seg::Line(x, y) => {
            let (cx, cy) = at(forms, (x, y))?;
            Ok(row(ix, Some(if matches!(seg, Seg::Move(..)) { "MoveTo" } else { "LineTo" }), vec![("X", cx), ("Y", cy)]))
        }
        Seg::Arc { to, via, rx, ry } => {
            let (x, y) = at(forms, to)?;
            let (a, bb) = at(forms, via)?;
            let d = ratio(forms, rx, ry, b)?;
            Ok(row(ix, Some("EllipticalArcTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", plain(0.0)), ("D", d)]))
        }
        Seg::MoveAt(ref p) | Seg::LineAt(ref p) => {
            let (x, y) = spot(forms, p)?;
            Ok(row(ix, Some(if matches!(seg, Seg::MoveAt(_)) { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", y)]))
        }
        Seg::CornerAt { ref via, ref to } => {
            let (x, y) = spot(forms, to)?;
            let (a, bb) = spot(forms, via)?;
            // A circle's axes are as long as each other in any box.
            Ok(row(ix, Some("EllipticalArcTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", plain(0.0)), ("D", plain(1.0))]))
        }
        Seg::EllipseAt { ref centre, a: ref along, b: ref across } => {
            let ((x, y), (a, bb), (c, d)) = (spot(forms, centre)?, spot(forms, along)?, spot(forms, across)?);
            Ok(row(ix, Some("Ellipse"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
        Seg::Ellipse(disc) => ellipse_row(forms, ix, disc, b),
        Seg::Cubic { c1, c2, to } => {
            // A relative row holds its points as shares of the box, y up: plain numbers, which a resize leaves as they are.
            let up = |(x, y): (f64, f64)| (plain(kit::round9(x)), plain(kit::round9(1.0 - y)));
            let ((x, y), (a, bb), (c, d)) = (up(to), up(c1), up(c2));
            Ok(row(ix, Some("RelCubBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
    }
}

/// The scale of a section as text and as the value it has in a box of `b`, both with the numbers the formula writes.
fn scale_of(scale: Scale, b: Box2) -> (String, f64) {
    let (w, h) = (kit::round9(scale.w), kit::round9(scale.h));
    (format!("MIN(Width*{},Height*{})", kit::value(w).text(), kit::value(h).text()), (b.w * w).min(b.h * h))
}

/// The cell of a coordinate of a stencil's point along `side` (`Width` or `Height`) of a box `size` inches long.
fn coord(forms: &mut Forms<'_>, side: &str, size: f64, c: Coord, scale: &(String, f64)) -> Result<Cell, DrawioError> {
    let (k, u) = (kit::round9(c.k), kit::round9(c.u));
    let base = if k == 0.0 {
        None
    } else if k == 1.0 {
        Some(side.to_owned())
    } else if k < 0.0 {
        Some(format!("-{side}*{}", kit::value(-k).text()))
    } else {
        Some(format!("{side}*{}", kit::value(k).text()))
    };
    let term = (u != 0.0).then(|| if u.abs() == 1.0 { scale.0.clone() } else { format!("{}*{}", scale.0, kit::value(u.abs()).text()) });
    let total = k * size + u * scale.1;
    match (base, term) {
        (None, None) => Ok(kit::length(0.0)),
        (Some(base), None) => forms.length(&base, total),
        (None, Some(term)) => forms.length(&if u < 0.0 { format!("-{term}") } else { term }, total),
        (Some(base), Some(term)) => forms.length(&format!("{base}{}{term}", if u < 0.0 { '-' } else { '+' }), total),
    }
}

/// The angle `C` and the ratio `D` of a tilted ellipse as formulas of the box ([`Ratio::Tilted`]), so that a resize draws the stretched ellipse; `None` where the numbers or a box
/// of no height give no formula.
fn tilted(forms: &mut Forms<'_>, (aspect, cross, major): (f64, f64, bool), b: Box2) -> Result<Option<(Cell, Cell)>, DrawioError> {
    // The constants as the formulas write them, so that the cached values are what the formulas give.
    let (aspect, twice, minor) = (kit::round9(aspect), kit::round9(2.0 * cross), kit::round9(2.0 * (1.0 - cross * cross).max(0.0).sqrt()));
    let s = b.w / b.h * aspect;
    if !(s.is_finite() && s > 0.0 && twice != 0.0 && minor > 0.0) {
        return Ok(None);
    }
    let (lean, even) = (twice * s, s * s - 1.0);
    let sum = s * s + 1.0 + (even * even + lean * lean).sqrt();
    let text = format!("(Width/Height*{})", kit::value(aspect).text());
    let lean_text = format!("({}*{text})", kit::value(twice).text());
    let sum_text = format!("({text}^2+1+SQRT(({text}^2-1)^2+{lean_text}^2))");
    let minor_text = format!("({}*{text})", kit::value(minor).text());
    let (c, angle, d, ratio) = if major {
        (format!("ATAN2({lean_text},{text}^2-1)/2"), lean.atan2(even) / 2.0, format!("{sum_text}/{minor_text}"), sum / (minor * s))
    } else {
        (format!("ATAN2(-{lean_text},1-{text}^2)/2"), (-lean).atan2(-even) / 2.0, format!("{minor_text}/{sum_text}"), minor * s / sum)
    };
    Ok(Some((forms.formula(&c, angle, Some("DEG"))?, forms.formula(&d, ratio, None)?)))
}

/// The cell of a coordinate of a stencil's point as a share of `side`, `size` inches long, as the relative rows have it: a plain number, or for a stencil that keeps its ratio the
/// formula that gives the share at any size. A side of no size gives the share of the box alone.
fn rel(forms: &mut Forms<'_>, side: &str, size: f64, c: Coord, scale: &(String, f64)) -> Result<Cell, DrawioError> {
    let (k, u) = (kit::round9(c.k), kit::round9(c.u));
    if u == 0.0 || size <= 0.0 {
        return Ok(plain(k));
    }
    let term = if u.abs() == 1.0 { scale.0.clone() } else { format!("{}*{}", scale.0, kit::value(u.abs()).text()) };
    let base = if k == 0.0 { None } else { Some(kit::value(k).text().to_owned()) };
    let sign = match (&base, u < 0.0) {
        (_, true) => "-",
        (Some(_), false) => "+",
        (None, false) => "",
    };
    let source = format!("{}{sign}{term}/{side}", base.unwrap_or_default());
    forms.formula(&source, k + u * scale.1 / size, None)
}

/// The row of a stencil's section.
fn free_row(forms: &mut Forms<'_>, ix: u32, free: &FreeRow, scale: &(String, f64), b: Box2) -> Result<Arc<diacraft_doc::Row>, DrawioError> {
    let at = |forms: &mut Forms<'_>, p: Pnt| -> Result<(Cell, Cell), DrawioError> {
        Ok((coord(forms, "Width", b.w, p.x, scale)?, coord(forms, "Height", b.h, p.y, scale)?))
    };
    let share = |forms: &mut Forms<'_>, p: Pnt| -> Result<(Cell, Cell), DrawioError> {
        Ok((rel(forms, "Width", b.w, p.x, scale)?, rel(forms, "Height", b.h, p.y, scale)?))
    };
    match *free {
        FreeRow::Move(p) | FreeRow::Line(p) => {
            let (x, y) = at(forms, p)?;
            Ok(row(ix, Some(if matches!(free, FreeRow::Move(_)) { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", y)]))
        }
        FreeRow::Quad { c, to } => {
            let (x, y) = share(forms, to)?;
            let (a, bb) = share(forms, c)?;
            Ok(row(ix, Some("RelQuadBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb)]))
        }
        FreeRow::Cubic { c1, c2, to } => {
            let (x, y) = share(forms, to)?;
            let (a, bb) = share(forms, c1)?;
            let (c, d) = share(forms, c2)?;
            Ok(row(ix, Some("RelCubBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
        FreeRow::Arc { to, via, angle, ratio } => {
            let (x, y) = at(forms, to)?;
            let (a, bb) = at(forms, via)?;
            let kept = if angle == 0.0 { plain(0.0) } else { kit::angle(angle) };
            let (c, d) = match ratio {
                Ratio::Constant(d) => (kept, plain(d)),
                Ratio::Sides(xs, ys, d) => {
                    let (xs, ys) = (kit::round9(xs), kit::round9(ys));
                    if xs > 0.0 && ys > 0.0 {
                        let source = format!("(Width*{})/(Height*{})", kit::value(xs).text(), kit::value(ys).text());
                        (kept, forms.formula(&source, (b.w * xs) / (b.h * ys), None)?)
                    } else {
                        (kept, plain(d))
                    }
                }
                Ratio::Tilted { aspect, cross, major, ratio } => tilted(forms, (aspect, cross, major), b)?.unwrap_or_else(|| (kept, plain(ratio))),
            };
            Ok(row(ix, Some("EllipticalArcTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
        FreeRow::Ellipse { centre, a, b: top } => {
            let (x, y) = at(forms, centre)?;
            let (ax, ay) = at(forms, a)?;
            let (cx, cy) = at(forms, top)?;
            Ok(row(ix, Some("Ellipse"), vec![("X", x), ("Y", y), ("A", ax), ("B", ay), ("C", cx), ("D", cy)]))
        }
    }
}

/// The `Geometry` sections of `paths`, `IX` from 0, each with its flags (written only when 1, as the `.odg` reader writes them) and its rows from 1.
pub(super) fn sections(forms: &mut Forms<'_>, paths: &[Path], b: Box2, marks: Marks) -> Result<Vec<Arc<Section>>, DrawioError> {
    let mut out = Vec::with_capacity(paths.len());
    for (n, path) in paths.iter().enumerate() {
        let mut section = Section::new("Geometry", Some(u32::try_from(n).unwrap_or(u32::MAX)));
        for (flag, on) in [("NoFill", marks.no_fill || !path.fill), ("NoLine", marks.no_line || !path.line), ("NoShow", marks.hidden)] {
            if on {
                put(&mut section.cells, flag, plain(1.0));
            }
        }
        for (i, seg) in path.segs.iter().enumerate() {
            section.rows.push(seg_row(forms, u32::try_from(i + 1).unwrap_or(u32::MAX), seg, b)?);
        }
        if let Some(free) = &path.free {
            let scale = scale_of(free.scale, b);
            for (i, drawn) in free.rows.iter().enumerate() {
                section.rows.push(free_row(forms, u32::try_from(i + 1).unwrap_or(u32::MAX), drawn, &scale, b)?);
            }
        }
        out.push(Arc::new(section));
    }
    Ok(out)
}

/// The corner `Rounding` of a shape of `family` with `style`: for the box-shaped outlines a share of the shorter side as a formula, `MIN(Width,Height)*0.15`, or
/// half the `arcSize` in px as a length with `absoluteArcSize=1`; for the polygons half the `arcSize` in px, 10 by default. `None` for no rounding.
pub(super) fn rounding(forms: &mut Forms<'_>, family: Family, style: &Style, w: f64, h: f64) -> Result<Option<Cell>, DrawioError> {
    let Some(radius) = family.corners().and_then(|corners| style.corner(corners)) else { return Ok(None) };
    Ok(Some(match radius {
        Radius::Percent(p) => {
            let share = p / 100.0;
            forms.length(&format!("MIN(Width,Height)*{}", kit::value(share).text()), w.min(h) * share)?
        }
        Radius::Px(px) => kit::length(px / 100.0),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_the_family_the_table_gives_it() {
        assert_eq!(Family::of(None), Family::Box);
        assert_eq!(Family::of(Some("label")), Family::Box);
        assert_eq!(Family::of(Some("hexagon")), Family::Hexagon);
        assert_eq!(Family::of(Some("datastore")), Family::Cylinder);
        assert_eq!(Family::of(Some("mxgraph.aws4.resourceIcon")), Family::Stand);
        assert_eq!(Family::of(Some("stencil(AAAA)")), Family::Stencil);
        assert_eq!(Family::of(Some("stencil(")), Family::Stand, "no payload and no bracket is no stencil");
        assert_eq!(Family::of(Some("Hexagon")), Family::Stand, "case counts");
    }

    #[test]
    fn a_quarter_turn_maps_the_corners_of_the_box_where_the_page_turns_them() {
        // Clockwise on the page: the top-left corner goes to the top-right.
        assert_eq!(orient((0.0, 0.0), Direction::South, (false, false)), (1.0, 0.0));
        assert_eq!(orient((1.0, 0.0), Direction::South, (false, false)), (1.0, 1.0));
        assert_eq!(orient((0.0, 0.0), Direction::West, (false, false)), (1.0, 1.0));
        assert_eq!(orient((0.0, 0.0), Direction::North, (false, false)), (0.0, 1.0));
        assert_eq!(orient((0.25, 0.75), Direction::East, (true, true)), (0.75, 0.25));
        // Four quarters are the identity.
        let mut p = (0.3, 0.8);
        for _ in 0..4 {
            p = orient(p, Direction::South, (false, false));
        }
        assert!((p.0 - 0.3).abs() < 1e-12 && (p.1 - 0.8).abs() < 1e-12);
    }
}
