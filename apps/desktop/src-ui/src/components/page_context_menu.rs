//! Shared right-click menu for page cards (thumbnail drawer and organize
//! grid). The caller builds the item list for the card that was clicked —
//! labels are localized at open time and actions capture the page index or
//! selection — and this component only owns presentation: fixed position
//! clamped inside the window, closing on an outside press, on Escape, or
//! when an item is chosen.

use crate::icons::svg_icon;
use leptos::prelude::*;

/// Menu width in CSS pixels; kept in sync with `.page-context-menu`.
pub const MENU_WIDTH: f64 = 252.0;
/// Item height in CSS pixels; kept in sync with `.page-context-menu-item`.
const ITEM_HEIGHT: f64 = 30.0;
/// Separator height including its margins (`.page-context-menu-sep`).
const SEPARATOR_HEIGHT: f64 = 9.0;
/// Vertical padding of the menu container (top + bottom).
const MENU_PADDING_Y: f64 = 12.0;
/// Smallest distance kept between the menu and the window edge.
const EDGE_MARGIN: f64 = 8.0;

#[derive(Clone)]
pub struct PageMenuItem {
    pub label: String,
    pub icon: Option<&'static str>,
    pub danger: bool,
    pub disabled: bool,
    pub separator_before: bool,
    pub action: Callback<()>,
}

impl PageMenuItem {
    pub fn new(label: String, action: Callback<()>) -> Self {
        Self {
            label,
            icon: None,
            danger: false,
            disabled: false,
            separator_before: false,
            action,
        }
    }

    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn separator_before(mut self) -> Self {
        self.separator_before = true;
        self
    }
}

/// An open menu: pointer position plus the items built for that card.
#[derive(Clone)]
pub struct PageMenuState {
    pub x: f64,
    pub y: f64,
    pub items: Vec<PageMenuItem>,
}

fn menu_height(items: &[PageMenuItem]) -> f64 {
    MENU_PADDING_Y
        + items
            .iter()
            .map(|item| {
                ITEM_HEIGHT
                    + if item.separator_before {
                        SEPARATOR_HEIGHT
                    } else {
                        0.0
                    }
            })
            .sum::<f64>()
}

/// Clamp a menu's top-left corner so the whole menu stays inside the
/// window, keeping `EDGE_MARGIN` from every edge. A menu larger than the
/// window is pinned to the margin instead of going negative.
pub fn clamp_menu_position(
    x: f64,
    y: f64,
    menu_w: f64,
    menu_h: f64,
    viewport_w: f64,
    viewport_h: f64,
) -> (f64, f64) {
    let max_x = (viewport_w - menu_w - EDGE_MARGIN).max(EDGE_MARGIN);
    let max_y = (viewport_h - menu_h - EDGE_MARGIN).max(EDGE_MARGIN);
    (x.clamp(EDGE_MARGIN, max_x), y.clamp(EDGE_MARGIN, max_y))
}

#[component]
pub fn PageContextMenu(state: RwSignal<Option<PageMenuState>>) -> impl IntoView {
    // Escape closes the menu. Parents that also handle Escape check
    // whether a menu is open first, so one press closes only the menu.
    let key_handle = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" && state.get_untracked().is_some() {
            ev.prevent_default();
            state.set(None);
        }
    });
    on_cleanup(move || key_handle.remove());

    view! {
        <Show when=move || state.get().is_some()>
            {move || {
                let Some(menu) = state.get() else {
                    return ().into_any();
                };
                let (viewport_w, viewport_h) = web_sys::window()
                    .map(|win| {
                        (
                            win.inner_width()
                                .ok()
                                .and_then(|v| v.as_f64())
                                .unwrap_or(1024.0),
                            win.inner_height()
                                .ok()
                                .and_then(|v| v.as_f64())
                                .unwrap_or(768.0),
                        )
                    })
                    .unwrap_or((1024.0, 768.0));
                let (left, top) = clamp_menu_position(
                    menu.x,
                    menu.y,
                    MENU_WIDTH,
                    menu_height(&menu.items),
                    viewport_w,
                    viewport_h,
                );
                view! {
                    <div
                        class="page-context-menu-backdrop"
                        on:pointerdown=move |_| state.set(None)
                        on:contextmenu=move |ev: leptos::ev::MouseEvent| {
                            ev.prevent_default();
                            state.set(None);
                        }
                    >
                        <div
                            class="page-context-menu"
                            role="menu"
                            style=format!("left:{left}px;top:{top}px")
                            on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                                ev.stop_propagation();
                            }
                            on:contextmenu=move |ev: leptos::ev::MouseEvent| {
                                ev.prevent_default();
                                ev.stop_propagation();
                            }
                        >
                            {menu
                                .items
                                .into_iter()
                                .map(|item| {
                                    let action = item.action;
                                    let class = if item.danger {
                                        "page-context-menu-item danger"
                                    } else {
                                        "page-context-menu-item"
                                    };
                                    view! {
                                        {item.separator_before.then(|| view! {
                                            <div class="page-context-menu-sep" aria-hidden="true" />
                                        })}
                                        <button
                                            type="button"
                                            class=class
                                            role="menuitem"
                                            disabled=item.disabled
                                            on:click=move |_| {
                                                state.set(None);
                                                action.run(());
                                            }
                                        >
                                            {item.icon.map(|icon| svg_icon(icon, 14, "currentColor"))}
                                            <span>{item.label}</span>
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                }
                .into_any()
            }}
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_keeps_menu_inside_window() {
        // Comfortably inside: unchanged.
        assert_eq!(
            clamp_menu_position(100.0, 120.0, 252.0, 400.0, 1280.0, 800.0),
            (100.0, 120.0)
        );
        // Past the right and bottom edges: pulled back by the margin.
        assert_eq!(
            clamp_menu_position(1270.0, 790.0, 252.0, 400.0, 1280.0, 800.0),
            (1280.0 - 252.0 - 8.0, 800.0 - 400.0 - 8.0)
        );
        // Before the left and top edges: pinned to the margin.
        assert_eq!(
            clamp_menu_position(-50.0, 0.0, 252.0, 400.0, 1280.0, 800.0),
            (8.0, 8.0)
        );
    }

    #[test]
    fn clamp_pins_oversized_menu_to_margin() {
        // Menu taller/wider than the window never goes negative.
        assert_eq!(
            clamp_menu_position(300.0, 300.0, 252.0, 900.0, 240.0, 600.0),
            (8.0, 8.0)
        );
    }
}
