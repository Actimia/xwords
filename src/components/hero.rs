use dioxus::prelude::*;
use dioxus_desktop::window;
use xwords::{Crossword, Game, Mode};

use crate::components::xword::MaybeEditable;

#[component]
pub fn Hero(game: Signal<Game>) -> Element {
    let mut new_size = use_signal(|| (7, 7));

    let onchange_title = move |ev: Event<FormData>| game.write().xword.title = ev.value();

    let onchange_file = move |ev: Event<FormData>| async move {
        let files = ev.files();
        // TODO: replace with ?
        if let Some(file) = files.first()
            && let Ok(str) = file.read_string().await
            && let Ok(xword) = serde_json::from_str(&str)
        {
            *game.write() = Game::new(xword);
        }
    };

    let onchange_symmetry = move |ev: Event<FormData>| {
        game.write().symmetry = ev.value().parse().expect("infallible");
    };

    rsx! {
        div {
            class: "hero",
            onclick: |e| e.stop_propagation(),
            div {
                class: "controls",
                label {
                    class: "btn",
                    "Load XWord",
                    input {
                        type: "file",
                        accept: ".json",
                        onchange: onchange_file
                    }
                }
                button {
                    class: "btn",
                    onclick: move |_| {
                        let size = new_size.read();
                        let mut g = Game::new(Crossword::new(size.0, size.1));
                        g.set_mode(Mode::Construct);
                        game.set(g);
                    },
                    "New XWord",
                }
                div {
                    class: "size",
                    label {
                        "Width: ",
                        input {
                            type: "number",
                            onchange: move |ev| {
                                if let Ok(x) = ev.value().parse() {
                                    new_size.write().0 = x
                                }
                            },
                            value: new_size.read().0
                        }
                    }
                    label {
                        "Height: ",
                        input {
                            type: "number",
                            onchange: move |ev| {
                                if let Ok(y) = ev.value().parse() {
                                    new_size.write().1 = y
                                }
                            },
                            value: new_size.read().1
                        }
                    }
                }
            }
            div {
                class: "title",
                h1 { "XWords"}
                MaybeEditable {
                    editable: game.read().construct(),
                    onchange: onchange_title,
                    value: &game.read().xword.title
                }
            }
            div {
                class: "controls right",
                {game.read().construct().then(|| {
                    rsx! {
                        div {
                            class: "symmetry",
                            "Block Symmetry: "
                            select {
                                onchange: onchange_symmetry,
                                value: game.read().symmetry.value(),
                                option {
                                    value: "",
                                    "None"
                                }
                                option {
                                    value: "radial",
                                    "Radial (+)"
                                }
                                option {
                                    value: "horiz",
                                    "Horizontal (|)"
                                }
                                option {
                                    value: "vert",
                                    "Vertical (-)"
                                }
                                option {
                                    value: "major",
                                    "Major Diagonal (\\)"
                                }
                                option {
                                    value: "minor",
                                    "Minor Diagonal (/)"
                                }
                            }
                        }
                    }
                })}
                button {
                    class: "btn",
                    onclick: move |_| game.write().toggle_mode(),
                    "Mode:"
                    span { class: "value", "{game.read().mode()}" }
                }
                button {
                    class: "btn",
                    onclick: |_| window().print(),
                    "Print"
                }
            }
        }
    }
}
