use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufRead, BufReader, BufWriter},
};

use anyhow::Context;
use fst::MapBuilder;

fn main() -> anyhow::Result<()> {
    let dict = BufReader::new(File::open("./dicts/dict_freq.txt").context("open dict_freq.txt")?);

    let mut sorted: BTreeMap<String, u64> = BTreeMap::default();
    for line in dict.lines() {
        let line = line?;
        if let Some((word, freq)) = line.rsplit_once(" ") {
            let word = normalize(word);
            let freq: u64 = freq.parse()?;
            if word.len() < 3 || freq < 300 {
                // these are almost all non-english words, misspellings, or very rare variants
                continue;
            }
            *sorted.entry(word).or_default() += freq;
        } else {
            eprintln!("'{line}' could not be parsed");
        }
    }

    sorted
        .iter()
        .take(100)
        .for_each(|(w, f)| println!("{w}: {f}"));

    let out = BufWriter::new(File::create("./dict_freq.fst").context("create dict_freq.fst")?);
    let mut map = MapBuilder::new(out).context("create MapBuilder")?;
    let mut count = 0;

    for (word, freq) in sorted.into_iter() {
        map.insert(word, freq)?;
        count += 1;
    }

    map.finish().context("map finish")?;
    println!("{count} words written to fst");
    Ok(())
}

fn normalize(word: &str) -> String {
    let word = word.trim().to_lowercase();
    word.to_lowercase()
        .chars()
        .flat_map(|c| match c {
            a @ 'a'..='z' => Some(a),
            'é' | 'è' | 'ë' | 'ê' => Some('e'),
            'å' | 'ä' | 'á' | 'à' | 'â' => Some('a'),
            'ö' | 'ø' | 'ô' => Some('o'),
            'ü' => Some('u'),
            'ñ' => Some('n'),
            'ç' => Some('c'),
            'ß' => Some('s'),
            'í' | 'ì' | 'ï' | 'î' => Some('i'),
            _ => None,
        })
        .collect()
}
