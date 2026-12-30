//! Line icons of the technical document, on a 24 grid.

const ICONS: [(&str, &str); 34] = [
    ("about", "M4 20V9l8-5 8 5v11M9 20v-6h6v6M2 20h20"),
    ("stack", "M12 3l9 5-9 5-9-5zM3 12l9 5 9-5M3 16l9 5 9-5"),
    ("terminal", "M3 5h18v14H3zM7 9l3 3-3 3M12 15h5"),
    ("folder", "M3 6h6l2 2h10v11H3z"),
    ("server", "M4 4h16v7H4zM4 13h16v7H4zM8 7.5h.01M8 16.5h.01M12 7.5h5M12 16.5h5"),
    ("database", "M4 6c0-4 16-4 16 0v12c0 4-16 4-16 0zM4 6c0 4 16 4 16 0M4 12c0 4 16 4 16 0"),
    (
        "route",
        "M6 19a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM18 9a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM8 17h7a3 3 0 0 0 0-6H9a3 3 0 0 1 0-6h7",
    ),
    ("settings", "M4 7h9M17 7h3M15 5v4M4 17h3M11 17h9M9 15v4M4 12h16"),
    ("flow", "M4 5h6v5H4zM14 14h6v5h-6zM10 7.500h7v6.500M15 12l2 2 2-2"),
    ("design", "M12 21a9 9 0 1 1 9-9c0 3-2 4-4 4h-2c-2 0-1 5-3 5zM7.500 11h.01M10 7.500h.01M15 7.500h.01"),
    ("decision", "M12 21v-7M12 14L5 7M12 14l7-7M5 12V7h5M14 7h5v5"),
    ("rules", "M5 4h14v16H5zM9 9l1.500 1.500L13 8M9 15l1.500 1.500L13 14M15.500 9.500h1M15.500 15.500h1"),
    ("tasks", "M14 6l4 4M4 20l1-5L16 4l4 4L9 19z"),
    ("shield", "M12 3l8 3v6c0 5-4 8-8 9-4-1-8-4-8-9V6zM8.500 12l2.500 2.500 4.500-5"),
    ("person", "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21c0-8 16-8 16 0"),
    ("alarm", "M12 3l10 18H2zM12 10v5M12 18h.01"),
    ("open", "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 3"),
    ("check", "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM8 12l3 3 5-6"),
    ("backup", "M3 4h18v5H3zM5 9v11h14V9M10 13h4"),
    ("update", "M20 11a8 8 0 0 0-14-4L4 9M4 4v5h5M4 13a8 8 0 0 0 14 4l2-2M20 20v-5h-5"),
    ("monitor", "M3 12h4l3-7 4 14 3-7h4"),
    ("key", "M8 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 12h9M17 12v4M20.500 12v3"),
    ("cost", "M3 6h18v12H3zM3 10h18M7 14.500h4"),
    ("mail", "M3 5h18v14H3zM3 7l9 6 9-6"),
    ("code", "M8 7l-5 5 5 5M16 7l5 5-5 5M14 4l-4 16"),
    ("globe", "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c-5 5-5 13 0 18M12 3c5 5 5 13 0 18"),
    ("history", "M4 12a8 8 0 1 0 3-6L4 8M4 3v5h5M12 8v5l3 2"),
    ("phone", "M7 2h10v20H7zM11 18.500h2"),
    ("book", "M12 6c-3-2-6-2-9-1v14c3-1 6-1 9 1 3-2 6-2 9-1V5c-3-1-6-1-9 1zM12 6v14"),
    ("licence", "M12 14a6 6 0 1 0 0-12 6 6 0 0 0 0 12zM8 13l-1 9 5-3 5 3-1-9"),
    ("link", "M10 14a4 4 0 0 0 6 0l4-4a4 4 0 0 0-6-6l-1 1M14 10a4 4 0 0 0-6 0l-4 4a4 4 0 0 0 6 6l1-1"),
    ("calendar", "M4 6h16v14H4zM4 10h16M8 3v5M16 3v5"),
    ("test", "M9 3h6M10 3v6L4 20h16L14 9V3M7.500 15h9"),
    ("page", "M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6"),
];

/// Falls back to a page: an unknown name in a document is not worth an error.
pub fn icon(name: &str) -> String {
    let path = ICONS.iter().find(|(n, _)| *n == name).or(ICONS.last()).map_or("", |(_, path)| path);
    format!("<svg class=\"i\" viewBox=\"0 0 24 24\"><path d=\"{path}\"/></svg>")
}

/// The icon of a section that the engine itself names.
pub fn section(title: &str) -> &'static str {
    match title {
        "What this is" => "about",
        "Stack" => "stack",
        "Commands" => "terminal",
        "Structure" => "folder",
        "How it works" => "flow",
        "Design system" => "design",
        "Decisions" => "decision",
        "Rules for changes" => "rules",
        "Common tasks" => "tasks",
        _ => "page",
    }
}

/// The icon of a container, from its image and its name.
pub fn container(image: &str, name: &str) -> &'static str {
    let all = format!("{name} {image}").to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| all.contains(w));
    if has(&["backup", "restic"]) {
        "backup"
    } else if has(&["postgres", "mysql", "mariadb", "redis", "valkey", "mongo"]) {
        "database"
    } else if has(&["caddy", "nginx", "traefik"]) {
        "globe"
    } else if has(&["mail", "smtp"]) {
        "mail"
    } else if has(&["beszel", "grafana", "prometheus", "uptime"]) {
        "monitor"
    } else if image.is_empty() {
        "code"
    } else {
        "server"
    }
}
