use std::path::Path;

/// Configuration for generating a freedesktop `.desktop` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopEntryOptions {
    pub enabled: bool,
    pub name: String,
    pub comment: String,
    pub categories: Vec<String>,
    pub terminal: bool,
    pub startup_wm_class: Option<String>,
    pub mime_types: Vec<String>,
    pub extra_args: String,
    pub slug_override: Option<String>,
}

impl Default for DesktopEntryOptions {
    fn default() -> Self {
        Self {
            enabled: true,
            name: String::new(),
            comment: String::new(),
            categories: Vec::new(),
            terminal: false,
            startup_wm_class: None,
            mime_types: Vec::new(),
            extra_args: String::new(),
            slug_override: None,
        }
    }
}

/// Parsed fields from the `[Desktop Entry]` group of a `.desktop` file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedDesktopEntry {
    pub name: Option<String>,
    pub comment: Option<String>,
    pub generic_name: Option<String>,
    pub icon: Option<String>,
    pub categories: Vec<String>,
    pub terminal: bool,
    pub startup_wm_class: Option<String>,
    pub mime_types: Vec<String>,
    pub exec: Option<String>,
    pub try_exec: Option<String>,
    pub entry_type: Option<String>,
    /// Value of the `X-Installed-By` key (`"instally"` for entries Instally wrote).
    pub installed_by: Option<String>,
}

/// Converts an application name into a lowercase ASCII `[a-z0-9-]` slug,
/// collapsing consecutive hyphens and trimming leading/trailing hyphens.
/// Falls back to `"appimage"` if empty.
pub fn slugify(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    let mut prev_hyphen = true;

    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_hyphen = false;
        } else if !prev_hyphen {
            slug.push('-');
            prev_hyphen = true;
        }
    }

    while slug.ends_with('-') {
        slug.pop();
    }

    if slug.is_empty() {
        "appimage".to_string()
    } else {
        slug
    }
}

/// Returns the slug used for `.desktop` and icon filenames.
pub fn desktop_slug(opts: &DesktopEntryOptions) -> String {
    match opts.slug_override.as_deref().map(str::trim) {
        Some(override_slug) if !override_slug.is_empty() => slugify(override_slug),
        _ => slugify(&opts.name),
    }
}

/// Returns the `.desktop` filename for the given options (e.g. `obsidian.desktop`).
pub fn desktop_filename(opts: &DesktopEntryOptions) -> String {
    format!("{}.desktop", desktop_slug(opts))
}

