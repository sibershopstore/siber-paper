use crate::components::insert_pages_dialog::parse_spec;
use crate::components::page_context_menu::{PageContextMenu, PageMenuItem, PageMenuState};
use crate::components::page_drag::{DragAxis, PageDrag, apply_slot_move};
use crate::i18n::use_i18n;
use crate::icons::*;
use crate::types::OrganizeGridItem;
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};

fn normalize_rotation(deg: i32) -> i32 {
    deg.rem_euclid(360)
}

/// Reverse the whole list; returns whether anything changed.
fn reverse_all<T>(list: &mut [T]) -> bool {
    if list.len() < 2 {
        return false;
    }
    list.reverse();
    true
}

/// Reverse only the selected items: their positions stay put and their
/// contents trade places. Returns whether anything changed.
fn reverse_selected<T: Clone>(list: &mut [T], selected: &[bool]) -> bool {
    let positions: Vec<usize> = selected
        .iter()
        .enumerate()
        .filter_map(|(idx, &sel)| (sel && idx < list.len()).then_some(idx))
        .collect();
    if positions.len() < 2 {
        return false;
    }
    let contents: Vec<T> = positions.iter().map(|&idx| list[idx].clone()).collect();
    for (slot, item) in positions.iter().zip(contents.into_iter().rev()) {
        list[*slot] = item;
    }
    true
}

/// Move the selected items, keeping their relative order, so the block
/// starts at `target_start` (0-based) in the final list. A target past
/// the last position the block can start at is clamped so the block ends
/// at the end of the list. Returns whether anything changed.
fn move_selected_to<T>(list: &mut Vec<T>, selected: &[bool], target_start: usize) -> bool {
    let count = selected.iter().filter(|&&sel| sel).count();
    if count == 0 || count >= list.len() {
        return false;
    }
    let start = target_start.min(list.len() - count);
    let mut block: Vec<T> = Vec::with_capacity(count);
    let mut rest: Vec<T> = Vec::with_capacity(list.len() - count);
    for (idx, item) in list.drain(..).enumerate() {
        if selected.get(idx).copied().unwrap_or(false) {
            block.push(item);
        } else {
            rest.push(item);
        }
    }
    let mut next = Vec::with_capacity(rest.len() + block.len());
    next.extend(rest.drain(..start));
    next.extend(block);
    next.extend(rest);
    let changed = {
        // The block already starting at `start` with nothing before it
        // moved means the order is unchanged; detect by positions.
        let first_selected = selected.iter().position(|&sel| sel).unwrap_or(0);
        first_selected != start
            || selected
                .iter()
                .skip(first_selected)
                .take(count)
                .any(|&sel| !sel)
    };
    *list = next;
    changed
}

