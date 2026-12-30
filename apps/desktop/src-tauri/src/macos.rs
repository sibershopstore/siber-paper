//! Native macOS menu bar.
//!
//! Items that act on a document are forwarded to the UI as the keyboard shortcut they stand for,
//! so the menu, the keyboard and the buttons all run the same code.
//!
//! The menu is rebuilt whenever the UI language changes, so the native menu bar follows the
//! same locale as the app itself.

use serde::Serialize;
use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager};

struct Shortcut {
    id: &'static str,
    label: &'static str,
    ru_label: &'static str,
    accelerator: &'static str,
    key: &'static str,
    shift: bool,
}

const fn item(
    id: &'static str,
    label: &'static str,
    ru_label: &'static str,
    accelerator: &'static str,
    key: &'static str,
    shift: bool,
) -> Shortcut {
    Shortcut {
        id,
        label,
        ru_label,
        accelerator,
        key,
        shift,
    }
}

const OPEN: Shortcut = item("menu-open", "Open…", "Открыть…", "Cmd+O", "o", false);
const CLOSE: Shortcut = item(
    "menu-close",
    "Close Tab",
    "Закрыть вкладку",
    "Cmd+W",
    "w",
    false,
);
const SAVE: Shortcut = item("menu-save", "Save", "Сохранить", "Cmd+S", "s", false);
const SAVE_AS: Shortcut = item(
    "menu-save-as",
    "Save As…",
    "Сохранить как…",
    "Cmd+Shift+S",
    "s",
    true,
);
const PRINT: Shortcut = item("menu-print", "Print…", "Печать…", "Cmd+P", "p", false);
const UNDO: Shortcut = item("menu-undo", "Undo", "Отменить", "Cmd+Z", "z", false);
const REDO: Shortcut = item("menu-redo", "Redo", "Повторить", "Cmd+Shift+Z", "z", true);
const FIND: Shortcut = item("menu-find", "Find…", "Найти…", "Cmd+F", "f", false);
const PALETTE: Shortcut = item(
    "menu-palette",
    "Command Palette…",
    "Палитра команд…",
    "Cmd+K",
    "k",
    false,
);
const SETTINGS: Shortcut = item(
    "menu-settings",
    "Settings…",
    "Настройки…",
    "Cmd+,",
    ",",
    false,
);
const ZOOM_IN: Shortcut = item("menu-zoom-in", "Zoom In", "Увеличить", "Cmd+=", "=", false);
const ZOOM_OUT: Shortcut = item(
    "menu-zoom-out",
    "Zoom Out",
    "Уменьшить",
    "Cmd+-",
    "-",
    false,
);
const ACTUAL_SIZE: Shortcut = item(
    "menu-actual-size",
    "Actual Size",
    "Реальный размер",
    "Cmd+1",
    "1",
    false,
);
const FIT_WIDTH: Shortcut = item(
    "menu-fit-width",
    "Fit Width",
    "По ширине",
    "Cmd+2",
    "2",
    false,
);
const FIT_PAGE: Shortcut = item(
    "menu-fit-page",
    "Fit Page",
    "Страница целиком",
    "Cmd+0",
    "0",
    false,
);
const SHORTCUTS: [&Shortcut; 15] = [
    &OPEN,
    &CLOSE,
    &SAVE,
    &SAVE_AS,
    &PRINT,
    &UNDO,
    &REDO,
    &FIND,
    &PALETTE,
    &SETTINGS,
    &ZOOM_IN,
    &ZOOM_OUT,
    &ACTUAL_SIZE,
    &FIT_WIDTH,
    &FIT_PAGE,
];

const QUIT_ID: &str = "menu-quit";

/// A menu entry that runs a UI command by name, for actions that have no shortcut in the UI.
struct Command {
    id: &'static str,
    label: &'static str,
    ru_label: &'static str,
    command: &'static str,
}

const fn command(
    id: &'static str,
    label: &'static str,
    ru_label: &'static str,
    command: &'static str,
) -> Command {
    Command {
        id,
        label,
        ru_label,
        command,
    }
}

