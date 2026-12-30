use crate::i18n::use_i18n;
use crate::icons::*;
use crate::tool_registry::{ALL_TOOLS_CATEGORIES, ToolDef};
use leptos::prelude::*;

#[component]
pub fn AllToolsView(
    active_doc_name: Signal<Option<String>>,
    pinned_tools: ReadSignal<Vec<String>>,
    on_toggle_pin: Callback<String>,
    on_select_tool: Callback<String>,
    on_back: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let (query, set_query) = signal(String::new());
    let (active_category, set_active_category) = signal::<&'static str>("all");

    let total_count: usize = ALL_TOOLS_CATEGORIES.iter().map(|c| c.tools.len()).sum();

    let filtered_categories = Signal::derive(move || {
        let q = query.get().trim().to_ascii_lowercase();
        let cat_filter = active_category.get();

        ALL_TOOLS_CATEGORIES
            .iter()
            .filter(|cat| cat_filter == "all" || cat.id == cat_filter)
            .filter_map(|cat| {
                let cat_title = i18n.t(&format!("tools.cat.{}", cat.id), cat.title);
                let matched: Vec<(ToolDef, String, String)> = cat
                    .tools
                    .iter()
                    .copied()
                    .filter_map(|tool| {
                        let label = i18n.t(&format!("tools.{}.label", tool.id), tool.label);
                        let desc = i18n.t(&format!("tools.{}.desc", tool.id), tool.description);
                        let hit = q.is_empty()
                            || label.to_ascii_lowercase().contains(&q)
                            || desc.to_ascii_lowercase().contains(&q)
                            || cat_title.to_ascii_lowercase().contains(&q)
                            || tool.label.to_ascii_lowercase().contains(&q)
                            || tool.description.to_ascii_lowercase().contains(&q)
                            || tool.keywords.iter().any(|kw| kw.contains(q.as_str()));
                        hit.then_some((tool, label, desc))
                    })
                    .collect();
                if matched.is_empty() {
                    None
                } else {
                    Some((cat.id, cat_title, matched))
                }
            })
            .collect::<Vec<_>>()
    });

    let match_count = Signal::derive(move || {
        filtered_categories
            .get()
            .iter()
            .map(|(_, _, tools)| tools.len())
            .sum::<usize>()
    });

    view! {
        <div class="all-tools-page">
            <div class="all-tools-container">
                <header class="all-tools-header">
                    <div>
                        <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap">
                            <button
                                type="button"
                                class="btn btn-sm"
                                on:click=move |_| on_back.run(())
                                title=move || i18n.t("common.back", "Back")
                            >
                                {svg_icon(IC_ARROW_LEFT, 14, "currentColor")}
                                <span>{move || i18n.t("common.back", "Back")}</span>
                            </button>
                            <h1 class="all-tools-title">{move || i18n.t("nav.all_tools", "All tools")}</h1>
                            {move || {
                                active_doc_name.get().map(|doc| {
                                    view! {
                                        <span class="organize-badge accent" title=move || i18n.t("tools.active_doc_hint", "Tools will open directly on this PDF")>
                                            {svg_icon(IC_FILE, 12, "currentColor")}
                                            <span>{format!(" {doc}")}</span>
                                        </span>
                                    }
                                })
                            }}
                        </div>
                        <p class="all-tools-subtitle">
                            {move || i18n.tf("tools.subtitle", "{count} tools for editing, converting, organizing, and securing PDFs.", &[("count", &total_count.to_string())])}
                        </p>
                    </div>

                    <button
                        type="button"
                        class="rail-btn"
                        on:click=move |_| on_back.run(())
                        title=move || i18n.t("tools.close", "Close All Tools")
                        aria-label=move || i18n.t("tools.close", "Close All Tools")
                    >
                        {svg_icon(IC_X, 16, "currentColor")}
                    </button>
                </header>

                <div class="all-tools-controls">
                    <div class="all-tools-search">
                        {svg_icon(IC_SEARCH, 15, "currentColor")}
                        <input
                            type="text"
                            autofocus=true
                            prop:value=move || query.get()
                            on:input=move |ev| set_query.set(event_target_value(&ev))
                            placeholder=move || i18n.t("tools.search_placeholder", "Search tools (e.g. sign, merge, docx, redact, bates)…")
                        />
                        <Show when=move || !query.get().is_empty()>
                            <button
                                type="button"
                                class="all-tools-clear-btn"
                                on:click=move |_| set_query.set(String::new())
                                aria-label=move || i18n.t("tools.clear_search", "Clear search")
                            >
                                {svg_icon(IC_X, 14, "currentColor")}
                            </button>
                        </Show>
                    </div>

                    <div class="all-tools-pills" role="tablist" aria-label=move || i18n.t("tools.categories_aria", "Tool categories")>
                        <button
                            type="button"
                            role="tab"
                            aria-selected=move || if active_category.get() == "all" { "true" } else { "false" }
                            class=move || if active_category.get() == "all" { "all-tools-pill active" } else { "all-tools-pill" }
                            on:click=move |_| set_active_category.set("all")
                        >
                            {move || i18n.tf("tools.all_pill", "All ({count})", &[("count", &total_count.to_string())])}
                        </button>
                        {ALL_TOOLS_CATEGORIES
                            .iter()
                            .map(|cat| {
                                let cid = cat.id;
                                let title = cat.title;
                                let key = format!("tools.cat.{cid}");
                                view! {
                                    <button
                                        type="button"
                                        role="tab"
                                        aria-selected=move || if active_category.get() == cid { "true" } else { "false" }
                                        class=move || if active_category.get() == cid { "all-tools-pill active" } else { "all-tools-pill" }
                                        on:click=move |_| set_active_category.set(cid)
                                    >
                                        {move || i18n.t(&key, title)}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>

                <Show when=move || !query.get().trim().is_empty()>
                    <div style="font-size:12px;color:var(--text-muted)">
                        {move || {
                            let c = match_count.get().to_string();
                            let trimmed = query.get().trim().to_string();
                            i18n.tf("tools.showing_matches", "Showing {count} tool(s) matching “{query}”", &[("count", &c), ("query", &trimmed)])
                        }}
                    </div>
                </Show>

                {move || {
                    let cats = filtered_categories.get();
                    if cats.is_empty() {
                        let q_display = query.get();
                        view! {
                            <div class="all-tools-empty">
                                <div style="opacity:0.5">{svg_icon(IC_SEARCH, 26, "currentColor")}</div>
                                <strong style="color:var(--text);font-size:14px">
                                    {i18n.tf("tools.empty_title", "No tools match “{query}”", &[("query", &q_display)])}
                                </strong>
                                <p style="font-size:12.5px">
                                    {move || i18n.t("tools.empty_hint", "Try searching for “merge”, “sign”, “word”, “compress”, or “redact”.")}
                                </p>
                                <button
                                    type="button"
                                    class="btn btn-sm"
                                    on:click=move |_| {
                                        set_query.set(String::new());
                                        set_active_category.set("all");
                                    }
                                >
                                    {move || i18n.t("tools.reset_filters", "Reset filters")}
                                </button>
                            </div>
                        }
                        .into_any()
                    } else {
                        cats.into_iter()
                            .map(|(_cat_id, cat_title, tools)| {
                                let count = tools.len();
                                view! {
                                    <section class="all-tools-category">
                                        <div class="all-tools-category-header">
                                            <h2>{cat_title}</h2>
                                            <span class="all-tools-category-count">{count}</span>
                                        </div>
                                        <div class="all-tools-grid">
                                            {tools
                                                .into_iter()
                                                .map(|(tool, label, desc)| {
                                                    let tid = tool.id;
                                                    let tid_pin = tool.id;
                                                    view! {
                                                        <div class="all-tools-card-wrap">
                                                            <button
                                                                type="button"
                                                                class="all-tools-card"
                                                                on:click=move |_| on_select_tool.run(tid.to_string())
                                                            >
                                                                <div
                                                                    class="all-tools-card-icon"
                                                                    style=format!("color:{}", tool.color)
                                                                >
                                                                    {svg_icon(tool.icon, 19, "currentColor")}
                                                                </div>
                                                                <div class="all-tools-card-body">
                                                                    <span class="all-tools-card-title">{label}</span>
                                                                    <span class="all-tools-card-desc">{desc}</span>
                                                                </div>
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class=move || {
                                                                    if pinned_tools.with(|list| list.iter().any(|x| x == tid_pin)) {
                                                                        "tool-pin-btn pinned"
                                                                    } else {
                                                                        "tool-pin-btn"
                                                                    }
                                                                }
                                                                aria-pressed=move || {
                                                                    if pinned_tools.with(|list| list.iter().any(|x| x == tid_pin)) {
                                                                        "true"
                                                                    } else {
                                                                        "false"
                                                                    }
                                                                }
                                                                title=move || {
                                                                    if pinned_tools.with(|list| list.iter().any(|x| x == tid_pin)) {
                                                                        i18n.t("home.unpin_tool", "Unpin from Home")
                                                                    } else {
                                                                        i18n.t("home.pin_tool", "Pin to Home")
                                                                    }
                                                                }
                                                                aria-label=move || {
                                                                    if pinned_tools.with(|list| list.iter().any(|x| x == tid_pin)) {
                                                                        i18n.t("home.unpin_tool", "Unpin from Home")
                                                                    } else {
                                                                        i18n.t("home.pin_tool", "Pin to Home")
                                                                    }
                                                                }
                                                                on:click=move |ev| {
                                                                    ev.stop_propagation();
                                                                    on_toggle_pin.run(tid_pin.to_string());
                                                                }
                                                            >
                                                                {svg_icon(IC_PIN, 13, "currentColor")}
                                                            </button>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </section>
                                }
                            })
                            .collect_view()
                            .into_any()
                    }
                }}
            </div>
        </div>
    }
}
