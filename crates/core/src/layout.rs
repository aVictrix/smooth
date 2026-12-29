//! Where the islands go: side by side, the whole row in the middle of the screen.

use crate::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    let mut x = ((width - total) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

/// Islands where somebody put them: each has its middle, as a part of the width. They give way only as far as it takes to
/// keep `gap` between them. One without a place stands next to its neighbour.
pub fn spread<K: Copy>(items: &[(Item<K>, Option<f32>)], width: f32, gap: f32) -> Vec<Placed<K>> {
    let left = |i: &Item<K>, middle: f32| middle * width - i.w / 2.0;
    let mut out: Vec<Placed<K>> = Vec::with_capacity(items.len());
    for (i, middle) in items {
        let x = match (middle, out.last()) {
            (Some(m), _) => left(i, *m),
            (None, Some(p)) => p.x + p.w + gap,
            (None, None) => items.iter().find_map(|(n, m)| Some(left(n, (*m)?) - gap - i.w)).unwrap_or(0.0),
        };
        out.push(Placed { kind: i.kind, x: x.round(), w: i.w });
    }
    out.sort_by(|a, b| (a.x + a.w / 2.0).total_cmp(&(b.x + b.w / 2.0)));
    let mut free = gap;
    for p in &mut out {
        p.x = p.x.max(free);
        free = p.x + p.w + gap;
    }
    let mut free = width - gap;
    for p in out.iter_mut().rev() {
        p.x = p.x.min(free - p.w);
        free = p.x - gap;
    }
    out
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Who no longer fits is left out.
/// `loose`: the others stand where they were put, and move only when they are in the way.
#[allow(clippy::too_many_arguments)]
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32, loose: bool) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, last) = (row[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let mut out = vec![new];
    let mut x = new.x;
    for p in row[..at].iter().rev() {
        x -= gap + p.w;
        if loose {
            x = x.min(p.x);
        }
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
    }
    let mut x = new.x + new.w + gap;
    for p in &row[at + 1..] {
        if loose {
            x = x.max(p.x);
        }
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    out
}

/// One end of an island is pulled to `to`, the other stays. Neighbours make way as long as there is room for all of them,
/// and it does not get smaller than `least`.
#[allow(clippy::too_many_arguments)]
pub fn stretch<K: Copy + PartialEq>(row: &[Placed<K>], who: K, right: bool, to: f32, least: f32, width: f32, gap: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, beside) = (row[at], if right { &row[at + 1..] } else { &row[..at] });
    let taken = beside.iter().map(|p| p.w + gap).sum::<f32>() + gap;
    let (want, most) = if right { (to - old.x, width - taken - old.x) } else { (old.x + old.w - to, old.x + old.w - taken) };
    let w = want.round().min(most.floor()).max(least);
    grow(row, who, w, if right { 0.0 } else { 1.0 }, width, gap, gap, true)
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way only once the pointer passes its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    let mut i = from;
    while i + 1 < centres.len() && x > centres[i + 1] {
        i += 1;
    }
    while i > 0 && x < centres[i - 1] {
        i -= 1;
    }
    i
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

/// Tight bounding box `(x, y, w, h)` covering `boxes`, clamped to `0..w` and `0..h`.
/// Empty input yields `(0, 0, 1, 1)` so an input window stays tiny and never spans the screen.
pub fn input_bounds(boxes: &[(i32, i32, i32, i32, i32)], w: i32, h: i32) -> (i32, i32, i32, i32) {
    let (mw, mh) = (w.max(0), h.max(0));
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(l, t, r, b, _) in boxes {
        let (l, t, r, b) = (l.clamp(0, mw), t.clamp(0, mh), r.clamp(0, mw), b.clamp(0, mh));
        if r > l && b > t {
            min_x = min_x.min(l);
            min_y = min_y.min(t);
            max_x = max_x.max(r);
            max_y = max_y.max(b);
        }
    }
    if min_x < max_x && min_y < max_y {
        (min_x, min_y, max_x - min_x, max_y - min_y)
    } else {
        (0, 0, 1, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn islands_stay_where_they_were_put() {
        let at = |p: &[Placed<char>]| p.iter().map(|p| (p.kind, p.x)).collect::<Vec<_>>();
        let (s, p, a) = (it('s', 200.0), it('p', 200.0), it('a', 300.0));
        // Sorted by place, whatever the order they come in.
        let r = spread(&[(s, Some(0.9)), (p, Some(0.5)), (a, Some(0.2))], 1200.0, 8.0);
        assert_eq!(at(&r), [('a', 90.0), ('p', 500.0), ('s', 980.0)]);
        // A panel that has room moves nobody; one that has not pushes only who is in the way.
        assert_eq!(at(&grow(&r, 'p', 300.0, 0.5, 1200.0, 8.0, 8.0, true)), [('a', 90.0), ('p', 450.0), ('s', 980.0)]);
        assert_eq!(at(&grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0, true)), [('a', 90.0), ('p', 400.0), ('s', 980.0)]);
        assert_eq!(at(&grow(&r, 'p', 480.0, 0.5, 1200.0, 8.0, 8.0, true)), [('a', 52.0), ('p', 360.0), ('s', 980.0)]);
        // On top of each other, off the screen, and without a place: apart, on the screen, beside the neighbour.
        for m in [[Some(0.5); 3], [Some(0.0); 3], [Some(1.0); 3], [None, Some(0.5), None], [None; 3]] {
            let r = spread(&[(s, m[0]), (p, m[1]), (a, m[2])], 1200.0, 8.0);
            assert!(r[0].x >= 8.0 && r[2].x + r[2].w <= 1192.0, "{r:?}");
            assert!(r.windows(2).all(|w| w[1].x >= w[0].x + w[0].w + 8.0), "{r:?}");
        }
        assert_eq!(at(&spread(&[(s, None), (p, Some(0.5)), (a, None)], 1200.0, 8.0)), [('s', 292.0), ('p', 500.0), ('a', 708.0)]);
    }
    #[test]
    fn an_end_can_be_pulled_and_the_other_stays() {
        let r = [Placed { kind: 'a', x: 100.0, w: 100.0 }, Placed { kind: 'b', x: 208.0, w: 100.0 }, Placed { kind: 'c', x: 400.0, w: 100.0 }];
        let pull = |right, to| stretch(&r, 'b', right, to, 100.0, 600.0, 8.0).iter().map(|p| (p.x, p.w)).collect::<Vec<_>>();
        assert_eq!(pull(true, 350.0), [(100.0, 100.0), (208.0, 142.0), (400.0, 100.0)]);
        assert_eq!(pull(true, 420.0), [(100.0, 100.0), (208.0, 212.0), (428.0, 100.0)]);
        assert_eq!(pull(false, 150.0), [(42.0, 100.0), (150.0, 158.0), (400.0, 100.0)]);
        // Never over the edge of the screen, and never smaller than what is in it.
        assert_eq!(pull(true, 9000.0), [(100.0, 100.0), (208.0, 276.0), (492.0, 100.0)]);
        assert_eq!(pull(false, -9000.0), [(8.0, 100.0), (116.0, 192.0), (400.0, 100.0)]);
        assert_eq!(pull(true, 0.0), pull(false, 9000.0));
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0, false);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0, false);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0, false);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
    #[test]
    fn input_bounds_tightly_wraps_active_regions() {
        assert_eq!(input_bounds(&[], 1920, 1080), (0, 0, 1, 1));
        assert_eq!(input_bounds(&[(500, 500, 500, 520, 0), (-50, -50, -10, -10, 0)], 1920, 1080), (0, 0, 1, 1));
        let bar_and_panel = [(400, 1020, 1520, 1080, 20), (760, 420, 1160, 1020, 24)];
        let b = input_bounds(&bar_and_panel, 1920, 1080);
        assert_eq!(b, (400, 420, 1120, 660));
        assert!(b.2 < 1920 && b.3 < 1080);
        assert_eq!(input_bounds(&[(-40, 1030, 2000, 1120, 18)], 1920, 1080), (0, 1030, 1920, 50));
    }
}
