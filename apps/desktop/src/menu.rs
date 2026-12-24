//! The native menus. Each item sends its id to the page, which does what its button would.

use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Runtime};

use crate::settings::{Settings, Theme, Units};

/// Builds the menus for `settings` and puts them up: again whenever the recent files, the units or
/// the theme change.
pub fn set<R: Runtime>(app: &AppHandle<R>, settings: &Settings) -> tauri::Result<()> {
    let about = MenuItemBuilder::with_id("about", "About FusionSpace HPR").build(app)?;
    let mut menus = MenuBuilder::new(app);

    if cfg!(target_os = "macos") {
        let own = SubmenuBuilder::new(app, "FusionSpace HPR")
            .item(&about)
            .separator()
            .services()
            .separator()
            .hide()
            .hide_others()
            .show_all()
            .separator()
            .quit()
            .build()?;
        menus = menus.item(&own);
    }

    let mut recent = SubmenuBuilder::new(app, "Open Recent");
    for (index, file) in settings.recent_files().iter().enumerate() {
        // An ampersand marks a shortcut letter in a menu; two of them are one on screen.
        let name = file.name.replace('&', "&&");
        recent = recent.text(format!("recent:{index}:{}", file.name), name);
    }
    let recent = recent.enabled(!settings.recent.is_empty()).build()?;
    let open = MenuItemBuilder::with_id("open", "Open…")
        .accelerator("CmdOrCtrl+O")
        .build(app)?;
    let mut file = SubmenuBuilder::new(app, "File")
        .item(&open)
        .item(&recent)
        .text("example", "Open the Example Rocket")
        .separator()
        .close_window();
    if !cfg!(target_os = "macos") {
        file = file.quit();
    }

    let edit = SubmenuBuilder::new(app, "Edit")
        .copy()
        .select_all()
        .build()?;

    let mut units = SubmenuBuilder::new(app, "Units");
    for (choice, id, label) in [
        (Units::Metric, "units:metric", "Metric"),
        (Units::Us, "units:us", "US"),
    ] {
        let checked = settings.preferences.units == choice;
        units = units.item(
            &CheckMenuItemBuilder::with_id(id, label)
                .checked(checked)
                .build(app)?,
        );
    }
    let mut theme = SubmenuBuilder::new(app, "Theme");
    for (choice, id, label) in [
        (Theme::System, "theme:system", "Same as System"),
        (Theme::Light, "theme:light", "Light"),
        (Theme::Dark, "theme:dark", "Dark"),
        (Theme::Field, "theme:field", "Field, for Full Sun"),
    ] {
        let checked = settings.preferences.theme == choice;
        theme = theme.item(
            &CheckMenuItemBuilder::with_id(id, label)
                .checked(checked)
                .build(app)?,
        );
    }
    let view = SubmenuBuilder::new(app, "View")
        .item(&units.build()?)
        .item(&theme.build()?)
        .build()?;

    menus = menus.item(&file.build()?).item(&edit).item(&view);
    if cfg!(target_os = "macos") {
        let window = SubmenuBuilder::new(app, "Window")
            .minimize()
            .maximize()
            .build()?;
        menus = menus.item(&window);
    } else {
        let help = SubmenuBuilder::new(app, "Help").item(&about).build()?;
        menus = menus.item(&help);
    }
    app.set_menu(menus.build()?)?;
    Ok(())
}
