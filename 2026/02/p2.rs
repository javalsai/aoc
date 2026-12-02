#[allow(dead_code)]
#[repr(u8)]
#[derive(Clone, Copy)]
enum Instruction {
    Red = b'r',
    Orange = b'o',
    Yellow = b'y',
    Green = b'g',
    Blue = b'b',
    Violet = b'v',
}

// i could try to convey ranges better here but I think LLVM already does the same of a theoretical
// range return
impl Instruction {
    pub const COUNT: usize = 6;

    pub const fn relpos(self) -> i8 {
        match self {
            Instruction::Red => 0,
            Instruction::Orange => 1,
            Instruction::Yellow => 2,
            Instruction::Green => 3,
            Instruction::Blue => 4,
            Instruction::Violet => 5,
        }
    }

    pub const fn would_walk(self, to: Self) -> u8 {
        let distance = (self.relpos() as u8 + 6 - to as u8) % 6;
        if distance == 0 { 6 } else { distance }
    }
}

#[unsafe(no_mangle)]
extern "Rust" fn challenge_usize(buf: &[u8]) -> usize {
    let mut chbuf_counts = [0u32; u8::MAX as usize + 1];

    // maaaaaaaaaaaaaaaaaybe letting llvm know only some indeces can be used will optimize some
    // things
    let buf = unsafe { str::from_utf8_unchecked(buf.get_unchecked(..(buf.len() - 1))) };
    let buf = unsafe { std::mem::transmute::<&[u8], &[Instruction]>(buf.as_bytes()) };

    for ch in buf.iter().map(|&i| i as u8) {
        chbuf_counts[ch as usize] += 1;
    }

    let mut steps = 0usize;

    let mut prev_pos = Instruction::Red;
    for c in [
        Instruction::Red,
        Instruction::Violet,
        Instruction::Blue,
        Instruction::Green,
        Instruction::Yellow,
        Instruction::Orange,
    ] {
        let color_counts = chbuf_counts[c as u8 as usize] as usize;
        if color_counts != 0 {
            steps += c.would_walk(prev_pos) as usize;
            steps += (color_counts - 1) * Instruction::COUNT;
            prev_pos = c;
        }
    }

    steps
}
