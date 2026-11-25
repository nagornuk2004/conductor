mod engine;
mod gui;

use relm4::RelmApp;

fn main() {
    let fyp_prototype = RelmApp::new("io.github.nagornuk2004.FypPrototype");
    fyp_prototype.run::<gui::app::AppModel>(());
}