#[component]
pub fn OrganizeGridView(
    pages: ReadSignal<Vec<OrganizeGridItem>>,
    thumbnails: ReadSignal<HashMap<u32, String>>,
    busy: ReadSignal<bool>,
    on_change_pages: Callback<Vec<OrganizeGridItem>>,
    on_insert_blank_after: Callback<u32>,
    on_insert_from_file_after: Callback<u32>,
    on_scan_page_after: Callback<u32>,
    on_extract_selected: Callback<Vec<u32>>,
    /// Open the print dialog preset to these source pages.
    on_print_pages: Callback<Vec<u32>>,
    /// Close the grid and open the document properties drawer.
    on_open_properties: Callback<()>,
    on_save: Callback<()>,
    on_close: Callback<()>,
    /// Mirrors whether a card drag is moving, so the parent can give
    /// Escape to the drag instead of closing the grid.
    drag_active: RwSignal<bool>,
    /// Bumped by the parent to cancel the current drag.
    drag_cancel: RwSignal<u32>,
    /// Mirrors whether the page context menu is open, so the parent can
    /// give Escape to the menu instead of closing the grid.
    menu_open: RwSignal<bool>,
    /// Bumped by the parent to close the context menu.
    menu_cancel: RwSignal<u32>,
) -> impl IntoView {
    let i18n = use_i18n();
    let (selected_ids, set_selected_ids) = signal::<HashSet<String>>(HashSet::new());
    let (last_clicked_index, set_last_clicked_index) = signal::<Option<usize>>(None);
    // Pointer-based card dragging; HTML5 drag never reaches the page on
    // Windows while native file dropping is enabled (see page_drag).
    let drag = PageDrag::new("organize", DragAxis::Grid, ".organize-scroll");
    let (card_size, set_card_size) = signal::<i32>(195);
    let menu = RwSignal::new(None::<PageMenuState>);
    let (move_to_input, set_move_to_input) = signal(String::new());
    let (select_range_input, set_select_range_input) = signal(String::new());
    let (toolbar_error, set_toolbar_error) = signal::<Option<String>>(None);

    // Prune selection if pages change externally
    Effect::new(move |_| {
        let valid: HashSet<String> = pages.get().into_iter().map(|p| p.id).collect();
        set_selected_ids.update(|prev| {
            prev.retain(|id| valid.contains(id));
        });
    });

    // Escape cancels a moving drag first; the parent owns that decision
    // (it also closes the grid), so here Escape only closes when idle.
    Effect::new(move |_| {
        drag_active.set(drag.is_active());
    });
    let mut last_cancel = drag_cancel.get_untracked();
    Effect::new(move |_| {
        let current = drag_cancel.get();
        if current != last_cancel {
            last_cancel = current;
            drag.cancel();
        }
    });
    Effect::new(move |_| {
        menu_open.set(menu.get().is_some());
    });
    let mut last_menu_cancel = menu_cancel.get_untracked();
    Effect::new(move |_| {
        let current = menu_cancel.get();
        if current != last_menu_cancel {
            last_menu_cancel = current;
            menu.set(None);
        }
    });
    let key_handle = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() != "Escape" {
            return;
        }
        // The context menu takes Escape first, then a moving drag (the
        // parent owns that decision), then the grid itself closes.
        if menu.get_untracked().is_some() {
            ev.prevent_default();
            menu.set(None);
        } else if !drag.is_active() {
            ev.prevent_default();
            on_close.run(());
        }
    });
    on_cleanup(move || key_handle.remove());

    let selected_count = Signal::derive(move || selected_ids.get().len());

    let can_delete_selected = Signal::derive(move || {
        let sel = selected_count.get();
        let total = pages.get().len();
        sel > 0 && total > sel
    });

    let handle_card_click = move |index: usize, id: String, shift_key: bool, _toggle_key: bool| {
        let list = pages.get_untracked();
        if shift_key && let Some(anchor) = last_clicked_index.get_untracked() {
            let start = anchor.min(index);
            let end = anchor.max(index);
            set_selected_ids.update(|set| {
                for item in list.iter().take(end + 1).skip(start) {
                    set.insert(item.id.clone());
                }
            });
        } else {
            // Ctrl/Cmd+click toggles one card in or out of the
            // selection; a plain click toggles the same way, so both
            // share this branch and keep the anchor current.
            set_selected_ids.update(|set| {
                if !set.remove(&id) {
                    set.insert(id);
                }
            });
        }
        set_last_clicked_index.set(Some(index));
    };

    let select_all = move |_| {
        let all: HashSet<String> = pages.get_untracked().into_iter().map(|p| p.id).collect();
        set_selected_ids.set(all);
    };

    let clear_selection = move |_| {
        set_selected_ids.set(HashSet::new());
    };

    let select_parity = move |odd: bool| {
        let next: HashSet<String> = pages
            .get_untracked()
            .into_iter()
            .enumerate()
            .filter_map(|(idx, p)| {
                let page_num_1 = idx + 1;
                let matches = if odd {
                    page_num_1 % 2 == 1
                } else {
                    page_num_1 % 2 == 0
                };
                matches.then_some(p.id)
            })
            .collect();
        set_selected_ids.set(next);
    };

    let move_page = move |from_index: usize, to_index: usize| {
        let mut next = pages.get_untracked();
        if from_index == to_index || from_index >= next.len() || to_index >= next.len() {
            return;
        }
        let moved = next.remove(from_index);
        next.insert(to_index, moved);
        on_change_pages.run(next);
    };

    let drop_card = move |source: usize, slot: usize| {
        let mut next = pages.get_untracked();
        if let Some(target) = apply_slot_move(&mut next, source, slot) {
            set_last_clicked_index.set(Some(target));
            on_change_pages.run(next);
        }
    };

    let rotate_at = move |index: usize, delta: i32| {
        let mut next = pages.get_untracked();
        if let Some(item) = next.get_mut(index) {
            item.rotate_delta = normalize_rotation(item.rotate_delta + delta);
            on_change_pages.run(next);
        }
    };

    let rotate_selected = move |delta: i32| {
        let sel = selected_ids.get_untracked();
        if sel.is_empty() {
            return;
        }
        let next: Vec<OrganizeGridItem> = pages
            .get_untracked()
            .into_iter()
            .map(|mut p| {
                if sel.contains(&p.id) {
                    p.rotate_delta = normalize_rotation(p.rotate_delta + delta);
                }
                p
            })
            .collect();
        on_change_pages.run(next);
    };

    let duplicate_at = move |index: usize| {
        let mut next = pages.get_untracked();
        let Some(item) = next.get(index).cloned() else {
            return;
        };
        let stamp = js_sys::Date::now() as u64;
        let rand_part = (js_sys::Math::random() * 1_000_000.0) as u32;
        let copy = OrganizeGridItem {
            id: format!("{}-dup-{stamp}-{rand_part}", item.id),
            source_page: item.source_page,
            rotate_delta: item.rotate_delta,
        };
        next.insert(index + 1, copy);
        on_change_pages.run(next);
    };

    let duplicate_selected = move |_| {
        let sel = selected_ids.get_untracked();
        if sel.is_empty() {
            return;
        }
        let stamp = js_sys::Date::now() as u64;
        let current = pages.get_untracked();
        let mut next = Vec::with_capacity(current.len() + sel.len());
        for (idx, p) in current.into_iter().enumerate() {
            let should_dup = sel.contains(&p.id);
            let dup = should_dup.then(|| OrganizeGridItem {
                id: format!("{}-dup-{stamp}-{idx}", p.id),
                source_page: p.source_page,
                rotate_delta: p.rotate_delta,
            });
            next.push(p);
            if let Some(copy) = dup {
                next.push(copy);
            }
        }
        on_change_pages.run(next);
    };

    let delete_at = move |index: usize| {
        let mut next = pages.get_untracked();
        if next.len() <= 1 || index >= next.len() {
            return;
        }
        let removed = next.remove(index);
        set_selected_ids.update(|s| {
            s.remove(&removed.id);
        });
        on_change_pages.run(next);
    };

    let delete_selected = move |_| {
        let sel = selected_ids.get_untracked();
        if sel.is_empty() {
            return;
        }
        let remaining: Vec<OrganizeGridItem> = pages
            .get_untracked()
            .into_iter()
            .filter(|p| !sel.contains(&p.id))
            .collect();
        if remaining.is_empty() {
            return;
        }
        set_selected_ids.set(HashSet::new());
        on_change_pages.run(remaining);
    };

    let extract_selected_action = move |_| {
        let sel = selected_ids.get_untracked();
        if sel.is_empty() {
            return;
        }
        let source_pages: Vec<u32> = pages
            .get_untracked()
            .into_iter()
            .filter(|p| sel.contains(&p.id))
            .map(|p| p.source_page)
            .collect();
        if !source_pages.is_empty() {
            on_extract_selected.run(source_pages);
        }
    };

    let selected_flags = move |list: &[OrganizeGridItem]| -> Vec<bool> {
        let sel = selected_ids.get_untracked();
        list.iter().map(|p| sel.contains(&p.id)).collect()
    };

    let reverse_all_action = move |_| {
        let mut next = pages.get_untracked();
        if reverse_all(&mut next) {
            set_toolbar_error.set(None);
            on_change_pages.run(next);
        }
    };

    let reverse_selected_action = move |_| {
        let mut next = pages.get_untracked();
        let flags = selected_flags(&next);
        if reverse_selected(&mut next, &flags) {
            set_toolbar_error.set(None);
            on_change_pages.run(next);
        }
    };

    let move_selected_to_page = move |_| {
        let list = pages.get_untracked();
        let total = list.len();
        let page = move_to_input
            .get_untracked()
            .trim()
            .parse::<usize>()
            .ok()
            .filter(|p| (1..=total).contains(p));
        let Some(page) = page else {
            set_toolbar_error.set(Some(i18n.tf(
                "org.insert_error_dest_page",
                "Enter a page number between 1 and {total}.",
                &[("total", &total.to_string())],
            )));
            return;
        };
        let flags = selected_flags(&list);
        let mut next = list;
        if move_selected_to(&mut next, &flags, page - 1) {
            on_change_pages.run(next);
        }
        set_toolbar_error.set(None);
    };

    let select_range_action = move |_| {
        let list = pages.get_untracked();
        let total = list.len() as u32;
        match parse_spec(&select_range_input.get_untracked(), total) {
            Ok(page_numbers) => {
                let next: HashSet<String> = page_numbers
                    .iter()
                    .filter_map(|&n| list.get((n - 1) as usize).map(|p| p.id.clone()))
                    .collect();
                if let Some(&last) = page_numbers.last() {
                    set_last_clicked_index.set(Some((last - 1) as usize));
                }
                set_selected_ids.set(next);
                set_toolbar_error.set(None);
            }
            Err(_) => {
                set_toolbar_error.set(Some(i18n.tf(
                    "org.select_range_error",
                    "Enter pages like 1, 5-9, 12, within 1-{total}.",
                    &[("total", &total.to_string())],
                )));
            }
        }
    };

    // Right-click menu for one card. A card outside the selection becomes
    // the whole selection first; a selected card keeps the multi-selection
    // and the shared items act on all of it.
    let open_card_menu = move |index: usize, x: f64, y: f64| {
        let list = pages.get_untracked();
        let Some(item) = list.get(index) else {
            return;
        };
        let mut sel = selected_ids.get_untracked();
        if !sel.contains(&item.id) {
            sel = HashSet::from([item.id.clone()]);
            set_selected_ids.set(sel.clone());
            set_last_clicked_index.set(Some(index));
        }
        let total = list.len();
        let count = sel.len();
        let multi = count > 1;
        let is_busy = busy.get_untracked();
        let source_pages: Vec<u32> = list
            .iter()
            .filter(|p| sel.contains(&p.id))
            .map(|p| p.source_page)
            .collect();
        let first_selected = list
            .iter()
            .position(|p| sel.contains(&p.id))
            .unwrap_or(index);
        let last_selected = list
            .iter()
            .rposition(|p| sel.contains(&p.id))
            .unwrap_or(index);
        let idx = index as u32;
        let extract_pages = source_pages.clone();
        // A scattered selection touching an edge can still compact into
        // a block there, so only a contiguous block disables the move.
        let contiguous = last_selected - first_selected + 1 == count;

        let items = vec![
            PageMenuItem::new(
                i18n.t("org.menu_insert_blank_before", "Insert blank page before"),
                Callback::new(move |_| on_insert_blank_after.run(idx)),
            )
            .icon(IC_PLUS)
            .disabled(is_busy),
            PageMenuItem::new(
                i18n.t("org.menu_insert_blank_after", "Insert blank page after"),
                Callback::new(move |_| on_insert_blank_after.run(idx + 1)),
            )
            .icon(IC_PLUS)
            .disabled(is_busy),
            PageMenuItem::new(
                i18n.t(
                    "org.menu_insert_file_before",
                    "Insert pages from file before...",
                ),
                Callback::new(move |_| on_insert_from_file_after.run(idx)),
            )
            .icon(IC_FILE_PLUS)
            .disabled(is_busy),
            PageMenuItem::new(
                i18n.t(
                    "org.menu_insert_file_after",
                    "Insert pages from file after...",
                ),
                Callback::new(move |_| on_insert_from_file_after.run(idx + 1)),
            )
            .icon(IC_FILE_PLUS)
            .disabled(is_busy),
            PageMenuItem::new(
                i18n.t("org.menu_scan_before", "Scan page before"),
                Callback::new(move |_| on_scan_page_after.run(idx)),
            )
            .icon(IC_SCANNER)
            .disabled(is_busy),
            PageMenuItem::new(
                i18n.t("org.menu_scan_after", "Scan page after"),
                Callback::new(move |_| on_scan_page_after.run(idx + 1)),
            )
            .icon(IC_SCANNER)
            .disabled(is_busy),
            PageMenuItem::new(
                if multi {
                    i18n.t("org.delete_title", "Delete selected pages")
                } else {
                    i18n.t("org.del_page", "Delete page")
                },
                Callback::new(move |_| {
                    if multi {
                        delete_selected(());
                    } else {
                        delete_at(index);
                    }
                }),
            )
            .icon(IC_TRASH)
            .danger()
            .separator_before()
            .disabled(is_busy || count >= total),
            PageMenuItem::new(
                if multi {
                    i18n.t("org.extract", "Extract Selected")
                } else {
                    i18n.t("org.menu_extract_page", "Extract page...")
                },
                Callback::new(move |_| on_extract_selected.run(extract_pages.clone())),
            )
            .icon(IC_EXPORT)
            .disabled(is_busy),
            PageMenuItem::new(
                if multi {
                    i18n.t("org.duplicate_title", "Duplicate selected pages")
                } else {
                    i18n.t("org.dup_page", "Duplicate page")
                },
                Callback::new(move |_| {
                    if multi {
                        duplicate_selected(());
                    } else {
                        duplicate_at(index);
                    }
                }),
            )
            .icon(IC_COPY)
            .disabled(is_busy),
            PageMenuItem::new(
                i18n.t("org.rotate_left", "Rotate Left"),
                Callback::new(move |_| {
                    if multi {
                        rotate_selected(-90);
                    } else {
                        rotate_at(index, -90);
                    }
                }),
            )
            .icon(IC_ROTATE_CCW)
            .disabled(is_busy),
            PageMenuItem::new(
                i18n.t("org.rotate_right", "Rotate Right"),
                Callback::new(move |_| {
                    if multi {
                        rotate_selected(90);
                    } else {
                        rotate_at(index, 90);
                    }
                }),
            )
            .icon(IC_ROTATE_CW)
            .disabled(is_busy),
            PageMenuItem::new(
                if multi {
                    i18n.t("org.menu_move_selected_to_start", "Move selected to start")
                } else {
                    i18n.t("org.menu_move_to_start", "Move to start")
                },
                Callback::new(move |_| {
                    let mut next = pages.get_untracked();
                    let flags = selected_flags(&next);
                    if move_selected_to(&mut next, &flags, 0) {
                        on_change_pages.run(next);
                    }
                }),
            )
            .icon(IC_ARROW_LEFT)
            .disabled(is_busy || (contiguous && first_selected == 0)),
            PageMenuItem::new(
                if multi {
                    i18n.t("org.menu_move_selected_to_end", "Move selected to end")
                } else {
                    i18n.t("org.menu_move_to_end", "Move to end")
                },
                Callback::new(move |_| {
                    let mut next = pages.get_untracked();
                    let flags = selected_flags(&next);
                    let target = next.len();
                    if move_selected_to(&mut next, &flags, target) {
                        on_change_pages.run(next);
                    }
                }),
            )
            .icon(IC_ARROW_RIGHT)
            .disabled(is_busy || (contiguous && last_selected + 1 >= total)),
            PageMenuItem::new(
                if multi {
                    i18n.t("org.menu_print_selected", "Print selected pages...")
                } else {
                    i18n.t("org.menu_print_page", "Print page...")
                },
                Callback::new(move |_| on_print_pages.run(source_pages.clone())),
            )
            .icon(IC_PRINT)
            .separator_before(),
            PageMenuItem::new(
                i18n.t("org.menu_properties", "Document properties..."),
                Callback::new(move |_| on_open_properties.run(())),
            )
            .icon(IC_INFO),
        ];
        menu.set(Some(PageMenuState { x, y, items }));
    };

    view! {
        <div
            class="organize-overlay"
            role="dialog"
            aria-modal="true"
            aria-label=move || i18n.t("tools.organize.label", "Organize Pages Grid")
        >
            <header class="organize-topbar">
                <div class="organize-topbar-left">
                    {svg_icon(IC_GRID, 18, "var(--blue)")}
                    <h2>{move || i18n.t("org.title", "Organize Pages")}</h2>
                    <span class="organize-badge">
                        {move || {
                            let len = pages.get().len();
                            i18n.tf("org.page_count", "{count} page(s)", &[("count", &len.to_string())])
                        }}
                    </span>
                    <Show when=move || { selected_count.get() > 0 }>
                        <span class="organize-badge accent">
                            {move || i18n.tf("org.selected_count", "{count} selected", &[("count", &selected_count.get().to_string())])}
                        </span>
                    </Show>
                </div>

                <div style="display:flex;align-items:center;gap:8px">
                    <button
                        type="button"
                        class="btn btn-primary"
                        disabled=move || busy.get()
                        on:click=move |_| on_save.run(())
                    >
                        {svg_icon(IC_SAVE, 14, "currentColor")}
                        <span>{move || i18n.t("org.save", "Save Organized PDF")}</span>
                    </button>
                    <button
                        type="button"
                        class="btn"
                        disabled=move || busy.get()
                        on:click=move |_| on_close.run(())
                        title=move || i18n.t("org.close_title", "Close Organize Pages (Esc)")
                    >
                        {svg_icon(IC_X, 14, "currentColor")}
                        <span>{move || i18n.t("common.close", "Close")}</span>
                    </button>
                </div>
            </header>

            <div class="organize-toolbar">
                <div class="organize-toolbar-group">
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get()
                        on:click=move |ev| {
                            let all_selected = selected_count.get_untracked() == pages.get_untracked().len()
                                && !pages.get_untracked().is_empty();
                            if all_selected {
                                clear_selection(ev);
                            } else {
                                select_all(ev);
                            }
                        }
                    >
                        {move || {
                            let all_selected = selected_count.get() == pages.get().len() && !pages.get().is_empty();
                            if all_selected {
                                view! {
                                    {svg_icon(IC_X, 13, "currentColor")}
                                    <span>{move || i18n.t("org.clear", "Clear")}</span>
                                }.into_any()
                            } else {
                                view! {
                                    {svg_icon(IC_CHECK, 13, "currentColor")}
                                    <span>{move || i18n.t("org.select_all", "Select All")}</span>
                                }.into_any()
                            }
                        }}
                    </button>

                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get()
                        on:click=move |_| select_parity(true)
                    >
                        {move || i18n.t("org.odd", "Odd")}
                    </button>
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get()
                        on:click=move |_| select_parity(false)
                    >
                        {move || i18n.t("org.even", "Even")}
                    </button>

                    <div class="organize-divider" />

                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get() || selected_count.get() == 0
                        on:click=move |_| rotate_selected(-90)
                        title=move || i18n.t("org.rotate_left_title", "Rotate selected 90° counter-clockwise")
                    >
                        {svg_icon(IC_ROTATE_CCW, 13, "currentColor")}
                        <span>{move || i18n.t("org.rotate_left", "Rotate Left")}</span>
                    </button>
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get() || selected_count.get() == 0
                        on:click=move |_| rotate_selected(90)
                        title=move || i18n.t("org.rotate_right_title", "Rotate selected 90° clockwise")
                    >
                        {svg_icon(IC_ROTATE_CW, 13, "currentColor")}
                        <span>{move || i18n.t("org.rotate_right", "Rotate Right")}</span>
                    </button>
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get() || selected_count.get() == 0
                        on:click=move |_| duplicate_selected(())
                        title=move || i18n.t("org.duplicate_title", "Duplicate selected pages")
                    >
                        {svg_icon(IC_COPY, 13, "currentColor")}
                        <span>{move || i18n.t("org.duplicate", "Duplicate")}</span>
                    </button>
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get() || selected_count.get() == 0
                        on:click=extract_selected_action
                        title=move || i18n.t("org.extract_title", "Extract selected pages to a new PDF")
                    >
                        {svg_icon(IC_EXPORT, 13, "currentColor")}
                        <span>{move || i18n.t("org.extract", "Extract Selected")}</span>
                    </button>
                    <button
                        type="button"
                        class="btn btn-sm btn-square btn-danger"
                        disabled=move || busy.get() || !can_delete_selected.get()
                        on:click=move |_| delete_selected(())
                        title=move || {
                            if selected_count.get() > 0 && !can_delete_selected.get() {
                                i18n.t("org.keep_one", "At least 1 page must remain")
                            } else {
                                i18n.t("org.delete_title", "Delete selected pages")
                            }
                        }
                    >
                        {svg_icon(IC_TRASH, 13, "currentColor")}
                        <span>{move || i18n.t("common.delete", "Delete")}</span>
                    </button>

                    <div class="organize-divider" />

                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get()
                        on:click=move |_| {
                            let len = pages.get_untracked().len() as u32;
                            on_insert_blank_after.run(len);
                        }
                        title=move || i18n.t("org.add_blank_title", "Append a blank page at the end")
                    >
                        {svg_icon(IC_PLUS, 13, "currentColor")}
                        <span>{move || i18n.t("org.add_blank", "Add Blank Page")}</span>
                    </button>
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get()
                        on:click=move |_| {
                            let list = pages.get_untracked();
                            let sel = selected_ids.get_untracked();
                            let target_after = list
                                .iter()
                                .enumerate()
                                .filter(|(_, p)| sel.contains(&p.id))
                                .map(|(idx, _)| (idx + 1) as u32)
                                .next_back()
                                .unwrap_or(list.len() as u32);
                            on_insert_from_file_after.run(target_after);
                        }
                        title=move || i18n.t("org.insert_file_title", "Insert pages from PDF, Word (.docx), or image")
                    >
                        {svg_icon(IC_FILE_PLUS, 13, "currentColor")}
                        <span>{move || i18n.t("org.insert_file", "Insert from File")}</span>
                    </button>
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get()
                        on:click=move |_| {
                            let list = pages.get_untracked();
                            let sel = selected_ids.get_untracked();
                            let target_after = list
                                .iter()
                                .enumerate()
                                .filter(|(_, p)| sel.contains(&p.id))
                                .map(|(idx, _)| (idx + 1) as u32)
                                .next_back()
                                .unwrap_or(list.len() as u32);
                            on_scan_page_after.run(target_after);
                        }
                        title=move || i18n.t("org.scan_page_title", "Scan a page directly into this PDF")
                    >
                        {svg_icon(IC_SCANNER, 13, "currentColor")}
                        <span>{move || i18n.t("org.scan_page", "Scan Page")}</span>
                    </button>
                </div>

                <div class="organize-toolbar-group">
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get() || pages.get().len() < 2
                        on:click=reverse_all_action
                        title=move || i18n.t("org.reverse_all_title", "Reverse the order of all pages")
                    >
                        {svg_icon(IC_UNDO, 13, "currentColor")}
                        <span>{move || i18n.t("org.reverse_all", "Reverse All")}</span>
                    </button>
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get() || selected_count.get() < 2
                        on:click=reverse_selected_action
                        title=move || i18n.t(
                            "org.reverse_selected_title",
                            "Reverse the selected pages in place",
                        )
                    >
                        {svg_icon(IC_REDO, 13, "currentColor")}
                        <span>{move || i18n.t("org.reverse_selected", "Reverse Selected")}</span>
                    </button>

                    <div class="organize-divider" />

                    <label class="organize-inline-field">
                        <span>{move || i18n.t("org.move_to_label", "Move selected to page")}</span>
                        <input
                            class="input organize-inline-input"
                            type="number"
                            min="1"
                            prop:max=move || pages.get().len().max(1).to_string()
                            disabled=move || busy.get() || selected_count.get() == 0
                            prop:value=move || move_to_input.get()
                            aria-label=move || i18n.t(
                                "org.move_to_aria",
                                "Page number to move the selected pages to",
                            )
                            title=move || i18n.tf(
                                "org.move_to_title",
                                "Move the selected pages so they start at this page (1-{total})",
                                &[("total", &pages.get().len().to_string())],
                            )
                            on:input=move |ev| {
                                set_move_to_input.set(event_target_value(&ev));
                                set_toolbar_error.set(None);
                            }
                            on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                if ev.key() == "Enter" {
                                    move_selected_to_page(());
                                }
                            }
                        />
                    </label>
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get() || selected_count.get() == 0
                        on:click=move |_| move_selected_to_page(())
                    >
                        <span>{move || i18n.t("org.move_to_button", "Move")}</span>
                    </button>

                    <div class="organize-divider" />

                    <label class="organize-inline-field">
                        <span>{move || i18n.t("org.select_range_label", "Select pages")}</span>
                        <input
                            class="input organize-inline-input wide"
                            type="text"
                            dir="ltr"
                            disabled=move || busy.get()
                            prop:value=move || select_range_input.get()
                            placeholder=move || i18n.t("org.select_range_placeholder", "1, 5-9, 12")
                            aria-label=move || i18n.t("org.select_range_label", "Select pages")
                            title=move || i18n.t(
                                "org.select_range_title",
                                "Select pages by number, e.g. 1, 5-9, 12",
                            )
                            on:input=move |ev| {
                                set_select_range_input.set(event_target_value(&ev));
                                set_toolbar_error.set(None);
                            }
                            on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                if ev.key() == "Enter" {
                                    select_range_action(());
                                }
                            }
                        />
                    </label>
                    <button
                        type="button"
                        class="btn btn-sm btn-square"
                        disabled=move || busy.get()
                        on:click=move |_| select_range_action(())
                    >
                        <span>{move || i18n.t("org.select_range_button", "Select")}</span>
                    </button>
                </div>

                <div class="organize-toolbar-group" style="font-size:12px;color:var(--text-muted)">
                    <span>{move || i18n.t("org.drag_hint", "Drag cards to reorder · Shift+Click to multi-select")}</span>
                    <div class="organize-divider" />
                    <label
                        for="org-thumb-size"
                        style="display:inline-flex;align-items:center;gap:6px;cursor:pointer"
                    >
                        <span>{move || i18n.t("org.zoom", "Zoom")}</span>
                        <input
                            id="org-thumb-size"
                            type="range"
                            class="sig-slider"
                            min="140"
                            max="280"
                            step="10"
                            prop:value=move || card_size.get().to_string()
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                                    set_card_size.set(v);
                                }
                            }
                        />
                    </label>
                </div>
            </div>

            {move || toolbar_error.get().map(|text| view! {
                <p class="organize-toolbar-error" role="alert">{text}</p>
            })}

            <div class="organize-scroll">
                <div
                    class="organize-grid"
                    style=move || format!("--org-card-min:{}px", card_size.get())
                >
                    {move || {
                        let list = pages.get();
                        let total_len = list.len();
                        let sel_set = selected_ids.get();
                        let thumbs = thumbnails.get();
                        let cur_drag_source = drag.source();
                        let (drag_dx, drag_dy) = drag.offset();

                        list.into_iter()
                            .enumerate()
                            .map(|(index, item)| {
                                let is_selected = sel_set.contains(&item.id);
                                let is_dragging = cur_drag_source == Some(index);
                                let drop_before = drag.drop_before(index);
                                let drop_after = drag.drop_after_last(index, total_len);
                                let thumb = thumbs.get(&item.source_page).cloned();
                                let rot = normalize_rotation(item.rotate_delta);
                                let item_id_click = item.id.clone();

                                let mut card_class = String::from("organize-card");
                                if is_selected {
                                    card_class.push_str(" selected");
                                }
                                if is_dragging {
                                    card_class.push_str(" dragging");
                                }
                                if drop_before {
                                    card_class.push_str(" drop-before");
                                }
                                if drop_after {
                                    card_class.push_str(" drop-after");
                                }
                                let card_style = if is_dragging {
                                    format!(
                                        "transform:translate({drag_dx}px,{drag_dy}px) scale(0.98)"
                                    )
                                } else {
                                    String::new()
                                };

                                let page_num = index + 1;
                                let source_page = item.source_page;

                                view! {
                                    <div class="organize-slot">
                                        <div
                                            class=card_class
                                            style=card_style
                                            data-page-drag=format!("organize:{index}")
                                            on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                                                drag.pointer_down(&ev, index, !busy.get_untracked());
                                            }
                                            on:pointermove=move |ev: leptos::ev::PointerEvent| {
                                                drag.pointer_move(&ev);
                                            }
                                            on:pointerup=move |ev: leptos::ev::PointerEvent| {
                                                if let Some((source, slot)) = drag.pointer_up(&ev) {
                                                    drop_card(source, slot);
                                                }
                                            }
                                            on:pointercancel=move |ev: leptos::ev::PointerEvent| {
                                                drag.pointer_cancel(&ev);
                                            }
                                            on:click=move |ev| {
                                                if drag.take_suppress_click() {
                                                    return;
                                                }
                                                handle_card_click(
                                                    index,
                                                    item_id_click.clone(),
                                                    ev.shift_key(),
                                                    ev.ctrl_key() || ev.meta_key(),
                                                );
                                            }
                                            on:contextmenu=move |ev: leptos::ev::MouseEvent| {
                                                ev.prevent_default();
                                                ev.stop_propagation();
                                                open_card_menu(
                                                    index,
                                                    ev.client_x() as f64,
                                                    ev.client_y() as f64,
                                                );
                                            }
                                        >
                                            <div class="organize-thumb-wrap">
                                                <span class="organize-check" aria-hidden="true">
                                                    {svg_icon(IC_CHECK, 13, "currentColor")}
                                                </span>

                                                {(rot != 0).then(|| view! {
                                                    <span class="organize-rotate-pill">{format!("{rot}°")}</span>
                                                })}

                                                {match thumb {
                                                    Some(src) => {
                                                        let img_style = if rot != 0 {
                                                            format!("transform:rotate({rot}deg)")
                                                        } else {
                                                            String::new()
                                                        };
                                                        view! {
                                                            <img
                                                                draggable="false"
                                                                src=src
                                                                alt=i18n.tf("common.page_n_label", "Page {page}", &[("page", &page_num.to_string())])
                                                                style=img_style
                                                            />
                                                        }
                                                        .into_any()
                                                    }
                                                    None => view! {
                                                        <div class="organize-thumb-placeholder">
                                                            {svg_icon(IC_FILE, 26, "currentColor")}
                                                            <span>{move || i18n.tf("common.page_n_label", "Page {page}", &[("page", &source_page.to_string())])}</span>
                                                        </div>
                                                    }
                                                    .into_any(),
                                                }}
                                            </div>

                                            <div
                                                class="organize-card-actions"
                                                on:click=move |ev| ev.stop_propagation()
                                            >
                                                <button
                                                    type="button"
                                                    class="mini-btn"
                                                    disabled=move || busy.get() || index == 0
                                                    on:click=move |_| {
                                                        if index > 0 {
                                                            move_page(index, index - 1);
                                                        }
                                                    }
                                                    title=move || i18n.t("org.move_left", "Move left")
                                                    aria-label=move || i18n.tf("org.move_left_aria", "Move page {page} left", &[("page", &page_num.to_string())])
                                                >
                                                    {svg_icon(IC_ARROW_LEFT, 13, "currentColor")}
                                                </button>
                                                <button
                                                    type="button"
                                                    class="mini-btn"
                                                    disabled=move || { busy.get() || index + 1 >= total_len }
                                                    on:click=move |_| move_page(index, index + 1)
                                                    title=move || i18n.t("org.move_right", "Move right")
                                                    aria-label=move || i18n.tf("org.move_right_aria", "Move page {page} right", &[("page", &page_num.to_string())])
                                                >
                                                    {svg_icon(IC_ARROW_RIGHT, 13, "currentColor")}
                                                </button>
                                                <button
                                                    type="button"
                                                    class="mini-btn"
                                                    disabled=move || busy.get()
                                                    on:click=move |_| rotate_at(index, -90)
                                                    title=move || i18n.t("org.rot_ccw", "Rotate 90° CCW")
                                                    aria-label=move || i18n.tf("org.rot_ccw_aria", "Rotate page {page} left", &[("page", &page_num.to_string())])
                                                >
                                                    {svg_icon(IC_ROTATE_CCW, 13, "currentColor")}
                                                </button>
                                                <button
                                                    type="button"
                                                    class="mini-btn"
                                                    disabled=move || busy.get()
                                                    on:click=move |_| rotate_at(index, 90)
                                                    title=move || i18n.t("org.rot_cw", "Rotate 90° CW")
                                                    aria-label=move || i18n.tf("org.rot_cw_aria", "Rotate page {page} right", &[("page", &page_num.to_string())])
                                                >
                                                    {svg_icon(IC_ROTATE_CW, 13, "currentColor")}
                                                </button>
                                                <button
                                                    type="button"
                                                    class="mini-btn"
                                                    disabled=move || busy.get()
                                                    on:click=move |_| duplicate_at(index)
                                                    title=move || i18n.t("org.dup_page", "Duplicate page")
                                                    aria-label=move || i18n.tf("org.dup_page_aria", "Duplicate page {page}", &[("page", &page_num.to_string())])
                                                >
                                                    {svg_icon(IC_COPY, 13, "currentColor")}
                                                </button>
                                                <button
                                                    type="button"
                                                    class="mini-btn danger"
                                                    disabled=move || { busy.get() || total_len <= 1 }
                                                    on:click=move |_| delete_at(index)
                                                    title=move || i18n.t("org.del_page", "Delete page")
                                                    aria-label=move || i18n.tf("org.del_page_aria", "Delete page {page}", &[("page", &page_num.to_string())])
                                                >
                                                    {svg_icon(IC_TRASH, 13, "currentColor")}
                                                </button>
                                            </div>

                                            <div class="organize-card-footer">
                                                <span class="organize-page-num">{move || i18n.tf("common.page_n_label", "Page {page}", &[("page", &page_num.to_string())])}</span>
                                                {(source_page as usize != page_num).then(|| view! {
                                                    <span class="organize-page-origin">
                                                        {move || i18n.tf("org.orig_page", "orig. p.{page}", &[("page", &source_page.to_string())])}
                                                    </span>
                                                })}
                                            </div>
                                        </div>

                                        <button
                                            type="button"
                                            class="organize-insert-btn"
                                            disabled=move || busy.get()
                                            on:click=move |_| on_insert_blank_after.run(page_num as u32)
                                            title=move || i18n.tf("org.insert_after", "Insert blank page after page {page}", &[("page", &page_num.to_string())])
                                            aria-label=move || i18n.tf("org.insert_after", "Insert blank page after page {page}", &[("page", &page_num.to_string())])
                                        >
                                            {svg_icon(IC_PLUS, 13, "currentColor")}
                                        </button>
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </div>

            <PageContextMenu state=menu />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_all_flips_every_page() {
        let mut list = vec![1, 2, 3, 4];
        assert!(reverse_all(&mut list));
        assert_eq!(list, vec![4, 3, 2, 1]);
        let mut single = vec![1];
        assert!(!reverse_all(&mut single));
        assert_eq!(single, vec![1]);
    }

    #[test]
    fn reverse_selected_keeps_positions_and_unselected() {
        let mut list = vec!["a", "b", "c", "d", "e"];
        let selected = [true, false, true, false, true];
        assert!(reverse_selected(&mut list, &selected));
        assert_eq!(list, vec!["e", "b", "c", "d", "a"]);
        // Fewer than two selected changes nothing.
        assert!(!reverse_selected(
            &mut list,
            &[false, true, false, false, false]
        ));
        assert_eq!(list, vec!["e", "b", "c", "d", "a"]);
    }

    #[test]
    fn move_selected_to_settles_block_at_target() {
        // Scattered selection compacts into a block at the target page.
        let mut list = vec!["a", "b", "c", "d", "e", "f"];
        let selected = [true, false, false, true, false, false];
        assert!(move_selected_to(&mut list, &selected, 2));
        assert_eq!(list, vec!["b", "c", "a", "d", "e", "f"]);

        // To the very start and the very end.
        let mut list = vec!["a", "b", "c", "d"];
        assert!(move_selected_to(&mut list, &[false, false, true, true], 0));
        assert_eq!(list, vec!["c", "d", "a", "b"]);
        assert!(move_selected_to(&mut list, &[true, true, false, false], 3));
        assert_eq!(list, vec!["a", "b", "c", "d"]);
    }

    #[test]
    fn move_selected_to_clamps_and_detects_noop() {
        // Target past the last start position clamps so the block fits.
        let mut list = vec!["a", "b", "c", "d", "e"];
        assert!(move_selected_to(
            &mut list,
            &[true, true, false, false, false],
            4
        ));
        assert_eq!(list, vec!["c", "d", "e", "a", "b"]);

        // Already a contiguous block at the target: no change reported.
        let mut list = vec!["a", "b", "c", "d"];
        assert!(!move_selected_to(&mut list, &[false, true, true, false], 1));
        assert_eq!(list, vec!["a", "b", "c", "d"]);

        // Empty and full selections never move.
        assert!(!move_selected_to(&mut list, &[false; 4], 0));
        assert!(!move_selected_to(&mut list, &[true; 4], 0));
        assert_eq!(list, vec!["a", "b", "c", "d"]);
    }
}
