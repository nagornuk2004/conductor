mod gui;
mod engine;

use relm4::RelmApp;

fn main() {
    let fyp_prototype = RelmApp::new("io.github.nagornuk2004.fyp-prototype");
    fyp_prototype.run::<gui::app::AppModel>(());
}