const APP_COMMANDS: [Command; 2] = [
    command(
        "cmd-updates",
        "Check for Updates…",
        "Проверить обновления…",
        "check_updates",
    ),
    command(
        "cmd-default-app",
        "Set as Default PDF App…",
        "Сделать приложением для PDF…",
        "default_app",
    ),
];
const FILE_COMMANDS: [Command; 4] = [
    command("cmd-combine", "Combine PDFs…", "Объединить PDF…", "combine"),
    command(
        "cmd-images",
        "New from Images…",
        "Создать из изображений…",
        "images_to_pdf",
    ),
    command(
        "cmd-scan",
        "New from Scanner…",
        "Создать со сканера…",
        "scan_to_pdf",
    ),
    command("cmd-sample", "New Sample PDF", "Новый пример PDF", "sample"),
];
const VIEW_COMMANDS: [Command; 4] = [
    command("cmd-home", "Home", "Главная", "home"),
    command("cmd-all-tools", "All Tools", "Все инструменты", "all_tools"),
    command(
        "cmd-spaces",
        "Work Across Files",
        "Работа с несколькими файлами",
        "spaces",
    ),
    command(
        "cmd-theme",
        "Toggle Light/Dark Theme",
        "Светлая/тёмная тема",
        "theme",
    ),
];
const TOOL_COMMANDS: [Command; 10] = [
    command(
        "cmd-edit",
        "Edit Text and Images",
        "Редактировать текст и изображения",
        "edit",
    ),
    command(
        "cmd-comment",
        "Add Comment",
        "Добавить комментарий",
        "comment",
    ),
    command(
        "cmd-highlight",
        "Highlight",
        "Выделить маркером",
        "highlight",
    ),
    command("cmd-sign", "Fill & Sign", "Заполнить и подписать", "sign"),
    command(
        "cmd-organize",
        "Organize Pages",
        "Упорядочить страницы",
        "organize",
    ),
    command("cmd-compress", "Compress", "Сжать", "compress"),
    command(
        "cmd-ocr",
        "Recognize Text (OCR)",
        "Распознать текст (OCR)",
        "ocr",
    ),
    command("cmd-compare", "Compare…", "Сравнить…", "compare"),
    command(
        "cmd-protect",
        "Protect with Password",
        "Защитить паролем",
        "protect",
    ),
    command("cmd-redact", "Redact", "Скрыть данные", "redact"),
];
const HELP_COMMANDS: [Command; 1] = [command(
    "cmd-shortcuts",
    "Keyboard Shortcuts",
    "Горячие клавиши",
    "shortcuts",
)];

fn commands() -> impl Iterator<Item = &'static Command> {
    APP_COMMANDS
        .iter()
        .chain(&FILE_COMMANDS)
        .chain(&VIEW_COMMANDS)
        .chain(&TOOL_COMMANDS)
        .chain(&HELP_COMMANDS)
}

/// Language the native menu is rendered in. Anything but Russian falls back to English.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuLang {
    En,
    Ru,
}

impl MenuLang {
    pub fn from_code(code: &str) -> Self {
        match code
            .split(['-', '_'])
            .next()
            .unwrap_or("en")
            .to_ascii_lowercase()
            .as_str()
        {
            "ru" => MenuLang::Ru,
            _ => MenuLang::En,
        }
    }

    fn pick(self, en: &'static str, ru: &'static str) -> &'static str {
        match self {
            MenuLang::En => en,
            MenuLang::Ru => ru,
        }
    }
}

#[derive(Clone, Serialize)]
struct MenuShortcut {
    key: &'static str,
    shift: bool,
}

/// Native window title per language.
pub fn window_title(lang: MenuLang) -> String {
    match lang {
        MenuLang::En => "Siber Paper — Private Offline PDF Editor".to_string(),
        MenuLang::Ru => "Siber Paper — Офлайн PDF-студия".to_string(),
    }
}

pub fn install_menu(app: &AppHandle) -> tauri::Result<()> {
    install_menu_lang(app, MenuLang::En)?;
    // Register the menu event listener once so rebuilding the menu on locale
    // changes never stacks duplicate handlers.
    app.on_menu_event(|app, event| {
        if event.id() == QUIT_ID {
            crate::request_quit(app);
            return;
        }
        let shortcut = SHORTCUTS.iter().find(|s| event.id() == s.id);
        let command = commands().find(|c| event.id() == c.id);
        if shortcut.is_none() && command.is_none() {
            return;
        }
        let hidden = app
            .get_webview_window("main")
            .is_some_and(|w| !w.is_visible().unwrap_or(true));
        if hidden {
            crate::show_main_window(app);
        }
        if let Some(shortcut) = shortcut {
            let _ = app.emit(
                "menu-shortcut",
                MenuShortcut {
                    key: shortcut.key,
                    shift: shortcut.shift,
                },
            );
        }
        if let Some(command) = command {
            let _ = app.emit("menu-command", command.command);
        }
    });
    Ok(())
}

