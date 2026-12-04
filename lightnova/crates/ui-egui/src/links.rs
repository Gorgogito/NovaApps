//! Community and project links (Help menu, About dialog, top-bar Discord button).

/// The app's id in NovaApps URLs.
pub const APP: &str = "lightnova";
/// The NovaApps community Discord.
pub const DISCORD: &str = "https://github.com/Gorgogito/NovaApps";
/// The NovaApps website.
pub const WEBSITE: &str = "https://github.com/Gorgogito/NovaApps";
/// This app's page on the NovaApps website.
pub const APP_PAGE: &str = "https://github.com/Gorgogito/NovaApps/tree/main/lightnova";
/// This app's source repository.
pub const GITHUB: &str = "https://github.com/Gorgogito/NovaApps";

/// (UI command id, menu label, URL) for each link, in Help-menu order.
/// The user documentation (docs/ in the repository).
pub const HELP: &str = "https://github.com/Gorgogito/NovaApps/tree/main/lightnova/docs";

pub const LINKS: &[(&str, &str, &str)] = &[
    ("app.help", "LightNova Help", HELP),
    ("app.discord", "Join the NovaApps Discord…", DISCORD),
    ("app.website", "LightNova Website", APP_PAGE),
    ("app.github", "LightNova on GitHub", GITHUB),
    ("app.novaapps", "NovaApps Website", WEBSITE),
    ("app.feedback", "Send Feedback…", FEEDBACK),
];

/// Where feedback and bug reports go.
pub const FEEDBACK: &str = "https://github.com/Gorgogito/NovaApps/issues/new";

/// The URL behind a link command id.
pub fn url_of(cmd: &str) -> Option<&'static str> {
    LINKS.iter().find(|(id, _, _)| *id == cmd).map(|(_, _, u)| *u)
}

/// Open `url` in the user's browser (through the host's `open_url` service).
pub fn open(app: &mut crate::LightnovaApp, url: &str) -> Result<serde_json::Value, String> {
    let open = app.services.open_url.as_mut().ok_or("can't open links here")?;
    open(url)?;
    Ok(serde_json::json!({ "url": url }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_https_and_name_this_app() {
        for (id, label, url) in LINKS {
            assert!(url.starts_with("https://"), "{id}");
            assert!(!label.is_empty());
            assert_eq!(url_of(id), Some(*url));
        }
        assert!(APP_PAGE.ends_with(&format!("/tree/main/{APP}")));
        assert!(GITHUB.ends_with("/Gorgogito/NovaApps"));
    }
}
