use crate::{components, model::{Form, Node}};

pub type Rect = [i32; 4];
pub const GRID: i32 = 8;
pub const HANDLE: i32 = 4;

pub fn snap(v: i32, on: bool) -> i32 {
    if on { (v + GRID / 2).div_euclid(GRID) * GRID } else { v }
}

pub fn anchored(base: Rect, anchors: &[String], dw: i32, dh: i32) -> Rect {
    let has = |a: &str| anchors.iter().any(|x| x == a);
    let axis = |pos: i32, len: i32, near: bool, far: bool, d: i32| match (near, far) {
        (true, false) => (pos, len),
        (false, true) => (pos + d, len),
        (true, true) => (pos, (len + d).max(0)),
        (false, false) => (pos + d / 2, len),
    };
    let (x, w) = axis(base[0], base[2], has("left"), has("right"), dw);
    let (y, h) = axis(base[1], base[3], has("top"), has("bottom"), dh);
    [x, y, w, h]
}

pub const TAB_BAR: i32 = 26;

pub fn visual(n: &Node) -> bool {
    components::find(&n.kind).is_none_or(|d| d.visual)
}

fn prop_int(n: &Node, k: &str, d: i64) -> i64 {
    n.props.get(k).and_then(|v| v.as_i64()).unwrap_or(d)
}

pub fn client_size(form: &Form) -> (i32, i32) {
    let v = form.node(&form.root).and_then(|n| n.props.get("clientSizeDip"));
    let at = |i: usize, d| v.and_then(|v| v[i].as_i64()).map_or(d, |n| n as i32);
    (at(0, 624), at(1, 441))
}

pub fn layout_kind(n: &Node) -> &str {
    n.layout.as_ref().map_or("absolute", |l| &l.kind)
}

pub fn bounds(form: &Form) -> Vec<(String, Rect)> {
    let mut out = visual_bounds(form);
    let h = client_size(form).1;
    out.extend(form.nodes.iter().filter(|n| !visual(n)).enumerate().map(|(i, n)| (n.id.clone(), [8 + i as i32 * 40, h - 40, 32, 32])));
    out
}

fn visual_bounds(form: &Form) -> Vec<(String, Rect)> {
    let (w, h) = client_size(form);
    let mut out = vec![(form.root.clone(), [0, 0, w, h])];
    let mut i = 0;
    while i < out.len() {
        let (id, area) = out[i].clone();
        i += 1;
        let Some(n) = form.node(&id) else { continue };
        let kids: Vec<&Node> = n.children.iter().filter_map(|c| form.node(c)).filter(|c| visual(c)).collect();
        let kind = layout_kind(n);
        if n.kind == "wx.notebook" {
            let shown = prop_int(n, "selection", 0).clamp(0, kids.len().max(1) as i64 - 1) as usize;
            out.extend(kids.get(shown).map(|c| (c.id.clone(), [area[0] + 2, area[1] + TAB_BAR, area[2] - 4, area[3] - TAB_BAR - 2])));
        } else if n.kind == "wx.splitter" {
            let down = n.props.get("vertical").and_then(|v| v.as_bool()).unwrap_or(false);
            let span = if down { area[3] } else { area[2] };
            let sash = if kids.len() > 1 { (prop_int(n, "sash", 140) as i32).min(span - GRID) } else { span };
            for (i, c) in kids.iter().take(2).enumerate() {
                let (from, len) = if i == 0 { (0, sash) } else { (sash + 5, span - sash - 5) };
                out.push((c.id.clone(), if down { [area[0], area[1] + from, area[2], len] } else { [area[0] + from, area[1], len, area[3]] }));
            }
        } else if kind == "grid" {
            let cols = prop_int(n, "columns", 2).max(1) as usize;
            let (mut x, mut y, mut row) = (0, 0, 0);
            for (i, c) in kids.iter().enumerate() {
                let p = c.placement.clone().unwrap_or_default();
                let size = components::find(&c.kind).map_or((96, 32), |d| d.size);
                if i % cols == 0 {
                    (x, y, row) = (0, y + row, 0);
                }
                out.push((c.id.clone(), [area[0] + x + p.border, area[1] + y + p.border, size.0, size.1]));
                x += area[2] / cols as i32;
                row = row.max(size.1 + 2 * p.border);
            }
        } else if kind == "absolute" {
            out.extend(kids.iter().map(|c| {
                let b = c.placement.clone().unwrap_or_default().bounds_dip;
                (c.id.clone(), [area[0] + b[0], area[1] + b[1], b[2], b[3]])
            }));
        } else {
            let v = kind == "vbox";
            let items: Vec<_> = kids.iter().map(|c| {
                let p = c.placement.clone().unwrap_or_default();
                let size = components::find(&c.kind).map_or((96, 32), |d| d.size);
                (c.id.clone(), p, size)
            }).collect();
            let fixed: i32 = items.iter().map(|(_, p, s)| if v { s.1 } else { s.0 } * (p.proportion == 0) as i32 + 2 * p.border).sum();
            let total: i32 = items.iter().map(|(_, p, _)| p.proportion).sum();
            let spare = (if v { area[3] } else { area[2] } - fixed).max(0);
            let mut cursor = if v { area[1] } else { area[0] };
            for (id, p, s) in items {
                let major = if p.proportion > 0 { spare * p.proportion / total } else if v { s.1 } else { s.0 };
                let cross = if p.expand { (if v { area[2] } else { area[3] } - 2 * p.border).max(0) } else if v { s.0 } else { s.1 };
                cursor += p.border;
                out.push((id, if v { [area[0] + p.border, cursor, cross, major] } else { [cursor, area[1] + p.border, major, cross] }));
                cursor += major + p.border;
            }
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Handle(i8, i8),
    Node,
}

fn inside(r: Rect, x: i32, y: i32) -> bool {
    x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]
}

pub fn handles(r: Rect) -> impl Iterator<Item = ((i8, i8), (i32, i32))> {
    [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)].into_iter().map(move |(hx, hy): (i8, i8)| {
        ((hx, hy), (r[0] + r[2] * (hx as i32 + 1) / 2, r[1] + r[3] * (hy as i32 + 1) / 2))
    })
}

