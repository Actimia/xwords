// The dioxus prelude contains a ton of common items used in dioxus apps. It's a good idea to import wherever you
// need dioxus
use dioxus::prelude::*;

use xwords::Game;

use crate::components::XWord;

mod components;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/style/main.css");
const DEFAULT_GAME: &str = include_str!("../xwords/mini1.json");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let game = use_signal(|| {
        let xword = serde_json::from_str(DEFAULT_GAME).unwrap();
        Game::new(xword)
    });

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        XWord { game }
    }
}
