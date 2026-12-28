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

pub fn quick_reference_text() -> &'static str {
    match current_lang() {
        Lang::Es => QUICK_REF_ES,
        Lang::En => QUICK_REF_EN,
    }
}

const QUICK_REF_EN: &str = r#"TRAYSEARCH QUICK REFERENCE
================================================================================

Press Windows + Z anywhere (or click the TraySearch icon in the system tray) to
open the search bar.

--------------------------------------------------------------------------------
FILE PATHS & SHORTCUTS
--------------------------------------------------------------------------------
Start typing any local drive or path (e.g. C:\Windows\, %APPDATA%\):
  - Tab             Autocomplete common prefix or select single suggestion
  - Tab twice       Expand a shortcut into its real file path or URL
  - Enter           Open selected file/folder with default application
  - Shift+Enter     Edit file in configured editor, or open CMD in folder
  - Ctrl+Enter      Explore containing folder (/select)
  - Alt+Enter       Display Windows file Properties dialog
  - Shift+Alt+Enter Open Git Bash here (if installed)
  - Ctrl+Shift+Enter Play media file or folder (if VLC / media player found)
  - Right-click / Menu key  Open context menu (copy path, manage shortcuts...)

Wildcards in file names:
  *text             Contains 'text' anywhere in file name (e.g. c:\windows\*32)
  text$             Exact file name or ends with 'text' (e.g. c:\windows\*exe$)

--------------------------------------------------------------------------------
WEB PAGES & WEB SHORTCUTS
--------------------------------------------------------------------------------
Type a URL starting with http://, https://, www., or ending in .com, .org, .net,
.es, .edu, .gov, .int, .mil:
  - Enter           Open in default browser
  - Ctrl+Enter      Append/open as .com
  - Shift+Enter     Append/open as .es

--------------------------------------------------------------------------------
CALCULATOR
--------------------------------------------------------------------------------
Write any mathematical expression to evaluate it live; press Enter to copy the
result to the clipboard.
  Operators:   +  -  *  /  %  **  <<  >>  !
  Literals:    Decimal, scientific (1.23e4), hex (0xFF), binary (0b1010)
  Constants:   PI / pi, E / e
  Functions:   pow(x,y), sqrt(x), cbrt(x), log(x), log10(x), exp(x),
               sin, cos, tan, asin, acos, atan, sinh, cosh, tanh,
               atan2(y,x), hypot(x,y), max(a,b), min(a,b),
               abs, floor, round, ceil, toDegrees, toRadians,
               hex(x), bin(x)  (optional 'Math.' prefix supported)

--------------------------------------------------------------------------------
TEXT TRANSFORMATIONS
--------------------------------------------------------------------------------
Write two or more words (4+ chars) with no other match to copy the text as:
  Capital case, lower case, UPPER CASE, lowerCamelCase, UpperCamelCase,
  lowercase_separated_by_underscore, UPPERCASE_SEPARATED_BY_UNDERSCORE, C String

--------------------------------------------------------------------------------
OTHER COMMANDS & HISTORY
--------------------------------------------------------------------------------
  *                 List all defined file and web shortcuts
  ?                 Open this Quick Reference window
  exit              Save preferences/history and close TraySearch
  Ctrl+C / Ctrl+X   Pin current suggestion to history
  Del / Backspace   Remove selected suggestion from history

--------------------------------------------------------------------------------
LICENSING
--------------------------------------------------------------------------------
Licensed under the Apache License, Version 2.0.
Author: Ismael Aguilera
"#;

const QUICK_REF_ES: &str = r#"REFERENCIA RÁPIDA DE TRAYSEARCH
================================================================================

Pulsa Windows + Z en cualquier momento (o haz clic en el icono de TraySearch en
la bandeja del sistema) para abrir la barra de búsqueda.

--------------------------------------------------------------------------------
RUTAS DE ARCHIVOS Y ACCESOS RÁPIDOS
--------------------------------------------------------------------------------
Empieza a escribir cualquier ruta o variable (ej. C:\Windows\, %APPDATA%\):
  - Tab             Autocompleta el prefijo común o selecciona la sugerencia
  - Doble Tab       Expande un acceso rápido a su ruta real o URL
  - Enter           Abre el archivo o carpeta con la aplicación por defecto
  - Shift+Enter     Edita el archivo en el editor configurado, o abre CMD
  - Ctrl+Enter      Abre la carpeta contenedora en el Explorador (/select)
  - Alt+Enter       Muestra la ventana de Propiedades de Windows
  - Shift+Alt+Enter Abre Git Bash en la carpeta (si está instalado)
  - Ctrl+Shift+Enter Reproduce archivo o carpeta multimedia (VLC / reproductor)
  - Clic derecho / Tecla Menú  Abre el menú contextual (copiar ruta, alias...)

Comodines en nombres de archivo:
  *texto            Contiene 'texto' en el nombre (ej. c:\windows\*32)
  texto$            Nombre exacto o terminado en 'texto' (ej. c:\windows\*exe$)

--------------------------------------------------------------------------------
PÁGINAS WEB Y ENLACES RÁPIDOS
--------------------------------------------------------------------------------
Escribe una dirección que empiece por http://, https://, www., o terminada en
.com, .org, .net, .es, .edu, .gov, .int, .mil:
  - Enter           Abre en el navegador por defecto
  - Ctrl+Enter      Completa/abre como .com
  - Shift+Enter     Completa/abre como .es

--------------------------------------------------------------------------------
CALCULADORA
--------------------------------------------------------------------------------
Escribe una expresión matemática para ver el resultado al instante; pulsa Enter
para copiar el resultado al portapapeles.
  Operadores:  +  -  *  /  %  **  <<  >>  !
  Literales:   Decimal, científica (1.23e4), hex (0xFF), binario (0b1010)
  Constantes:  PI / pi, E / e
  Funciones:   pow(x,y), sqrt(x), cbrt(x), log(x), log10(x), exp(x),
               sin, cos, tan, asin, acos, atan, sinh, cosh, tanh,
               atan2(y,x), hypot(x,y), max(a,b), min(a,b),
               abs, floor, round, ceil, toDegrees, toRadians,
               hex(x), bin(x)  (admite prefijo opcional 'Math.')

--------------------------------------------------------------------------------
TRANSFORMACIONES DE TEXTO
--------------------------------------------------------------------------------
Escribe dos o más palabras (≥ 4 caracteres) sin otra coincidencia para copiar:
  Capital, minúsculas, MAYÚSCULAS, minúsculasCamelCase, MayúsculasCamelCase,
  minúsculas_con_guiones_bajos, MAYÚSCULAS_CON_GUIONES_BAJOS, Cadena de C

--------------------------------------------------------------------------------
OTROS COMANDOS E HISTORIAL
--------------------------------------------------------------------------------
  *                 Lista todos los accesos rápidos de archivos y web
  ?                 Abre esta ventana de Referencia Rápida
  exit              Guarda preferencias e historial y cierra TraySearch
  Ctrl+C / Ctrl+X   Añade la sugerencia actual al historial
  Supr / Retroceso  Elimina la sugerencia seleccionada del historial

--------------------------------------------------------------------------------
LICENCIA
--------------------------------------------------------------------------------
Software disponible bajo la licencia Apache License, Version 2.0.
Autor: Ismael Aguilera
"#;
