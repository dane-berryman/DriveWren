use gtk::{prelude::*, Align, Box, Button, Image, Label, Orientation::*};
use std::path::Path;

fn text(s: &str, style: &str) -> Label {
    let l = Label::new(Some(s));
    l.set_wrap(true);
    l.set_justify(gtk::Justification::Center);
    l.add_css_class(style);
    l
}
fn card(flash: bool) -> Button {
    let (title, icon, description, badge, warning) = if flash {
        ("Flash Capacity Tester","media-flash-symbolic","Check USB drives, SD and microSD cards for counterfeit capacity. Measure usable space and storage speed.","Coming Soon","Testing can permanently erase data")
    } else {
        ("Drive Maintenance","drive-harddisk-symbolic","Check SSD and HDD health, verify data readability, track due dates and print maintenance reports.","Read-only verification by default","Cold storage refresh is disabled")
    };
    let b = Button::new();
    b.set_hexpand(true);
    let body = Box::new(Vertical, 12);
    for side in [
        Box::set_margin_top,
        Box::set_margin_bottom,
        Box::set_margin_start,
        Box::set_margin_end,
    ] {
        side(&body, 18)
    }
    let image = Image::from_icon_name(icon);
    image.set_pixel_size(62);
    body.append(&image);
    body.append(&text(title, "title-2"));
    let detail = text(description, "body");
    detail.set_max_width_chars(36);
    detail.set_vexpand(true);
    body.append(&detail);
    body.append(&text(badge, if flash { "heading" } else { "success" }));
    let foot = text(warning, if flash { "error" } else { "dim-label" });
    if flash {
        foot.add_css_class("heading")
    }
    body.append(&foot);
    b.set_child(Some(&body));
    b.set_sensitive(!flash);
    b
}
pub fn build(win: &gtk::ApplicationWindow, page: &Box, history: &Box, dir: &Path) -> Button {
    let root = Box::new(Vertical, 12);
    let scroll = gtk::ScrolledWindow::new();
    scroll.set_child(Some(&root));
    win.set_child(Some(&scroll));
    let toolbar = Box::new(Horizontal, 6);
    toolbar.set_margin_top(10);
    toolbar.set_margin_start(14);
    toolbar.set_margin_end(14);
    root.append(&toolbar);
    let home = Button::with_label("Home");
    home.set_tooltip_text(Some("Return to the DriveWren start screen"));
    toolbar.append(&home);
    let spacer = Box::new(Horizontal, 0);
    spacer.set_hexpand(true);
    toolbar.append(&spacer);
    let records = gtk::ToggleButton::with_label("History & reports");
    toolbar.append(&records);
    let settings = gtk::MenuButton::builder()
        .icon_name("preferences-system-symbolic")
        .tooltip_text("Application settings")
        .build();
    toolbar.append(&settings);
    let pop = gtk::Popover::new();
    let compact = gtk::CheckButton::with_label("Stack cards vertically");
    let pref = dir.join("vertical-layout");
    compact.set_active(pref.exists());
    pop.set_child(Some(&compact));
    settings.set_popover(Some(&pop));
    let about = Button::with_label("About");
    toolbar.append(&about);
    let logo = gtk::gio::BytesIcon::new(&gtk::glib::Bytes::from_static(include_bytes!(
        "../packaging/com.wrenluma.drivewren.svg"
    )));
    about.connect_clicked({
        let w = win.downgrade();
        move |_| {
            if let Some(w) = w.upgrade() {
                gtk::AboutDialog::builder()
                    .program_name("DriveWren")
                    .version(env!("CARGO_PKG_VERSION"))
                    .logo_icon_name("com.wrenluma.drivewren")
                    .comments("Refresh. Verify. Preserve.")
                    .authors(vec!["WrenLuma".to_string()])
                    .license_type(gtk::License::Gpl30Only)
                    .transient_for(&w)
                    .modal(true)
                    .build()
                    .present();
            }
        }
    });
    history.set_visible(false);
    history.set_margin_start(22);
    history.set_margin_end(22);
    root.append(history);
    records
        .bind_property("active", history, "visible")
        .sync_create()
        .build();
    let stack = gtk::Stack::new();
    stack.set_vhomogeneous(false);
    stack.set_hhomogeneous(false);
    root.append(&stack);
    let landing = Box::new(Vertical, 8);
    landing.set_margin_start(22);
    landing.set_margin_end(22);
    landing.set_margin_bottom(22);
    let brand = Image::from_gicon(&logo);
    brand.set_pixel_size(82);
    landing.append(&brand);
    landing.append(&text("DriveWren", "title-1"));
    landing.append(&text("Refresh. Verify. Preserve.", "dim-label"));
    let cards = Box::new(Horizontal, 16);
    cards.set_margin_top(18);
    cards.set_homogeneous(true);
    let maintenance = card(false);
    cards.append(&maintenance);
    cards.append(&card(true));
    landing.append(&cards);
    compact.connect_toggled(move |c| {
        let result = if c.is_active() {
            std::fs::write(&pref, b"1")
        } else {
            std::fs::remove_file(&pref)
        };
        if let Err(e) = result {
            eprintln!("Layout preference: {e}")
        }
    });
    let adjust = scroll.hadjustment();
    let layout = |cards: &Box, width: f64, compact: bool| {
        cards.set_orientation(if width < 694. || compact {
            Vertical
        } else {
            Horizontal
        })
    };
    adjust.connect_page_size_notify({
        let compact = compact.clone();
        let cards = cards.clone();
        move |a| layout(&cards, a.page_size(), compact.is_active())
    });
    compact.connect_toggled(move |c| layout(&cards, adjust.page_size(), c.is_active()));
    stack.add_named(&landing, Some("home"));
    stack.add_named(page, Some("maintenance"));
    home.set_visible(false);
    maintenance.connect_clicked({
        let stack = stack.downgrade();
        let home = home.clone();
        let records = records.clone();
        move |_| {
            if let Some(stack) = stack.upgrade() {
                records.set_active(false);
                stack.set_visible_child_name("maintenance");
                home.set_visible(true);
                home.grab_focus();
            }
        }
    });
    home.connect_clicked({
        let stack = stack.downgrade();
        let maintenance = maintenance.downgrade();
        move |b| {
            if b.is_sensitive() {
                if let Some(stack) = stack.upgrade() {
                    records.set_active(false);
                    stack.set_visible_child_name("home");
                    b.set_visible(false);
                    if let Some(m) = maintenance.upgrade() {
                        m.grab_focus();
                    }
                }
            }
        }
    });
    home.set_halign(Align::Start);
    home
}
