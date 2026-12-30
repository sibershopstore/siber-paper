//! Pointer-based drag-to-reorder for page cards and document tabs.
//!
//! HTML5 drag events are not usable for in-window reordering on Windows:
//! the native file-drop target that lets the user open documents by
//! dropping them onto the window takes over the web view's drop handling,
//! so `dragstart`/`drop` never fire for elements inside the page. Pointer
//! events with pointer capture work the same on every platform and leave
//! native file dropping untouched.
//!
//! A card opts in with `data-page-drag="{scope}:{index}"`. The scope keeps
//! two card lists that are in the DOM at the same time (the organize grid
//! over the thumbnail drawer) from accepting each other's cards.
//!
//! The drop position is a slot between cards (`0..=len`): slot `n` means
//! "before the card currently at index `n`", and slot `len` means "after
//! the last card". Dropping on slot `source` or `source + 1` is a no-op.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// Movement in CSS pixels before a press becomes a drag, so plain clicks
/// (select, open page) and Shift+click range selection keep working.
const DRAG_THRESHOLD_PX: f32 = 6.0;
/// Distance from a scroll container edge that starts auto-scrolling.
const AUTO_SCROLL_EDGE_PX: f64 = 48.0;
const AUTO_SCROLL_STEP_PX: i32 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragAxis {
    /// Cards flow in rows; the slot is decided by the horizontal half.
    Grid,
    /// Cards stack vertically; the slot is decided by the vertical half.
    Vertical,
    /// Items sit in a single row. The pointer may leave the row or its last
    /// item, so the slot depends on the horizontal position alone.
    Row,
}

#[derive(Debug, Clone, Copy)]
struct DragInner {
    source: usize,
    pointer_id: i32,
    start_x: f32,
    start_y: f32,
    dx: f32,
    dy: f32,
    active: bool,
    slot: Option<usize>,
}

/// Shared drag state for one card list. Cheap to copy into closures.
#[derive(Clone, Copy)]
pub struct PageDrag {
    scope: &'static str,
    axis: DragAxis,
    scroll_selector: &'static str,
    state: RwSignal<Option<DragInner>>,
    /// When the click ending a drag must be swallowed (ms timestamp, so a
    /// release outside the window cannot eat a later genuine click).
    suppress_click_at: StoredValue<Option<f64>>,
}

impl PageDrag {
    pub fn new(scope: &'static str, axis: DragAxis, scroll_selector: &'static str) -> Self {
        Self {
            scope,
            axis,
            scroll_selector,
            state: RwSignal::new(None),
            suppress_click_at: StoredValue::new(None),
        }
    }

    /// Index of the card being dragged, once the drag is actually moving.
    pub fn source(&self) -> Option<usize> {
        self.state.get().filter(|d| d.active).map(|d| d.source)
    }

    /// Slot the card would land in if released now.
    pub fn slot(&self) -> Option<usize> {
        self.state.get().filter(|d| d.active).and_then(|d| d.slot)
    }

    /// Pointer offset from the press point, for following the pointer.
    pub fn offset(&self) -> (f32, f32) {
        self.state
            .get()
            .filter(|d| d.active)
            .map(|d| (d.dx, d.dy))
            .unwrap_or((0.0, 0.0))
    }

    pub fn is_active(&self) -> bool {
        self.state.get().is_some_and(|d| d.active)
    }

    /// Whether `index` should show the drop line on its leading edge.
    pub fn drop_before(&self, index: usize) -> bool {
        match (self.source(), self.slot()) {
            (Some(source), Some(slot)) => slot == index && !is_noop_slot(source, slot),
            _ => false,
        }
    }

    /// Whether `index` (the last card) should show the drop line after it.
    pub fn drop_after_last(&self, index: usize, len: usize) -> bool {
        match (self.source(), self.slot()) {
            (Some(source), Some(slot)) => {
                index + 1 == len && slot == len && !is_noop_slot(source, slot)
            }
            _ => false,
        }
    }

