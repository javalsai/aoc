fn maxn<'a, const N: usize>(it: impl IntoIterator<Item = &'a (u16, u16)> + Clone) -> [u16; N] {
    let mut prev_max = u16::MAX;
    let mut arr = [0; N];

    for max in &mut arr {
        (*max, prev_max) = it
            .clone()
            .into_iter()
            .copied()
            .filter(|&(_, count)| count < prev_max)
            .max_by_key(|&(_, count)| count)
            .unwrap();
    }

    arr
}

#[unsafe(no_mangle)]
extern "Rust" fn challenge_usize(buf: &[u8]) -> usize {
    let mut ids = [0u16; u16::MAX as usize];

    let buf = unsafe { str::from_utf8_unchecked(buf.get_unchecked(..(buf.len() - 1))) };

    for ln in buf.split('\n') {
        let id: u16 = ln.parse().unwrap();
        ids[id as usize] += 1;
    }

    let counts = ids
        .iter()
        .zip(0u16..)
        .map(|(&v, k)| (k, v))
        .collect::<Vec<_>>();
    let [a, b, c] = maxn(&counts[..]);

    let (a, b, c): (usize, usize, usize) = (a.into(), b.into(), c.into());
    a * b * c
}
