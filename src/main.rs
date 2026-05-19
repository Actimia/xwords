// The dioxus prelude contains a ton of common items used in dioxus apps. It's a good idea to import wherever you
// need dioxus
use dioxus::prelude::*;

use components::Hero;
use xwords_dx::Crossword;

use crate::components::XWord;

mod components;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/style/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut xword = use_signal(|| Crossword::new(5, 5));

    xword.with_mut(|xword| {
        xword.toggle_block();
        xword.set_cursor(1, 0);
        xword.toggle_block();
        xword.set_cursor(0, 1);
        xword.toggle_block();
        xword.set_cursor(4, 2);
        xword.toggle_block();
        xword.set_cursor(2, 2);

        xword
            .across_clues
            .insert(6, "Hawker state college town".into());
        xword.set_letter('E');
        xword.set_letter('S');
        xword.set_cursor(2, 2)
    });

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }


        Hero {}

        XWord { xword }

    }
}
