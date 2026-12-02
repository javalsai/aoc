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
    let buf = unsafe { str::from_utf8_unchecked(buf.get_unchecked(..(buf.len() - 1))) };
    let buf = unsafe { std::mem::transmute::<&[u8], &[Instruction]>(buf.as_bytes()) };

    let mut steps = 0usize;

    // relative position for each 'rygbv'
    //
    // technically steps % 6, but that slower, unless I can
    // mabe half bake it into the would_walk mod 6 operation
    let mut prev_pos = Instruction::Red;

    for i in buf {
        steps += i.would_walk(prev_pos) as usize;
        prev_pos = *i;
    }

    steps
}
