use std::rc::Rc;

use dioxus::prelude::*;
use xwords::{CrosswordStats, Direction, Game, Tile, dictionary::Dictionary};

use crate::components::Hero;

#[component]
pub fn XWord(game: Signal<Game>) -> Element {
    let dictionary = use_signal(|| Dictionary::new().unwrap());
    let mut input_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let onkeydown = move |ev: Event<KeyboardData>| {
        ev.prevent_default();
        let mut xword = game.write();
        match ev.key() {
            Key::ArrowUp => xword.move_cursor((0, -1)),
            Key::ArrowDown => xword.move_cursor((0, 1)),
            Key::ArrowLeft => xword.move_cursor((-1, 0)),
            Key::ArrowRight => xword.move_cursor((1, 0)),
            Key::Backspace => xword.clear_letter(),
            Key::Escape => xword.toggle_block(),
            Key::Tab if ev.modifiers().shift() => {
                xword.go_to_previous_word();
            }
            Key::Enter | Key::Tab => {
                xword.go_to_next_word();
            }
            Key::Character(x) if x == "f" && ev.modifiers().ctrl() => xword
                .print_suggestions(dictionary.read().clone())
                .expect("trust me bro"),
            Key::Character(x) if x == "e" && ev.modifiers().ctrl() => xword.toggle_mode(),
            Key::Character(x) if x == "s" && ev.modifiers().ctrl() => xword.save_game(),
            Key::Character(x) if x == " " => xword.toggle_direction(),
            Key::Character(x) => xword.set_letter(x.chars().next().unwrap()),
            _ => {}
        };
    };

    rsx! {
        div {
            class: "wrapper",
            onclick: move |_| async move {
                if let Some(x) = input_el.read().clone() {
                    let _ = x.set_focus(true).await;
                }
            },
            Hero { game }
            div {
                class: "crossword",
                Grid { game }
                div {
                    class: "clues",
                    Clues { game, dir: Direction::Across, input: input_el }
                    Clues { game, dir: Direction::Down, input: input_el }
                }
            }
            input {
                id: "input",
                class: "hidden",
                onkeydown,
                onmounted: move |cx| *input_el.write() = Some(cx.data()),
                value: ""
            }
            {game.read().is_solved().then_some("Solved!")}
            {game.read().construct().then(|| rsx! {
                Stats { game }
            })}
        }
    }
}

#[component]
fn Clues(game: Signal<Game>, dir: Direction, input: Signal<Option<Rc<MountedData>>>) -> Element {
    let g = game.read();
    let active = g.active_word();
    let solved = g.solved_clues(dir);

    let onclick = move |num: usize| {
        move |ev: Event<MouseData>| async move {
            ev.prevent_default();
            ev.stop_propagation();
            game.write().move_to_word(dir, num);
            if game.read().solve()
                && let Some(x) = input.read().clone()
            {
                let _ = x.set_focus(true).await;
            }
        }
    };

    let onchange = move |num: usize| {
        move |ev: Event<FormData>| {
            game.write().xword.set_clue(dir, num, ev.value());
        }
    };

    rsx! {
        div {
            class: "col",
            h2 { "{dir}" }
            {g.xword.clues(dir).iter().map(|(&num, clue)| {
                let mut class = vec!["clue"];
                if Some((num, dir)) == active {
                    class.push("active");
                }
                if solved.contains(&num) {
                    class.push("solved");
                }
                let class = class.join(" ");

                rsx!{
                    div {
                        class,
                        onclick: onclick(num),
                        span {
                            class: "number",
                            "{num}"
                        }
                        MaybeEditable {
                            editable: game.read().construct(),
                            onchange: onchange(num),
                            value: "{clue}"
                        }
                    }
                }}
            )}
        }
    }
}

#[component]
fn Grid(game: Signal<Game>) -> Element {
    let g = game.read();
    let word = g.word_cells();
    let word_len = word.len();
    let current_clue = g.current_clue();
    let width = g.xword.width();
    let height = g.xword.height();
    rsx! {
        div {
            style: "--width: {width}; --height: {height};",
            div {
                class: "grid",
                {g.cells().map(|(x, y, &tile)| {
                    let word = word.contains(&(x, y));
                    rsx! { Cell { game, tile, x, y, word } }
                })},
            }
            {current_clue.map(|(num, dir, clue)| {
                rsx!{
                    div {
                        class: "current",
                        span {
                            class: "num",
                            "{num}{dir:1}"
                        }
                        span {
                            class: "clue",
                            "{clue}"
                        }
                        span {
                            class: "length",
                            "({word_len})"
                        }
                    }
                }
            })}
        }
    }
}

#[component]
fn Cell(game: Signal<Game>, tile: Tile, x: usize, y: usize, word: bool) -> Element {
    let clue = game.read().xword.get_clue_number(x, y);
    let mut classes = vec!["tile"];
    if let Tile::Block = tile {
        classes.push("block");
    }
    if game.read().cursor() == (x, y) {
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
            onclick: move |_| game.write().set_cursor_click(x, y),
            class: classes.join(" "),
            { clue.map(|x| rsx!{ span{ class: "clue", "{x}" }}) }
            { letter }
        },
    }
}

#[component]
pub fn Stats(game: Signal<Game>) -> Element {
    let CrosswordStats {
        word_lengths,
        num_blocks,
        num_cells,
        ..
    } = game.with(|xs| CrosswordStats::compute(&xs.xword));

    fn bar(size: usize) -> String {
        "▇".repeat(size)
    }

    rsx! {
        div {
            class: "stats",
            div {
                h4 {
                    "Word Lengths",
                }
                ul {
                    {word_lengths.iter().map(|(i, &x)| rsx!{
                        li {
                            span {
                                class: "number",
                                "{i}"
                            },
                            "{bar(x)} {x}"
                        }
                    })}
                }

                div {
                    strong {
                        "# Blocks: "
                    }
                    "{num_blocks} / {num_cells} ({100.0 * num_blocks as f64 / num_cells as f64:.1}%)"
                }
            }
        }
    }
}

#[component]
pub fn MaybeEditable(
    editable: bool,
    onchange: EventHandler<Event<FormData>>,
    value: String,
) -> Element {
    if editable {
        rsx! {
            textarea {
                class: "editable",
                onchange,
                value
            }
        }
    } else {
        rsx! {
            span {
                class: "editable",
                "{value}"
            }
        }
    }
}
