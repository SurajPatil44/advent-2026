use std::collections::HashMap;
use utils::Content;

fn main() {
    let mut args = std::env::args();
    let _pgm_name = args.next();
    let fname = args.next().unwrap_or("sample.txt".to_string());
    #[allow(unused_mut)]
    let mut reader = Content::read_from_file(&fname);

    let mut freq: HashMap<u32, usize> = HashMap::new();
    for line in reader {
        let id = line.trim().parse::<u32>().unwrap();
        //dbg!(id);
        *freq.entry(id).or_insert(0) += 1;
    }

    let mut counts: Vec<(usize, u32)> = freq.into_iter().map(|(k, v)| (v, k)).collect();
    counts.sort_unstable();
    let solution1: u64 = counts
        .iter()
        .rev()
        .take(3)
        .map(|&(_, id)| id as u64)
        .product();
    let solution2: u64 = counts.iter().take(3).map(|&(_, id)| id as u64).product();
    dbg!(solution1);
    dbg!(solution2);
}
