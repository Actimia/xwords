use std::{fs::File, sync::Arc};

use anyhow::Context;
use fst::{IntoStreamer, Map};
use memmap::Mmap;
use regex_automata::dense;

pub struct Dictionary {
    dict: Map<Mmap>,
}

impl Dictionary {
    pub fn new() -> anyhow::Result<Arc<Self>> {
        let file = File::open("dict_freq.fst").context("dict_freq.fst could not be opened")?;
        // SAFETY: this is only safe if the mmap'ed file is not modified elsewhere for the execution of the program.
        let mmap = unsafe { Mmap::map(&file).context("dict_freq.fst could not be mmap'ed") }?;
        Ok(Arc::new(Self {
            dict: Map::new(mmap).context("dict_freq.fst is not a valid FST")?,
        }))
    }

    pub fn lookup_with_freq(&self, regex: &str) -> anyhow::Result<Vec<(String, u64)>> {
        let automaton = dense::Builder::new()
            .anchored(true)
            .build(regex)
            .context("regex construction failed")?;
        let mut result = self.dict.search(&automaton).into_stream().into_str_vec()?;

        result.sort_by_key(|(_, freq)| *freq);

        Ok(result)
    }
}
