use std::sync::OnceLock;
use windows::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
}

static DETECTED_LANG: OnceLock<Lang> = OnceLock::new();

pub fn current_lang() -> Lang {
    *DETECTED_LANG.get_or_init(|| {
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        let primary = lang_id & 0x03FF;
        // LANG_SPANISH = 0x0A
        if primary == 0x0A {
            Lang::Es
        } else {
            Lang::En
        }
    })
}

#[derive(Debug, Clone, Copy)]
pub enum Msg {
    Title,
    AlreadyOpened,
    CreatedBy,
    LicensedUnder,
    About,
    OpenPreferencesFile,
    ClearHistory,
    OpenFileShortcutsFile,
    OpenWebShortcutsFile,
    Bye,
    Reference,
    ReferenceTitle,
    Close,
    ProblemAddingTrayIcon,
    TooManySuggestions,
    RemoveFromHistory,
    AddToHistory,
    CopyResultToClipboard,
    TextLowerCamelCase,
    TextUpperCamelCase,
    TextCapitalCase,
    TextLowerCase,
    TextUpperCase,
    TextLowerUnderscores,
    TextUpperUnderscores,
    TextCString,
    OpenFile,
    EditFile,
    OpenFileLocation,
    OpenCmdHere,
    OpenGitBashHere,
    PlayMediaFile,
    PlayMediaFolder,
    CopyPathToClipboard,
    CopyPathToClipboardAsCString,
    DisplayFileDetails,
    RemoveShortcut,
    AddShortcut,
    AddShortcutAs,
    UpdateShortcutAlias,
    NoShortcutsSuggestion,
    BrowseUrl,
    CopyUrlToClipboard,
    ExitHint,
    ExitTraySearch,
    Ok,
    Cancel,
    FileNotFound,
}

pub fn tr(msg: Msg) -> &'static str {
    match current_lang() {
        Lang::Es => tr_es(msg),
        Lang::En => tr_en(msg),
    }
}

pub fn tr1(msg: Msg, arg1: &str) -> String {
    tr(msg).replace("#1", arg1)
}

fn tr_en(msg: Msg) -> &'static str {
    match msg {
        Msg::Title => "TraySearch",
        Msg::AlreadyOpened => "Hi, TraySearch is already opened!",
        Msg::CreatedBy => "written by Ismael Aguilera.",
        Msg::LicensedUnder => "Software licensed under the Apache License, Version 2.0.",
        Msg::About => "About TraySearch...",
        Msg::OpenPreferencesFile => "Open preferences file...",
        Msg::ClearHistory => "Clear history",
        Msg::OpenFileShortcutsFile => "Open file shortcuts file...",
        Msg::OpenWebShortcutsFile => "Open web links file...",
        Msg::Bye => "Bye!",
        Msg::Reference => "Quick reference...",
        Msg::ReferenceTitle => "TraySearch Quick Reference",
        Msg::Close => "Close",
        Msg::ProblemAddingTrayIcon => "Application could not be added as tray icon.",
        Msg::TooManySuggestions => "Too many suggestions. Displaying first #1 suggestions.",
        Msg::RemoveFromHistory => "Remove from history\tDel",
        Msg::AddToHistory => "Add to history\tCtrl+C",
        Msg::CopyResultToClipboard => "Copy '#1' to clipboard",
        Msg::TextLowerCamelCase => "lowerCamelCase",
        Msg::TextUpperCamelCase => "UpperCamelCase",
        Msg::TextCapitalCase => "Capital case",
        Msg::TextLowerCase => "lower case",
        Msg::TextUpperCase => "UPPER CASE",
        Msg::TextLowerUnderscores => "lowercase_separated_by_underscore",
        Msg::TextUpperUnderscores => "UPPERCASE_SEPARATED_BY_UNDERSCORE",
        Msg::TextCString => "C String",
        Msg::OpenFile => "Open #1...\tEnter",
        Msg::EditFile => "Edit #1...\tShift+Enter",
        Msg::OpenFileLocation => "Open file location...\tCtrl+Enter",
        Msg::OpenCmdHere => "Open Command Window here...\tShift+Enter",
        Msg::OpenGitBashHere => "Open Git-Bash here...\tShift+Alt+Enter",
        Msg::PlayMediaFile => "Play media file...\tCtrl+Shift+Enter",
        Msg::PlayMediaFolder => "Play media folder...\tCtrl+Shift+Enter",
        Msg::CopyPathToClipboard => "Copy file path to clipboard",
        Msg::CopyPathToClipboardAsCString => "Copy file path to clipboard as C String",
        Msg::DisplayFileDetails => "Properties\tAlt+Enter",
        Msg::RemoveShortcut => "Remove shortcut",
        Msg::AddShortcut => "Add shortcut as #1",
        Msg::AddShortcutAs => "Add shortcut as...",
        Msg::UpdateShortcutAlias => "Update shortcut alias...",
        Msg::NoShortcutsSuggestion => {
            "No shortcuts were defined. You can define a shortcut writing a path and opening context menu."
        }
        Msg::BrowseUrl => "Open '#1' in browser",
        Msg::CopyUrlToClipboard => "Copy URL to clipboard",
        Msg::ExitHint => "Close TraySearch",
        Msg::ExitTraySearch => "Close TraySearch",
        Msg::Ok => "OK",
        Msg::Cancel => "Cancel",
        Msg::FileNotFound => "File not found: #1",
    }
}

