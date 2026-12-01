fn maxn<const N: usize>(it: impl IntoIterator<Item = (u16, u16)>) -> [u16; N] {
    let mut arr = [(0u16, u16::MIN); N];

    for elem in it {
        if arr.iter().any(|&(_, count)| count < elem.1) {
            // meh
            *arr.first_mut().unwrap() = elem;
            arr.sort_unstable_by_key(|&(_, count)| count);
        }
    }

    arr.map(|(k, _count)| k)
}

#[unsafe(no_mangle)]
extern "Rust" fn challenge_usize(buf: &[u8]) -> usize {
    let mut ids = [u16::MIN; u16::MAX as usize];

    let buf = unsafe { str::from_utf8_unchecked(buf.get_unchecked(..(buf.len() - 1))) };

    for ln in buf.split('\n') {
        let id: u16 = ln.parse().unwrap();
        ids[id as usize] += 1;
    }

    let [a, b, c]: [usize; 3] = maxn((0u16..).zip(ids)).map(Into::into);

    a * b * c
}
