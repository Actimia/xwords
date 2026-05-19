use dioxus::prelude::*;
use xwords_dx::{Crossword, Direction, Tile};

#[component]
pub fn XWord(xword: Signal<Crossword>) -> Element {
    let onkeydown = move |ev: Event<KeyboardData>| {
        ev.prevent_default();
        match ev.key() {
            Key::ArrowUp => xword.write().move_cursor((0, -1)),
            Key::ArrowDown => xword.write().move_cursor((0, 1)),
            Key::ArrowLeft => xword.write().move_cursor((-1, 0)),
            Key::ArrowRight => xword.write().move_cursor((1, 0)),
            Key::Backspace => xword.write().clear_letter(),
            Key::Escape => xword.write().toggle_block(),
            Key::Tab if ev.modifiers().shift() => {
                xword.write().go_to_previous_word();
            }
            Key::Enter | Key::Tab => {
                xword.write().go_to_next_word();
            }
            Key::Character(x) if x == " " => xword.write().toggle_direction(),
            Key::Character(x) => xword.write().set_letter(x.chars().next().unwrap()),
            _ => {}
        };
    };

    rsx! {
        div {
            class: "crossword",
            Grid { xword }
            Clues { xword }
        }
        input {
            class: "hidden",
            onkeydown,
            value: ""
        }
    }
}

#[component]
fn Clues(xword: Signal<Crossword>) -> Element {
    let active = xword.read().active_word();

    let oninputacross = move |num: usize| {
        move |ev: Event<FormData>| {
            xword.write().across_clues.insert(num, ev.value());
        }
    };
    let oninputdown = move |num: usize| {
        move |ev: Event<FormData>| {
            xword.write().down_clues.insert(num, ev.value());
        }
    };

    rsx! {
        div {
            class: "clues",
            div {
                class: "col",
                h2 { "Across" }
                {xword.read().across_clues.iter().map(|(num, clue)| {
                    let class = if Some((*num, Direction::Across)) == active {
                        "clue active"
                    } else {
                        "clue"
                    };

                    rsx!{
                        div {
                            class,
                            span {
                                class: "number",
                                "{num}"
                            }
                            input {
                                value: "{clue}",
                                oninput: oninputacross(*num)
                            }
                        }
                    }}
                )}
            }
            div {
                class: "col",
                h2 { "Down" }
                {xword.read().down_clues.iter().map(|(num, clue)| {
                    let class = if Some((*num, Direction::Down)) == active {
                        "clue active"
                    } else {
                        "clue"
                    };
                    rsx!{
                        div {
                            class,
                            span {
                                class: "number",
                                "{num}"
                            }
                            input {
                                value: "{clue}",
                                oninput: oninputdown(*num)
                            }
                        }
                    }
                })
                }
            }
        }
    }
}

#[component]
fn Grid(xword: Signal<Crossword>) -> Element {
    let word = xword.with(|xc| xc.word_cells());
    let current_clue = xword.read().current_clue();
    rsx! {
        div {
            div {
                class: "grid",
                {xword.read().grid.cells().map(|(x, y, tile)| {
                    let word = word.contains(&(x, y));
                    rsx! { Cell { xword, tile: *tile, x, y, word } }
                })},
            }
            {current_clue.map(|(num, dir, clue)| {
                let dir = match dir {
                    Direction::Across => "A",
                    Direction::Down => "D",
                };
                rsx!{
                    div {
                        class: "current",
                        span {
                            class: "num",
                            "{num}{dir}"
                        }
                        "{clue}"
                    }
                }
            })}
        }
    }
}

#[component]
fn Cell(xword: Signal<Crossword>, tile: Tile, x: usize, y: usize, word: bool) -> Element {
    let clue = xword.read().get_clue_number(x, y);
    let mut classes = vec!["tile"];
    if let Tile::Block = tile {
        classes.push("block");
    }
    if xword.read().cursor() == (x, y) {
        classes.push("cursor")
    }
    if word {
        classes.push("word")
    }
    let letter = match tile {
        Tile::Letter(l) => Some(format!("{l}")),
        _ => None,
    };
    rsx! {
        div {
            onclick: move |_| xword.write().set_cursor_click(x, y),
            class: classes.join(" "),
            { clue.map(|x| rsx!{ span{ class: "clue", "{x}" }}) }
            { letter }
        },
    }
}