/// Rebuild the native menu in the given language. Called on start and on every locale change.
pub fn install_menu_lang(app: &AppHandle, lang: MenuLang) -> tauri::Result<()> {
    let entry = |s: &Shortcut| {
        MenuItem::with_id(
            app,
            s.id,
            lang.pick(s.label, s.ru_label),
            true,
            Some(s.accelerator),
        )
    };
    let run = |c: &Command| {
        MenuItem::with_id(
            app,
            c.id,
            lang.pick(c.label, c.ru_label),
            true,
            None::<&str>,
        )
    };
    let separator = || PredefinedMenuItem::separator(app);
    let about = AboutMetadata {
        name: Some("Siber Paper".into()),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        ..Default::default()
    };

    let (file_title, edit_title, view_title, tools_title, window_title_label, help_title) =
        match lang {
            MenuLang::En => ("File", "Edit", "View", "Tools", "Window", "Help"),
            MenuLang::Ru => ("Файл", "Правка", "Вид", "Инструменты", "Окно", "Справка"),
        };
    // The system Quit item would end the app without asking about unsaved edits.
    let quit = MenuItem::with_id(
        app,
        QUIT_ID,
        lang.pick("Quit Siber Paper", "Завершить Siber Paper"),
        true,
        Some("Cmd+Q"),
    )?;

    let app_menu = Submenu::with_items(
        app,
        "Siber Paper",
        true,
        &[
            &PredefinedMenuItem::about(app, None, Some(about))?,
            &run(&APP_COMMANDS[0])?,
            &separator()?,
            &entry(&SETTINGS)?,
            &run(&APP_COMMANDS[1])?,
            &separator()?,
            &PredefinedMenuItem::services(app, None)?,
            &separator()?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &separator()?,
            &quit,
        ],
    )?;
    let file_menu = Submenu::with_items(
        app,
        file_title,
        true,
        &[
            &entry(&OPEN)?,
            &run(&FILE_COMMANDS[0])?,
            &separator()?,
            &run(&FILE_COMMANDS[1])?,
            &run(&FILE_COMMANDS[2])?,
            &run(&FILE_COMMANDS[3])?,
            &separator()?,
            &entry(&CLOSE)?,
            &entry(&SAVE)?,
            &entry(&SAVE_AS)?,
            &separator()?,
            &entry(&PRINT)?,
        ],
    )?;
    let edit_menu = Submenu::with_items(
        app,
        edit_title,
        true,
        &[
            &entry(&UNDO)?,
            &entry(&REDO)?,
            &separator()?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
            &separator()?,
            &entry(&FIND)?,
        ],
    )?;
    let view_menu = Submenu::with_items(
        app,
        view_title,
        true,
        &[
            &run(&VIEW_COMMANDS[0])?,
            &run(&VIEW_COMMANDS[1])?,
            &run(&VIEW_COMMANDS[2])?,
            &entry(&PALETTE)?,
            &separator()?,
            &entry(&ZOOM_IN)?,
            &entry(&ZOOM_OUT)?,
            &entry(&ACTUAL_SIZE)?,
            &entry(&FIT_WIDTH)?,
            &entry(&FIT_PAGE)?,
            &separator()?,
            &run(&VIEW_COMMANDS[3])?,
            &PredefinedMenuItem::fullscreen(app, None)?,
        ],
    )?;
    let tools_menu = Submenu::new(app, tools_title, true)?;
    for tool in &TOOL_COMMANDS {
        tools_menu.append(&run(tool)?)?;
    }
    let help_menu = Submenu::with_items(app, help_title, true, &[&run(&HELP_COMMANDS[0])?])?;
    let window_menu = Submenu::with_items(
        app,
        window_title_label,
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
        ],
    )?;
    app.set_menu(Menu::with_items(
        app,
        &[
            &app_menu,
            &file_menu,
            &edit_menu,
            &view_menu,
            &tools_menu,
            &window_menu,
            &help_menu,
        ],
    )?)?;
    Ok(())
}

/// Switch the native menu bar and the window title to the given UI language code.
pub fn apply_locale(app: &AppHandle, code: &str) {
    let lang = MenuLang::from_code(code);
    if install_menu_lang(app, lang).is_err() {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(&window_title(lang));
    }
}

#[cfg(test)]
mod tests {
    use super::{MenuLang, QUIT_ID, SHORTCUTS, commands, window_title};
    use std::collections::HashSet;

    #[test]
    fn menu_ids_are_unique() {
        let ids: Vec<&str> = SHORTCUTS
            .iter()
            .map(|s| s.id)
            .chain(commands().map(|c| c.id))
            .chain([QUIT_ID])
            .collect();
        assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len());
    }

    #[test]
    fn menu_lang_and_title_mapping() {
        assert_eq!(MenuLang::from_code("ru"), MenuLang::Ru);
        assert_eq!(MenuLang::from_code("ru-RU"), MenuLang::Ru);
        assert_eq!(MenuLang::from_code("RU_by"), MenuLang::Ru);
        assert_eq!(MenuLang::from_code("en"), MenuLang::En);
        assert_eq!(MenuLang::from_code("ar"), MenuLang::En);
        assert!(window_title(MenuLang::Ru).contains("Офлайн PDF-студия"));
        assert!(window_title(MenuLang::En).contains("Private Offline PDF Editor"));
    }
}
