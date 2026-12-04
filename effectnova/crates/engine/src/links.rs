//! Community and project links (shown in Help ▸, the About dialog, the start screen and the
//! header's Discord button).

pub const APP_NAME: &str = "EffectNova";
pub const APP_SLUG: &str = "effectnova";
pub const DISCORD: &str = "https://github.com/Gorgogito/NovaApps";
pub const WEBSITE: &str = "https://github.com/Gorgogito/NovaApps";
pub const APP_PAGE: &str = "https://github.com/Gorgogito/NovaApps/tree/main/effectnova";
pub const GITHUB: &str = "https://github.com/Gorgogito/NovaApps";
pub const ISSUES: &str = "https://github.com/Gorgogito/NovaApps/issues";

/// Sibling apps of the NovaApps family: (name, what it is, GitHub repo, app page).
pub const SIBLINGS: &[(&str, &str)] = &[
    ("PhotoNova", "photonova"),
    ("VectorNova", "vectornova"),
    ("FilmNova", "filmnova"),
    ("LightNova", "lightnova"),
    ("PdfNova", "pdfnova"),
    ("DesignNova", "designnova"),
];

pub fn github_of(slug: &str) -> String {
    format!("https://github.com/Gorgogito/NovaApps/tree/main/{slug}")
}
pub fn page_of(slug: &str) -> String {
    format!("https://github.com/Gorgogito/NovaApps/tree/main/{slug}")
}
