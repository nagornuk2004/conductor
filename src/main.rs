mod engine;
mod gui;

use relm4::RelmApp;

fn main() {
    let app = RelmApp::new("io.github.nagornuk2004.Conductor");
    app.run::<gui::app::AppModel>(());
}