    /// Cancel a pending or active drag (Escape). The click that follows
    /// the eventual pointer release is swallowed.
    pub fn cancel(&self) {
        if self.state.get_untracked().is_some() {
            self.suppress_click_at.set_value(Some(js_sys::Date::now()));
            self.state.set(None);
        }
    }

    /// Consume the "this click ended a drag" flag in a click handler.
    pub fn take_suppress_click(&self) -> bool {
        let Some(at) = self.suppress_click_at.get_value() else {
            return false;
        };
        self.suppress_click_at.set_value(None);
        js_sys::Date::now() - at < 1_000.0
    }

    pub fn pointer_down(&self, ev: &web_sys::PointerEvent, index: usize, enabled: bool) {
        // No click follows a drag whose element moved in the page on release, so
        // the flag may still be set. A new press starts a new click.
        self.suppress_click_at.set_value(None);
        if !enabled || ev.button() != 0 || self.state.get_untracked().is_some() {
            return;
        }
        // Modifier clicks are selection gestures, not drags.
        if ev.shift_key() || ev.ctrl_key() || ev.meta_key() {
            return;
        }
        // Presses on controls inside the card belong to those controls.
        if let Some(target) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            && target
                .closest("button, input, select, textarea, a, [data-no-drag]")
                .ok()
                .flatten()
                .is_some()
        {
            return;
        }
        if let Some(el) = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        {
            let _ = el.set_pointer_capture(ev.pointer_id());
        }
        self.state.set(Some(DragInner {
            source: index,
            pointer_id: ev.pointer_id(),
            start_x: ev.client_x() as f32,
            start_y: ev.client_y() as f32,
            dx: 0.0,
            dy: 0.0,
            active: false,
            slot: None,
        }));
    }

    pub fn pointer_move(&self, ev: &web_sys::PointerEvent) {
        let Some(mut drag) = self.state.get_untracked() else {
            return;
        };
        if drag.pointer_id != ev.pointer_id() {
            return;
        }
        let shown_dx = if drag.active { drag.dx } else { 0.0 };
        drag.dx = ev.client_x() as f32 - drag.start_x;
        drag.dy = ev.client_y() as f32 - drag.start_y;
        if !drag.active {
            if drag.dx.hypot(drag.dy) < DRAG_THRESHOLD_PX {
                self.state.set(Some(drag));
                return;
            }
            drag.active = true;
        }
        if self.axis == DragAxis::Row {
            drag.dx = self.keep_in_row(ev, drag.dx, shown_dx);
        }
        ev.prevent_default();
        let slot = match self.axis {
            DragAxis::Row => self.row_slot(ev, drag.source),
            DragAxis::Grid | DragAxis::Vertical => {
                self.hit_slot(ev.client_x() as f64, ev.client_y() as f64, drag.source)
            }
        };
        if let Some(slot) = slot {
            drag.slot = Some(slot);
        }
        self.auto_scroll(ev);
        self.state.set(Some(drag));
    }

    /// Finish the drag. Returns `(source, slot)` when the card was really
    /// dragged; the caller turns that into a reorder with [`target_index`].
    pub fn pointer_up(&self, ev: &web_sys::PointerEvent) -> Option<(usize, usize)> {
        let drag = self.state.get_untracked()?;
        if drag.pointer_id != ev.pointer_id() {
            return None;
        }
        self.state.set(None);
        if !drag.active {
            return None;
        }
        self.suppress_click_at.set_value(Some(js_sys::Date::now()));
        drag.slot.map(|slot| (drag.source, slot))
    }

    pub fn pointer_cancel(&self, ev: &web_sys::PointerEvent) {
        if self
            .state
            .get_untracked()
            .is_some_and(|d| d.pointer_id == ev.pointer_id())
        {
            self.state.set(None);
        }
    }

