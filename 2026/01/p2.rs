use std::collections::HashMap;

#[unsafe(no_mangle)]
extern "Rust" fn challenge_usize(buf: &[u8]) -> usize {
    let mut ids = HashMap::new();

    let buf = unsafe { str::from_utf8_unchecked(buf.get_unchecked(..(buf.len() - 1))) };

    for ln in buf.split('\n') {
        let id: u16 = ln.parse().unwrap();
        *ids.entry(id).or_insert(0) += 1;
    }

    let mut counts = ids.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>();
    counts.sort_unstable_by_key(|&(_, count)| count);
    let [(a, _), (b, _), (c, _), _x @ ..] = &counts[..] else {
        panic!("expected at least 3 diff IDs");
    };

    let (a, b, c): (usize, usize, usize) = ((*a).into(), (*b).into(), (*c).into());
    a * b * c
}
