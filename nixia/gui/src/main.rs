mod api;
mod models;
mod ui2;

use gtk4::{prelude::*, Application};

const APP_ID: &str = "mx.minixos.nixia";

fn main() {
    let app = Application::builder().application_id(APP_ID).build();

    app.connect_activate(ui2::build);
    app.run();
}
