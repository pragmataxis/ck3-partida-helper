use tauri::{
    menu::{Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder},
    AppHandle, Runtime,
};

pub fn build_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let data_menu = SubmenuBuilder::new(app, "Admin")
        .items(&[
            &MenuItemBuilder::with_id("/admin/terrains", "Terrains").build(app)?,
            &MenuItemBuilder::with_id("/admin/buildings", "Buildings").build(app)?,
        ])
        .build()?;

    // NOTE: On macOS, all top-level entries must be Submenus.
    MenuBuilder::new(app)
        .item(&MenuItemBuilder::with_id("/", "Dashboard").build(app)?)
        .items(&[&data_menu])
        .item(&MenuItemBuilder::with_id("/options", "Options").build(app)?)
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
