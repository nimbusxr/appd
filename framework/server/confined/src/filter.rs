//! Which system calls a program is left with, as the small program the kernel runs before each of
//! them (seccomp, classic BPF). What is not on the list does not exist for it: the answer is ENOSYS,
//! what a kernel says that has no such call, so that a library that tries a newer one falls back.

/// One instruction, as the kernel has it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub code: u16,
    pub yes: u8,
    pub no: u8,
    pub k: u32,
}

/// A call that is let through, and what must hold for an argument of it (its lower half).
#[derive(Clone, Debug)]
pub enum Rule {
    Any(u32),
    /// The argument is one of these.
    One(u32, u8, Vec<u32>),
    /// The argument has none of these bits.
    Without(u32, u8, u32),
}

const LOAD: u16 = 0x20; // a word of what is known of the call
const JEQ: u16 = 0x15;
const JGE: u16 = 0x35;
const JSET: u16 = 0x45;
const SAY: u16 = 0x06;
const ALLOW: u32 = 0x7fff_0000;
const KILL: u32 = 0x8000_0000;
const ERRNO: u32 = 0x0005_0000;
const EPERM: u32 = 1;
const ENOSYS: u32 = 38;
/// Where in what is known the number of the call, the kind of processor and the arguments are.
const NUMBER: u32 = 0;
const KIND: u32 = 4;
const ARGUMENTS: u32 = 16;

/// `kind`: the processor whose numbers these are; a program that makes calls as another would is
/// ended.
pub fn filter(kind: u32, rules: &[Rule]) -> Vec<Step> {
    let step = |code, k, yes, no| Step { code, yes, no, k };
    let mut all = vec![step(LOAD, KIND, 0, 0), step(JEQ, kind, 1, 0), step(SAY, KILL, 0, 0), step(LOAD, NUMBER, 0, 0)];
    // On x86-64, the same calls once more under other numbers.
    all.extend([step(JGE, 0x4000_0000, 0, 1), step(SAY, ERRNO | ENOSYS, 0, 0)]);
    for rule in rules {
        match rule {
            Rule::Any(call) => all.extend([step(JEQ, *call, 0, 1), step(SAY, ALLOW, 0, 0)]),
            Rule::One(call, at, these) => {
                let n = these.len() as u8;
                all.extend([step(JEQ, *call, 0, n + 3), step(LOAD, ARGUMENTS + 8 * u32::from(*at), 0, 0)]);
                all.extend(these.iter().enumerate().map(|(i, one)| step(JEQ, *one, n - i as u8, 0)));
                all.extend([step(SAY, ERRNO | EPERM, 0, 0), step(SAY, ALLOW, 0, 0)]);
            }
            Rule::Without(call, at, bits) => all.extend([
                step(JEQ, *call, 0, 4),
                step(LOAD, ARGUMENTS + 8 * u32::from(*at), 0, 0),
                step(JSET, *bits, 0, 1),
                step(SAY, ERRNO | EPERM, 0, 0),
                step(SAY, ALLOW, 0, 0),
            ]),
        }
    }
    all.push(step(SAY, ERRNO | ENOSYS, 0, 0));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the kernel does with it.
    fn ask(filter: &[Step], kind: u32, call: u32, arguments: [u64; 6]) -> u32 {
        let (mut at, mut a) = (0usize, 0u32);
        loop {
            let s = filter[at];
            at += 1;
            let jump = |yes: bool| if yes { s.yes as usize } else { s.no as usize };
            match s.code {
                LOAD if s.k == NUMBER => a = call,
                LOAD if s.k == KIND => a = kind,
                LOAD => a = arguments[((s.k - ARGUMENTS) / 8) as usize] as u32,
                JEQ => at += jump(a == s.k),
                JGE => at += jump(a >= s.k),
                JSET => at += jump(a & s.k != 0),
                SAY => return s.k,
                other => panic!("no such step: {other:#x}"),
            }
        }
    }

    #[test]
    fn what_is_on_the_list_is_let_through_and_nothing_else_exists() {
        let f = filter(7, &[Rule::Any(1), Rule::One(2, 0, vec![10, 11, 12]), Rule::Without(3, 1, 0b1100), Rule::Any(4)]);
        let of = |call, a: u64, b: u64| ask(&f, 7, call, [a, b, 0, 0, 0, 0]);
        assert_eq!((of(1, 0, 0), of(4, 0, 0)), (ALLOW, ALLOW));
        assert_eq!((of(5, 0, 0), of(0, 0, 0)), (ERRNO | ENOSYS, ERRNO | ENOSYS));
        for one in [10, 11, 12] {
            assert_eq!(of(2, one, 0), ALLOW);
        }
        assert_eq!((of(2, 9, 0), of(2, 13, 0)), (ERRNO | EPERM, ERRNO | EPERM));
        assert_eq!((of(3, 0, 0b0011), of(3, 0, 0b0100), of(3, 0, 0b1011)), (ALLOW, ERRNO | EPERM, ERRNO | EPERM));
    }

    #[test]
    fn calls_as_another_processor_makes_them_end_the_program() {
        let f = filter(7, &[Rule::Any(1)]);
        assert_eq!(ask(&f, 8, 1, [0; 6]), KILL);
        assert_eq!(ask(&f, 7, 0x4000_0001, [0; 6]), ERRNO | ENOSYS);
    }
}
