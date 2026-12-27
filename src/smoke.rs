use anyhow::Context;
use gtk::glib;
use gtk::prelude::*;
use std::time::Duration;

pub fn schedule_if_requested(app: &impl IsA<gtk::Application>, state: &crate::state::AppState) {
    if std::env::var_os("XYLARBLOX_SMOKE_TEST").is_none() {
        return;
    }
    if let Ok(theme) = std::env::var("XYLARBLOX_SMOKE_THEME") {
        let state = state.clone();
        let selected: crate::theme::Theme =
            serde_json::from_value(theme.into()).expect("Unknown smoke theme");
        glib::timeout_add_local_once(Duration::from_millis(450), move || {
            state.set_theme(selected)
        });
    }
    let screenshot = std::env::var_os("XYLARBLOX_SCREENSHOT");
    let page = std::env::var("XYLARBLOX_SMOKE_PAGE").ok();
    let application = app.clone().upcast::<gtk::Application>();

    glib::timeout_add_local_once(
        Duration::from_millis(300),
        glib::clone!(
            #[weak]
            application,
            move || {
                if let Some(page) = page {
                    show_page(&application, &page);
                }
            }
        ),
    );

    glib::timeout_add_local_once(
        Duration::from_millis(900),
        glib::clone!(
            #[weak]
            application,
            move || {
                if let Some(path) = screenshot
                    && let Some(window) = application
                        .windows()
                        .into_iter()
                        .find(|window| window.is_visible())
                    && let Err(error) = save_screenshot(&window, path)
                {
                    eprintln!("Screenshot failed: {error:#}");
                }
            }
        ),
    );

    glib::timeout_add_local_once(Duration::from_secs(2), move || application.quit());
}

fn show_page(app: &gtk::Application, path: &str) {
    for window in app.windows() {
        let mut container: gtk::Widget = window.upcast();
        for name in path.split('/') {
            let Some(stack) = find_view_stack(&container) else {
                break;
            };
            stack.set_visible_child_name(name);
            let Some(page) = stack.visible_child() else {
                break;
            };
            container = page;
        }
    }
}

fn find_view_stack(widget: &gtk::Widget) -> Option<adw::ViewStack> {
    if let Some(stack) = widget.downcast_ref::<adw::ViewStack>() {
        return Some(stack.clone());
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(found) = find_view_stack(&current) {
            return Some(found);
        }
        child = current.next_sibling();
    }
    None
}

fn save_screenshot(window: &gtk::Window, path: std::ffi::OsString) -> anyhow::Result<()> {
    let widget: gtk::Widget = window
        .child()
        .map_or_else(|| window.clone().upcast(), |child| child.upcast());
    let (width, height) = (widget.width(), widget.height());
    anyhow::ensure!(width > 0 && height > 0, "The window has not been laid out");
    let paintable = gtk::WidgetPaintable::new(Some(&widget));
    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(&snapshot, f64::from(width), f64::from(height));
    let node = snapshot
        .to_node()
        .context("The window produced no render node")?;
    let renderer = window
        .native()
        .and_then(|surface| surface.renderer())
        .context("The window has no renderer")?;
    let viewport = gtk::graphene::Rect::new(0.0, 0.0, width as f32, height as f32);
    renderer
        .render_texture(&node, Some(&viewport))
        .save_to_png(path)?;
    Ok(())
}