fn tr_es(msg: Msg) -> &'static str {
    match msg {
        Msg::Title => "TraySearch",
        Msg::AlreadyOpened => "¡Hola, TraySearch ya estaba abierto aquí!",
        Msg::CreatedBy => "escrito por Ismael Aguilera.",
        Msg::LicensedUnder => {
            "Software disponible bajo los términos de la licencia Apache License, Version 2.0."
        }
        Msg::About => "Acerca de TraySearch...",
        Msg::OpenPreferencesFile => "Abrir fichero de preferencias...",
        Msg::ClearHistory => "Limpiar historial",
        Msg::OpenFileShortcutsFile => "Abrir fichero de alias de ficheros...",
        Msg::OpenWebShortcutsFile => "Abrir fichero de enlaces web...",
        Msg::Bye => "¡Adiós!",
        Msg::Reference => "Referencia rápida...",
        Msg::ReferenceTitle => "Referencia Rápida de TraySearch",
        Msg::Close => "Cerrar",
        Msg::ProblemAddingTrayIcon => "TrayIcon no pudo ser añadido a la barra de reloj.",
        Msg::TooManySuggestions => "Demasiadas sugerencias. Mostrando sólo los #1 primeros.",
        Msg::RemoveFromHistory => "Eliminar del historial\tSupr",
        Msg::AddToHistory => "Añadir al historial\tCtrl+C",
        Msg::CopyResultToClipboard => "Copiar '#1' al portapapeles",
        Msg::TextLowerCamelCase => "minúsculasCamelCase",
        Msg::TextUpperCamelCase => "MayúsculasCamelCase",
        Msg::TextCapitalCase => "Capital",
        Msg::TextLowerCase => "minúsculas",
        Msg::TextUpperCase => "MAYÚSCULAS",
        Msg::TextLowerUnderscores => "minúsculas_con_guiones_bajos",
        Msg::TextUpperUnderscores => "MAYÚSCULAS_CON_GUIONES_BAJOS",
        Msg::TextCString => "Cadena de C",
        Msg::OpenFile => "Abrir #1...\tEnter",
        Msg::EditFile => "Editar #1...\tShift+Enter",
        Msg::OpenFileLocation => "Abrir ubicación de archivo...\tCtrl+Enter",
        Msg::OpenCmdHere => "Abrir ventana de comandos aquí...\tShift+Enter",
        Msg::OpenGitBashHere => "Abrir Git-Bash aquí...\tShift+Alt+Enter",
        Msg::PlayMediaFile => "Reproducir archivo...\tCtrl+Shift+Enter",
        Msg::PlayMediaFolder => "Reproducir carpeta...\tCtrl+Shift+Enter",
        Msg::CopyPathToClipboard => "Copiar como ruta de acceso",
        Msg::CopyPathToClipboardAsCString => "Copiar como ruta de acceso como cadena de C",
        Msg::DisplayFileDetails => "Propiedades\tAlt+Enter",
        Msg::RemoveShortcut => "Eliminar acceso rápido",
        Msg::AddShortcut => "Añadir acceso rápido como #1",
        Msg::AddShortcutAs => "Añadir acceso rápido como...",
        Msg::UpdateShortcutAlias => "Modificar acceso rápido...",
        Msg::NoShortcutsSuggestion => {
            "No se han definido accesos rápidos. Defina uno escribiendo la ruta y abriendo menú contextual."
        }
        Msg::BrowseUrl => "Abrir '#1' en el navegador",
        Msg::CopyUrlToClipboard => "Copiar URL al portapapeles",
        Msg::ExitHint => "Cerrar TraySearch",
        Msg::ExitTraySearch => "Cerrar TraySearch",
        Msg::Ok => "Aceptar",
        Msg::Cancel => "Cancelar",
        Msg::FileNotFound => "Fichero no encontrado: #1",
    }
}

pub fn quick_reference_markdown() -> &'static str {
    match current_lang() {
        Lang::Es => include_str!("../assets/doc/quick_reference_es.md"),
        Lang::En => include_str!("../assets/doc/quick_reference_en.md"),
    }
}