    /// Slot under the pointer, ignoring the dragged card itself (which
    /// follows the pointer and would otherwise always be on top).
    fn hit_slot(&self, x: f64, y: f64, source: usize) -> Option<usize> {
        let document = web_sys::window()?.document()?;
        let elements = document.elements_from_point(x as f32, y as f32);
        for i in 0..elements.length() {
            let Ok(el) = elements.get(i).dyn_into::<web_sys::Element>() else {
                continue;
            };
            let Some(card) = el.closest("[data-page-drag]").ok().flatten() else {
                continue;
            };
            let Some(attr) = card.get_attribute("data-page-drag") else {
                continue;
            };
            let Some((scope, index)) = parse_drag_attr(&attr) else {
                continue;
            };
            if scope != self.scope || index == source {
                continue;
            }
            let rect = card.get_bounding_client_rect();
            let before = match self.axis {
                DragAxis::Vertical => y < rect.top() + rect.height() / 2.0,
                DragAxis::Grid | DragAxis::Row => {
                    let center = rect.left() + rect.width() / 2.0;
                    if document_is_rtl(&document) {
                        x > center
                    } else {
                        x < center
                    }
                }
            };
            return Some(if before { index } else { index + 1 });
        }
        None
    }

    fn row_slot(&self, ev: &web_sys::PointerEvent, source: usize) -> Option<usize> {
        let container = self.scroll_container(ev)?;
        let mut centers = Vec::new();
        let mut next = container.first_element_child();
        while let Some(item) = next {
            next = item.next_element_sibling();
            let attr = item.get_attribute("data-page-drag");
            if let Some((scope, index)) = attr.as_deref().and_then(parse_drag_attr)
                && scope == self.scope
            {
                let rect = item.get_bounding_client_rect();
                centers.push((index, rect.left() + rect.width() / 2.0));
            }
        }
        let rtl = web_sys::window()?
            .document()
            .is_some_and(|d| document_is_rtl(&d));
        slot_in_row(&centers, source, ev.client_x() as f64, rtl)
    }

    /// Limit the offset so the dragged item stays inside its row: past the end it would
    /// be clipped, and would make the row scroll into empty space.
    fn keep_in_row(&self, ev: &web_sys::PointerEvent, dx: f32, shown_dx: f32) -> f32 {
        let item = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let (Some(item), Some(row)) = (item, self.scroll_container(ev)) else {
            return dx;
        };
        let (item, row) = (
            item.get_bounding_client_rect(),
            row.get_bounding_client_rect(),
        );
        let left = item.left() as f32 - shown_dx;
        let right = item.right() as f32 - shown_dx;
        dx.min(row.right() as f32 - right)
            .max(row.left() as f32 - left)
    }

    fn scroll_container(&self, ev: &web_sys::PointerEvent) -> Option<web_sys::Element> {
        ev.current_target()?
            .dyn_into::<web_sys::Element>()
            .ok()?
            .closest(self.scroll_selector)
            .ok()?
    }

    fn auto_scroll(&self, ev: &web_sys::PointerEvent) {
        let Some(container) = self.scroll_container(ev) else {
            return;
        };
        let rect = container.get_bounding_client_rect();
        if self.axis == DragAxis::Row {
            let x = ev.client_x() as f64;
            if x < rect.left() + AUTO_SCROLL_EDGE_PX {
                container.set_scroll_left(container.scroll_left() - AUTO_SCROLL_STEP_PX);
            } else if x > rect.right() - AUTO_SCROLL_EDGE_PX {
                container.set_scroll_left(container.scroll_left() + AUTO_SCROLL_STEP_PX);
            }
            return;
        }
        let y = ev.client_y() as f64;
        if y < rect.top() + AUTO_SCROLL_EDGE_PX {
            container.set_scroll_top(container.scroll_top() - AUTO_SCROLL_STEP_PX);
        } else if y > rect.bottom() - AUTO_SCROLL_EDGE_PX {
            container.set_scroll_top(container.scroll_top() + AUTO_SCROLL_STEP_PX);
        }
    }
}

fn document_is_rtl(document: &web_sys::Document) -> bool {
    document
        .document_element()
        .and_then(|el| el.get_attribute("dir"))
        .is_some_and(|dir| dir.eq_ignore_ascii_case("rtl"))
}

fn parse_drag_attr(attr: &str) -> Option<(&str, usize)> {
    let (scope, index) = attr.rsplit_once(':')?;
    Some((scope, index.parse().ok()?))
}