pub fn hit(form: &Form, selected: &[String], x: i32, y: i32) -> Option<(String, Hit)> {
    hit_in(form, &bounds(form), selected, x, y)
}

pub fn hit_in(form: &Form, all: &[(String, Rect)], selected: &[String], x: i32, y: i32) -> Option<(String, Hit)> {
    if let [one] = selected
        && let Some((_, r)) = all.iter().find(|(id, _)| id == one)
    {
        let root = *one == form.root;
        for ((hx, hy), (px, py)) in handles(*r) {
            if (x - px).abs() <= HANDLE && (y - py).abs() <= HANDLE && !(root && (hx < 0 || hy < 0)) {
                return Some((one.clone(), Hit::Handle(hx, hy)));
            }
        }
    }
    let mut current = form.root.clone();
    if !inside(all[0].1, x, y) {
        return None;
    }
    loop {
        let next = form.node(&current)?.children.iter().rev().find(|c| all.iter().any(|(id, r)| id == *c && inside(*r, x, y)));
        match next {
            Some(c) => current = c.clone(),
            None => return Some((current, Hit::Node)),
        }
    }
}

pub fn resized(r: Rect, (hx, hy): (i8, i8), dx: i32, dy: i32, snapping: bool) -> Rect {
    let [mut x, mut y, mut w, mut h] = r;
    if hx > 0 {
        w = snap(x + w + dx, snapping) - x;
    }
    if hy > 0 {
        h = snap(y + h + dy, snapping) - y;
    }
    if hx < 0 {
        let nx = snap(x + dx, snapping).min(x + w - GRID);
        w += x - nx;
        x = nx;
    }
    if hy < 0 {
        let ny = snap(y + dy, snapping).min(y + h - GRID);
        h += y - ny;
        y = ny;
    }
    [x, y, w.max(GRID), h.max(GRID)]
}

pub fn marquee(form: &Form, all: &[(String, Rect)], a: (i32, i32), b: (i32, i32)) -> Vec<String> {
    let m = [a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs(), (a.1 - b.1).abs()];
    let kids = form.node(&form.root).map(|n| n.children.clone()).unwrap_or_default();
    all.iter().filter(|(id, r)| kids.contains(id) && r[0] < m[0] + m[2] && r[0] + r[2] > m[0] && r[1] < m[1] + m[3] && r[1] + r[3] > m[1]).map(|(id, _)| id.clone()).collect()
}
