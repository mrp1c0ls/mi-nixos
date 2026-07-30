use crate::app::state::AppState;
use crate::ui::appearance_page::build_appearance_page;
use crate::ui::audio_page::build_audio_page;
use crate::ui::bluetooth_page::build_bluetooth_page;
use crate::ui::dashboard_page::build_dashboard_page;
use crate::ui::monitors_page::build_monitors_page;
use crate::ui::network_page::build_network_page;
use crate::ui::power_page::build_power_page;
use crate::ui::system_page::build_system_page;
use gtk::prelude::*;
use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, HeaderBar, Image,
    Label, ListBox, ListBoxRow, Orientation, SelectionMode, Stack,
    StackTransitionType,
};
use std::cell::RefCell;
use std::rc::Rc;

fn sidebar_row(
    text: &str,
    icon_name: &str,
) -> ListBoxRow {
    let row = ListBoxRow::new();

    let content = GtkBox::builder()
        .orientation(Orientation::Horizontal)
        .spacing(12)
        .margin_top(11)
        .margin_bottom(11)
        .margin_start(14)
        .margin_end(14)
        .build();

    let icon = Image::builder()
        .icon_name(icon_name)
        .pixel_size(20)
        .build();

    let label = Label::builder()
        .label(text)
        .halign(Align::Start)
        .hexpand(true)
        .xalign(0.0)
        .build();

    content.append(&icon);
    content.append(&label);

    row.set_child(Some(&content));

    row
}

pub fn build_window(application: &Application) {
    let state = Rc::new(
        RefCell::new(AppState::default()),
    );

    let window = ApplicationWindow::builder()
        .application(application)
        .title("Mango Control Center")
        .default_width(900)
        .default_height(620)
        .build();

    let header = HeaderBar::new();

    let header_content = GtkBox::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .build();

    let header_icon = Image::builder()
        .icon_name("preferences-system-symbolic")
        .pixel_size(20)
        .build();

    let header_title = Label::builder()
        .label("Mango Control Center")
        .css_classes(["title"])
        .build();

    header_content.append(&header_icon);
    header_content.append(&header_title);

    header.set_title_widget(Some(&header_content));
    window.set_titlebar(Some(&header));

    let root = GtkBox::new(
        Orientation::Horizontal,
        0,
    );

    let sidebar = ListBox::builder()
        .selection_mode(SelectionMode::Single)
        .width_request(220)
        .build();

    let sections = [
        (
            "Dashboard",
            "view-grid-symbolic",
        ),
        (
            "Pantallas",
            "video-display-symbolic",
        ),
        (
            "Audio",
            "audio-speakers-symbolic",
        ),
        (
            "Bluetooth",
            "bluetooth-active-symbolic",
        ),
        (
            "Red",
            "network-wireless-symbolic",
        ),
        (
            "Energía",
            "battery-good-symbolic",
        ),
        (
            "Apariencia",
            "preferences-desktop-wallpaper-symbolic",
        ),
        (
            "Sistema",
            "computer-symbolic",
        ),
    ];

    for (section, icon_name) in sections {
        sidebar.append(
            &sidebar_row(section, icon_name),
        );
    }

    sidebar.add_css_class(
        "navigation-sidebar",
    );

    let stack = Stack::builder()
        .hexpand(true)
        .vexpand(true)
        .transition_type(
            StackTransitionType::Crossfade,
        )
        .build();

    let dashboard_page =
        build_dashboard_page(state.clone());

    let monitors_page =
        build_monitors_page(
            state,
            &window,
        );

    let audio_page =
        build_audio_page();

    let bluetooth_page =
        build_bluetooth_page();

    let network_page =
        build_network_page();

    let power_page =
        build_power_page();

    let appearance_page =
        build_appearance_page(&window);

    let system_page =
        build_system_page();

    stack.add_named(
        &dashboard_page,
        Some("dashboard"),
    );

    stack.add_named(
        &monitors_page,
        Some("monitors"),
    );

    stack.add_named(
        &audio_page,
        Some("audio"),
    );

    stack.add_named(
        &bluetooth_page,
        Some("bluetooth"),
    );

    stack.add_named(
        &network_page,
        Some("network"),
    );

    stack.add_named(
        &power_page,
        Some("power"),
    );

    stack.add_named(
        &appearance_page,
        Some("appearance"),
    );

    stack.add_named(
        &system_page,
        Some("system"),
    );

    {
        let stack = stack.clone();

        sidebar.connect_row_selected(
            move |_, row| {
                let Some(row) = row else {
                    return;
                };

                let page_name =
                    match row.index() {
                        0 => "dashboard",
                        1 => "monitors",
                        2 => "audio",
                        3 => "bluetooth",
                        4 => "network",
                        5 => "power",
                        6 => "appearance",
                        7 => "system",
                        _ => "dashboard",
                    };

                stack.set_visible_child_name(
                    page_name,
                );
            },
        );
    }

    root.append(&sidebar);
    root.append(&stack);

    window.set_child(Some(&root));

    if let Some(first_row) =
        sidebar.row_at_index(0)
    {
        sidebar.select_row(
            Some(&first_row),
        );
    }

    window.present();
}
