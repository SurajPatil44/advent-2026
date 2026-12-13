use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use utils::Content;

fn main() {
    let mut args = std::env::args();
    let _pgm_name = args.next();
    let fname = args.next().unwrap_or("sample.txt".to_string());
    #[allow(unused_mut)]
    let mut reader = Content::read_from_file(&fname);

    let mut freq = HashMap::new();
    for line in reader {
        let id = line.trim().parse::<u32>().unwrap();
        //dbg!(id);
        *freq.entry(id).or_insert(0) += 1;
    }

    let mut counts = BinaryHeap::new();
    for (k, v) in freq.iter() {
        // dbg!(k, v);
        counts.push((v, k));
    }

    let mut solution1 = 1;
    for i in 0..3 {
        solution1 *= counts.pop().unwrap().1;
    }

    //counts.clear();
    let mut counts2 = BinaryHeap::new();
    for (k, v) in freq.iter() {
        counts2.push(Reverse((v, k)));
    }

    let mut solution2 = 1;
    for _ in 0..3 {
        solution2 *= counts2.pop().unwrap().0 .1;
    }
    dbg!(solution1);
    dbg!(solution2);
}
