use std::thread;

fn parse_u16(s: &str) -> u16 {
    let mut total = 0;

    for ch in s.as_bytes() {
        total *= 10;
        total += (ch - b'0') as u16;
    }

    total
}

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

const N_THREADS: usize = 12;

#[unsafe(no_mangle)]
extern "Rust" fn challenge_usize(buf: &[u8]) -> usize {
    let mut lists = [[u16::MIN; u16::MAX as usize]; N_THREADS];

    let buf = unsafe { str::from_utf8_unchecked(buf.get_unchecked(..(buf.len()))) };

    thread::scope(|s| {
        let mut start = 0;

        for (ids, i) in lists.iter_mut().zip(1usize..) {
            let approx_end = buf.len() * i / N_THREADS;
            let end = buf[approx_end..]
                .find('\n')
                .map_or(buf.len(), |n| n + approx_end + 1);

            let thread_slice = &buf[start..end];
            start = end;

            s.spawn(move || {
                for ln in thread_slice[..(thread_slice.len() - 1)].split('\n') {
                    let id: u16 = parse_u16(ln);
                    ids[id as usize] += 1;
                }
            });
        }
    });

    let [a, b, c]: [usize; 3] =
        maxn((0u16..u16::MAX).map(|i| (i, lists.iter().map(|list| list[i as usize]).sum())))
            .map(Into::into);

    a * b * c
}
