use crate::app::state::AppState;
use gtk::prelude::*;
use gtk::{
    Align,
    Box as GtkBox,
    Grid,
    Label,
    Orientation,
};
use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;

fn command(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_else(|| "-".into())
        .trim()
        .to_string()
}

fn item(grid: &Grid, row: i32, left: &str, right: &str) {
    let l = Label::builder()
        .label(left)
        .halign(Align::Start)
        .css_classes(["heading"])
        .build();

    let r = Label::builder()
        .label(right)
        .halign(Align::Start)
        .build();

    grid.attach(&l, 0, row, 1, 1);
    grid.attach(&r, 1, row, 1, 1);
}

pub fn build_dashboard_page(
    state: Rc<RefCell<AppState>>,
) -> GtkBox {

    let page = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(20)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(28)
        .margin_end(28)
        .build();

    let title = Label::builder()
        .label("Dashboard")
        .css_classes(["title-1"])
        .halign(Align::Start)
        .build();

    let subtitle = Label::builder()
        .label("Estado general del sistema")
        .halign(Align::Start)
        .build();

    let grid = Grid::builder()
        .column_spacing(40)
        .row_spacing(10)
        .build();

    let kernel = command("uname", &["-r"]);

    let session =
        std::env::var("XDG_SESSION_TYPE")
            .unwrap_or_else(|_| "-".into());

    let desktop =
        std::env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_else(|_| "-".into());

    let monitors =
        state.borrow().monitors.len().to_string();

    item(&grid,0,"Sesión",&session);
    item(&grid,1,"Escritorio",&desktop);
    item(&grid,2,"Kernel",&kernel);
    item(&grid,3,"Monitores",&monitors);
    item(&grid,4,"Audio","PipeWire");
    item(&grid,5,"Bluetooth","BlueZ");
    item(&grid,6,"Red","NetworkManager");

    page.append(&title);
    page.append(&subtitle);
    page.append(&grid);

    page
}
