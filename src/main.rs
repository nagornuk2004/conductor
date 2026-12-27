mod engine;
mod gui;

use std::rc::Rc;

use relm4::RelmApp;

use crate::engine::catalog::Section;

const CATALOG: &str = include_str!("../assets/catalog.ron");

fn main() {
    let catalog: Vec<Section> = ron::from_str(CATALOG).expect("Failed to parse catalog");
    let app = RelmApp::new("io.github.nagornuk2004.Conductor");
    app.run::<gui::app::AppModel>(Rc::new(catalog));
}
