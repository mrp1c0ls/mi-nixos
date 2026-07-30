mod commands;
mod model;
mod monitors;
mod ui;

use gtk::Application;
use gtk::prelude::*;

const APP_ID: &str = "mx.qidanetworks.MangoControlCenter";

fn main() {
    let application = Application::builder().application_id(APP_ID).build();

    application.connect_activate(ui::build_ui);
    application.run();
}