/// Escapes a single argument for the freedesktop Desktop Entry `Exec` key.
///
/// Follows the freedesktop Desktop Entry Specification:
/// - Literal `%` is always escaped as `%%` so it is not interpreted as a field code.
/// - If the argument is empty or contains any reserved character, it is wrapped in double quotes
///   and `"`, `` ` ``, `$`, and `\` are escaped with a backslash (doubled for desktop-entry
///   string unescaping: `\\"`, `` \\` ``, `\\$`, `\\\\`).
pub fn escape_exec_arg(arg: &str) -> String {
    const RESERVED: &[char] = &[
        ' ', '\t', '\n', '\r', '"', '\'', '\\', '>', '<', '~', '|', '&', ';', '$', '*', '?', '#',
        '(', ')', '`',
    ];

    let needs_quotes = arg.is_empty() || arg.chars().any(|c| RESERVED.contains(&c));

    if !needs_quotes {
        return arg.replace('%', "%%");
    }

    let mut out = String::with_capacity(arg.len() + 4);
    out.push('"');
    for ch in arg.chars() {
        match ch {
            '"' => out.push_str(r#"\\""#),
            '`' => out.push_str(r"\\`"),
            '$' => out.push_str(r"\\$"),
            '\\' => out.push_str(r"\\\\"),
            '%' => out.push_str("%%"),
            '\n' => out.push_str(r"\n"),
            '\r' => out.push_str(r"\r"),
            '\t' => out.push_str(r"\t"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// Escapes a plain desktop-entry string value (single-line, safe against control injection).
fn escape_desktop_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str(r"\\"),
            '\n' => out.push_str(r"\n"),
            '\r' => out.push_str(r"\r"),
            '\t' => out.push_str(r"\t"),
            _ => out.push(ch),
        }
    }
    out
}

/// Renders a valid freedesktop `[Desktop Entry]` file.
pub fn render_desktop_entry(
    opts: &DesktopEntryOptions,
    exec_path: &Path,
    icon_ref: Option<&str>,
) -> String {
    let mut lines = Vec::with_capacity(14);
    lines.push("[Desktop Entry]".to_string());
    lines.push("Type=Application".to_string());
    lines.push("Version=1.5".to_string());

    let display_name = if opts.name.trim().is_empty() {
        exec_path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("AppImage")
    } else {
        opts.name.trim()
    };
    lines.push(format!("Name={}", escape_desktop_string(display_name)));

    if !opts.comment.trim().is_empty() {
        lines.push(format!(
            "Comment={}",
            escape_desktop_string(opts.comment.trim())
        ));
    }

    let exec_str = exec_path.to_string_lossy();
    let escaped_exec = escape_exec_arg(&exec_str);
    let extra = opts.extra_args.trim();
    if extra.is_empty() {
        lines.push(format!("Exec={escaped_exec}"));
    } else {
        // Keep extra_args on a single line to prevent desktop-file injection.
        let clean_extra: String = extra
            .chars()
            .map(|c| if matches!(c, '\n' | '\r') { ' ' } else { c })
            .collect();
        lines.push(format!("Exec={escaped_exec} {clean_extra}"));
    }

    lines.push(format!("TryExec={}", escape_desktop_string(&exec_str)));

    if let Some(icon) = icon_ref.map(str::trim).filter(|s| !s.is_empty()) {
        lines.push(format!("Icon={}", escape_desktop_string(icon)));
    }

    lines.push(format!("Terminal={}", opts.terminal));

    let categories: Vec<String> = opts
        .categories
        .iter()
        .map(|c| c.trim())
        .filter(|c| !c.is_empty())
        .map(escape_desktop_string)
        .collect();
    if !categories.is_empty() {
        lines.push(format!("Categories={};", categories.join(";")));
    }

    if let Some(wm_class) = opts
        .startup_wm_class
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        lines.push(format!(
            "StartupWMClass={}",
            escape_desktop_string(wm_class)
        ));
    }

    let mime_types: Vec<String> = opts
        .mime_types
        .iter()
        .map(|m| m.trim())
        .filter(|m| !m.is_empty())
        .map(escape_desktop_string)
        .collect();
    if !mime_types.is_empty() {
        lines.push(format!("MimeType={};", mime_types.join(";")));
    }

    lines.push("X-AppImage-Integrate=false".to_string());
    lines.push("X-Installed-By=instally".to_string());

    let mut rendered = lines.join("\n");
    rendered.push('\n');
    rendered
}

/// Unescapes standard freedesktop string escape sequences (`\s`, `\n`, `\t`, `\r`, `\\`).
fn unescape_desktop_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('s') => out.push(' '),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn parse_semicolon_list(value: &str) -> Vec<String> {
    value
        .split(';')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(unescape_desktop_string)
        .collect()
}

/// Parses only the `[Desktop Entry]` group of a `.desktop` file,
/// preferring unlocalized keys (`Name=`) over localized keys (`Name[de]=`).
pub fn parse_desktop_entry(contents: &str) -> ParsedDesktopEntry {
    let mut parsed = ParsedDesktopEntry::default();
    let mut in_desktop_entry = false;
    let mut seen_desktop_entry = false;

    let mut has_unlocalized_name = false;
    let mut has_unlocalized_comment = false;
    let mut has_unlocalized_generic_name = false;
    let mut has_unlocalized_icon = false;

    let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);

    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if line.starts_with('[') && line.ends_with(']') {
            let group = &line[1..line.len() - 1];
            if group == "Desktop Entry" && !seen_desktop_entry {
                in_desktop_entry = true;
                seen_desktop_entry = true;
            } else {
                in_desktop_entry = false;
            }
            continue;
        }

        if !in_desktop_entry {
            continue;
        }

        let Some((raw_key, raw_val)) = line.split_once('=') else {
            continue;
        };

        let key = raw_key.trim();
        let val = raw_val.trim();

        let (base_key, is_localized) = match key.split_once('[') {
            Some((base, rest)) if rest.ends_with(']') => (base.trim(), true),
            _ => (key, false),
        };

        match base_key {
            "Name" => {
                if !is_localized {
                    parsed.name = Some(unescape_desktop_string(val));
                    has_unlocalized_name = true;
                } else if !has_unlocalized_name && parsed.name.is_none() {
                    parsed.name = Some(unescape_desktop_string(val));
                }
            }
            "Comment" => {
                if !is_localized {
                    parsed.comment = Some(unescape_desktop_string(val));
                    has_unlocalized_comment = true;
                } else if !has_unlocalized_comment && parsed.comment.is_none() {
                    parsed.comment = Some(unescape_desktop_string(val));
                }
            }
            "GenericName" => {
                if !is_localized {
                    parsed.generic_name = Some(unescape_desktop_string(val));
                    has_unlocalized_generic_name = true;
                } else if !has_unlocalized_generic_name && parsed.generic_name.is_none() {
                    parsed.generic_name = Some(unescape_desktop_string(val));
                }
            }
            "Icon" => {
                if !is_localized {
                    parsed.icon = Some(unescape_desktop_string(val));
                    has_unlocalized_icon = true;
                } else if !has_unlocalized_icon && parsed.icon.is_none() {
                    parsed.icon = Some(unescape_desktop_string(val));
                }
            }
            "Categories" if !is_localized => {
                parsed.categories = parse_semicolon_list(val);
            }
            "Terminal" if !is_localized => {
                parsed.terminal = val.eq_ignore_ascii_case("true");
            }
            "StartupWMClass" if !is_localized && !val.is_empty() => {
                parsed.startup_wm_class = Some(unescape_desktop_string(val));
            }
            "MimeType" if !is_localized => {
                parsed.mime_types = parse_semicolon_list(val);
            }
            "Exec" if !is_localized && !val.is_empty() => {
                parsed.exec = Some(val.to_string());
            }
            "Type" if !is_localized && !val.is_empty() => {
                parsed.entry_type = Some(val.to_string());
            }
            "TryExec" if !is_localized && !val.is_empty() => {
                parsed.try_exec = Some(unescape_desktop_string(val));
            }
            "X-Installed-By" if !is_localized && !val.is_empty() => {
                parsed.installed_by = Some(val.to_string());
            }
            _ => {}
        }
    }

    parsed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_handles_normal_special_and_empty_inputs() {
        assert_eq!(slugify("Obsidian"), "obsidian");
        assert_eq!(slugify("My Cool_App 2.0!"), "my-cool-app-2-0");
        assert_eq!(slugify("  ---Hello   World---  "), "hello-world");
        assert_eq!(slugify("!!!"), "appimage");
        assert_eq!(slugify(""), "appimage");
        assert_eq!(slugify("Ümlaut App"), "mlaut-app");
    }

    #[test]
    fn desktop_filename_uses_override_when_present() {
        let mut opts = DesktopEntryOptions {
            name: "My App".into(),
            ..Default::default()
        };
        assert_eq!(desktop_filename(&opts), "my-app.desktop");

        opts.slug_override = Some("Custom_Slug!".into());
        assert_eq!(desktop_filename(&opts), "custom-slug.desktop");
    }

    #[test]
    fn escape_exec_arg_handles_spaces_dollar_percent_quotes_and_backslashes() {
        assert_eq!(
            escape_exec_arg("/home/user/Applications/Obsidian.AppImage"),
            "/home/user/Applications/Obsidian.AppImage"
        );
        assert_eq!(
            escape_exec_arg("/home/user/100%Pure.AppImage"),
            "/home/user/100%%Pure.AppImage"
        );
        assert_eq!(
            escape_exec_arg("/home/user/My Apps/App.AppImage"),
            r#""/home/user/My Apps/App.AppImage""#
        );
        assert_eq!(
            escape_exec_arg(r#"/tmp/a $HOME "q" `cmd` \ %U"#),
            r#""/tmp/a \\$HOME \\"q\\" \\`cmd\\` \\\\ %%U""#
        );
        assert_eq!(escape_exec_arg(""), r#""""#);
    }

    #[test]
    fn render_and_parse_desktop_entry_round_trip() {
        let opts = DesktopEntryOptions {
            enabled: true,
            name: "Obsidian".into(),
            comment: "Knowledge base".into(),
            categories: vec!["Office".into(), "Utility".into()],
            terminal: false,
            startup_wm_class: Some("obsidian".into()),
            mime_types: vec!["x-scheme-handler/obsidian".into()],
            extra_args: "--no-sandbox %U".into(),
            slug_override: None,
        };

        let rendered = render_desktop_entry(
            &opts,
            Path::new("/home/alice/My Apps/Obsidian.AppImage"),
            Some("obsidian"),
        );

        assert!(rendered.starts_with("[Desktop Entry]\n"));
        assert!(rendered.contains("Type=Application\n"));
        assert!(rendered.contains("Version=1.5\n"));
        assert!(rendered.contains("Name=Obsidian\n"));
        assert!(rendered.contains("Comment=Knowledge base\n"));
        assert!(rendered.contains(r#"Exec="/home/alice/My Apps/Obsidian.AppImage" --no-sandbox %U"#));
        assert!(rendered.contains("TryExec=/home/alice/My Apps/Obsidian.AppImage\n"));
        assert!(rendered.contains("Icon=obsidian\n"));
        assert!(rendered.contains("Terminal=false\n"));
        assert!(rendered.contains("Categories=Office;Utility;\n"));
        assert!(rendered.contains("StartupWMClass=obsidian\n"));
        assert!(rendered.contains("MimeType=x-scheme-handler/obsidian;\n"));
        assert!(rendered.contains("X-AppImage-Integrate=false\n"));
        assert!(rendered.contains("X-Installed-By=instally\n"));

        let parsed = parse_desktop_entry(&rendered);
        assert_eq!(parsed.name.as_deref(), Some("Obsidian"));
        assert_eq!(parsed.comment.as_deref(), Some("Knowledge base"));
        assert_eq!(parsed.icon.as_deref(), Some("obsidian"));
        assert_eq!(parsed.categories, vec!["Office", "Utility"]);
        assert!(!parsed.terminal);
        assert_eq!(parsed.startup_wm_class.as_deref(), Some("obsidian"));
        assert_eq!(parsed.mime_types, vec!["x-scheme-handler/obsidian"]);
        assert_eq!(parsed.entry_type.as_deref(), Some("Application"));
        assert_eq!(
            parsed.try_exec.as_deref(),
            Some("/home/alice/My Apps/Obsidian.AppImage")
        );
        assert_eq!(parsed.installed_by.as_deref(), Some("instally"));
    }

    #[test]
    fn parse_desktop_entry_prefers_unlocalized_and_ignores_other_groups() {
        let raw = "\
# Sample desktop file
[Desktop Entry]
Name[de]=Beispiel
Name=Example App
Name[fr]=Exemple
Comment[de]=Deutsch
Comment=English comment
GenericName=Note Taker
Icon=example-icon
Categories=Utility;Office;
Terminal=true
StartupWMClass=ExampleWM
MimeType=text/plain;text/markdown;

[Desktop Action NewWindow]
Name=New Window
Icon=other-icon
";
        let parsed = parse_desktop_entry(raw);
        assert_eq!(parsed.name.as_deref(), Some("Example App"));
        assert_eq!(parsed.comment.as_deref(), Some("English comment"));
        assert_eq!(parsed.generic_name.as_deref(), Some("Note Taker"));
        assert_eq!(parsed.icon.as_deref(), Some("example-icon"));
        assert_eq!(parsed.categories, vec!["Utility", "Office"]);
        assert!(parsed.terminal);
        assert_eq!(parsed.startup_wm_class.as_deref(), Some("ExampleWM"));
        assert_eq!(parsed.mime_types, vec!["text/plain", "text/markdown"]);
    }
}
