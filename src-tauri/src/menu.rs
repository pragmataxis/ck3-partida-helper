use tauri::{
    menu::{Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder},
    AppHandle, Runtime,
};

pub fn build_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let helpers_menu = SubmenuBuilder::new(app, "Helpers")
        .items(&[
            &MenuItemBuilder::with_id("/helpers/district_buildings_planner", "District-Buildings Planner").build(app)?,
        ])
        .build()?;
    let generator_menu = SubmenuBuilder::new(app, "Personal Generator")
        .items(&[
            &MenuItemBuilder::with_id("/generator/holdings", "Holdings").build(app)?,
            &MenuItemBuilder::with_id("/generator/districts", "Districts").build(app)?,
            &MenuItemBuilder::with_id("/generator/buildings", "Buildings").build(app)?,
            &MenuItemBuilder::with_id("/generator/building_districts", "Building-Districts").build(app)?,
            &MenuItemBuilder::with_id("/seed/terrains", "Terrains").build(app)?,
        ])
        .build()?;
    let wiki_menu = SubmenuBuilder::new(app, "Wiki Generator")
        .items(&[
            &MenuItemBuilder::with_id("/wiki-generator/building_tables", "Building Tables").build(app)?,
        ])
        .build()?;

    // NOTE: On macOS, all top-level entries must be Submenus.
    MenuBuilder::new(app)
        .item(&MenuItemBuilder::with_id("/", "Home").build(app)?)
        .items(&[&helpers_menu])
        .items(&[&generator_menu])
        .items(&[&wiki_menu])
        .item(&MenuItemBuilder::with_id("/settings", "Settings").build(app)?)
        /*
        .separator()
        .separator()
        .separator()
        .text("open", "Open")
        .text("close", "Close")
        .check("check_item", "Check Item")
        .text("disabled_item", "Disabled Item")
        .text("status", "Status: Processing...")
        */
        .build()
}