/// Slot for pointer position `x` among `(index, center)` items in one row,
/// ignoring the dragged item, which follows the pointer.
fn slot_in_row(centers: &[(usize, f64)], source: usize, x: f64, rtl: bool) -> Option<usize> {
    let mut last = None;
    for &(index, center) in centers.iter().filter(|(index, _)| *index != source) {
        if if rtl { x > center } else { x < center } {
            return Some(index);
        }
        last = Some(index + 1);
    }
    last
}

/// Dropping a card back onto its own position changes nothing.
pub fn is_noop_slot(source: usize, slot: usize) -> bool {
    slot == source || slot == source + 1
}

/// Final index for a card moved from `source` to `slot`, or `None` when
/// the move would not change the order.
pub fn target_index(source: usize, slot: usize, len: usize) -> Option<usize> {
    if source >= len || slot > len || is_noop_slot(source, slot) {
        return None;
    }
    Some(if slot > source { slot - 1 } else { slot })
}

/// Move the item at `source` so it lands at `slot`; returns its new index.
pub fn apply_slot_move<T>(list: &mut Vec<T>, source: usize, slot: usize) -> Option<usize> {
    let target = target_index(source, slot, list.len())?;
    let item = list.remove(source);
    list.insert(target, item);
    Some(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_moves_land_on_the_expected_index() {
        // Forward: card 0 dropped after card 2 (slot 3) ends at index 2.
        assert_eq!(target_index(0, 3, 5), Some(2));
        // Backward: card 3 dropped before card 1 (slot 1) ends at index 1.
        assert_eq!(target_index(3, 1, 5), Some(1));
        // To the very start and the very end.
        assert_eq!(target_index(4, 0, 5), Some(0));
        assert_eq!(target_index(0, 5, 5), Some(4));
        // Own position is a no-op either side of the card.
        assert_eq!(target_index(2, 2, 5), None);
        assert_eq!(target_index(2, 3, 5), None);
        // Out-of-range input is rejected.
        assert_eq!(target_index(5, 0, 5), None);
        assert_eq!(target_index(0, 6, 5), None);
    }

    #[test]
    fn apply_slot_move_reorders_once() {
        let mut list = vec!["a", "b", "c", "d"];
        assert_eq!(apply_slot_move(&mut list, 0, 3), Some(2));
        assert_eq!(list, vec!["b", "c", "a", "d"]);
        assert_eq!(apply_slot_move(&mut list, 3, 0), Some(0));
        assert_eq!(list, vec!["d", "b", "c", "a"]);
        assert_eq!(apply_slot_move(&mut list, 1, 2), None);
        assert_eq!(list, vec!["d", "b", "c", "a"]);
    }

    #[test]
    fn row_slot_follows_the_horizontal_position() {
        let row = [(0, 50.0), (1, 150.0), (2, 250.0)];
        assert_eq!(slot_in_row(&row, 0, 149.0, false), Some(1));
        assert_eq!(slot_in_row(&row, 0, 151.0, false), Some(2));
        // Past either end of the row.
        assert_eq!(slot_in_row(&row, 0, 9_000.0, false), Some(3));
        assert_eq!(slot_in_row(&row, 2, -10.0, false), Some(0));
        // Right-to-left rows run the other way.
        let rtl = [(0, 250.0), (1, 150.0), (2, 50.0)];
        assert_eq!(slot_in_row(&rtl, 0, 100.0, true), Some(2));
        assert_eq!(slot_in_row(&rtl, 2, 9_000.0, true), Some(0));
        // A single tab has nowhere to go.
        assert_eq!(slot_in_row(&[(0, 50.0)], 0, 80.0, false), None);
    }

    #[test]
    fn drag_attr_parses_scope_and_index() {
        assert_eq!(parse_drag_attr("organize:12"), Some(("organize", 12)));
        assert_eq!(parse_drag_attr("thumb:0"), Some(("thumb", 0)));
        assert_eq!(parse_drag_attr("organize"), None);
        assert_eq!(parse_drag_attr("organize:x"), None);
    }
}
