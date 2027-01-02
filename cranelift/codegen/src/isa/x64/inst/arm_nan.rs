//! The unlikely part of `MInst.ArmNan`: choosing the NaN AArch64 would return.

use super::*;
use crate::isa::x64::lower::isle::generated_code::ArmNanRule;
use alloc::vec::Vec;
use asm::inst::*;
use asm::{Amode, AmodeOffsetPlusKnownOffset, AsReg, XmmMem};

const RSP: u8 = asm::gpr::enc::RSP;
const SLOT: i32 = 16;
const RETURN_ADDRESS: i32 = 8;
const UNORDERED: u8 = 3;

/// Registers by their hardware encoding.
#[derive(Clone, Debug)]
struct Encoded;

impl asm::Registers for Encoded {
    type ReadGpr = u8;
    type ReadWriteGpr = u8;
    type WriteGpr = u8;
    type ReadXmm = u8;
    type ReadWriteXmm = u8;
    type WriteXmm = u8;
}

/// One shared routine of a function.
pub(crate) type ArmNanRoutine = (ArmNanRule, OperandSize);

/// How many slots [`routine`] takes at the top of the caller's stack. The first is the result,
/// replaced in place, and the others are the operands in order of priority.
fn slots(rule: ArmNanRule) -> i32 {
    match rule {
        ArmNanRule::Operands | ArmNanRule::Number => 3,
        ArmNanRule::Fused | ArmNanRule::FusedNegated => 4,
    }
}

fn stack<R: AsReg>(offset: i32) -> Amode<R> {
    Amode::ImmReg {
        base: R::new(RSP),
        simm32: AmodeOffsetPlusKnownOffset {
            simm32: offset.into(),
            offset: None,
        },
        trap: None,
    }
}

fn load(code: &mut Vec<u8>, to: u8, offset: i32) {
    vmovups_a::<Encoded>::new(to, XmmMem::Mem(stack(offset))).encode(code);
}

fn store(code: &mut Vec<u8>, from: u8, offset: i32) {
    vmovups_b::<Encoded>::new(XmmMem::Mem(stack(offset)), from).encode(code);
}

fn move_stack(code: &mut Vec<u8>, by: i32) {
    lea_rm64::<Encoded>::new(RSP, stack::<u8>(by)).encode(code);
}

/// Where an operand is, relative to the stack pointer of the instruction.
#[derive(Clone, Copy)]
pub(crate) enum Operand {
    Register(u8),
    Stack(i32),
}

/// Code that has `routine` correct `dst`, which holds the result, and returns to `resume`.
/// `operands` are in order of priority.
pub(crate) fn call_routine(
    routine: MachLabel,
    dst: u8,
    operands: &[Operand],
    resume: MachLabel,
) -> (Vec<u8>, [(CodeOffset, MachLabel, LabelUse); 2]) {
    const DISPLACEMENT: usize = 4;
    let code = &mut Vec::new();
    let frame = SLOT * (1 + operands.len() as i32);
    move_stack(code, -frame);
    store(code, dst, 0);
    for (&operand, slot) in operands.iter().zip(1..) {
        let reg = match operand {
            Operand::Register(reg) => reg,
            Operand::Stack(offset) => {
                load(code, dst, frame + offset);
                dst
            }
        };
        store(code, reg, SLOT * slot);
    }
    let branch_to = |code: &mut Vec<u8>, target| {
        let at = (code.len() - DISPLACEMENT) as CodeOffset;
        (at, target, LabelUse::JmpRel32)
    };
    call_d::new(0i32).encode(code);
    let call = branch_to(code, routine);
    load(code, dst, 0);
    move_stack(code, frame);
    jmp_d32::new(0i32).encode(code);
    let jump = branch_to(code, resume);
    (core::mem::take(code), [call, jump])
}

/// Emits operations on whole vectors of one lane size.
struct Routine {
    code: Vec<u8>,
    size: OperandSize,
}

impl Routine {
    fn by_size(&mut self, single: impl FnOnce(&mut Vec<u8>), double: impl FnOnce(&mut Vec<u8>)) {
        match self.size {
            OperandSize::Size32 => single(&mut self.code),
            OperandSize::Size64 => double(&mut self.code),
            _ => unreachable!(),
        }
    }

    fn lane_bits(&self) -> u8 {
        self.size.to_bits()
    }

    /// The bits above the fraction: the sign and the exponent.
    fn high_bits(&self) -> u8 {
        match self.size {
            OperandSize::Size32 => 9,
            _ => 12,
        }
    }

    fn shift_left(&mut self, dst: u8, src: u8, by: u8) {
        self.by_size(
            |code| vpslld_d::<Encoded>::new(dst, src, by).encode(code),
            |code| vpsllq_d::<Encoded>::new(dst, src, by).encode(code),
        );
    }

    /// Set the `count` bits of each lane that start at `from`.
    fn ones(&mut self, dst: u8, from: u8, count: u8) {
        vpcmpeqd_b::<Encoded>::new(dst, dst, dst).encode(&mut self.code);
        let unwanted = self.lane_bits() - count;
        self.by_size(
            |code| vpsrld_d::<Encoded>::new(dst, dst, unwanted).encode(code),
            |code| vpsrlq_d::<Encoded>::new(dst, dst, unwanted).encode(code),
        );
        self.shift_left(dst, dst, from);
    }

    fn unordered(&mut self, dst: u8, a: u8, b: u8) {
        self.by_size(
            |code| vcmpps_b::<Encoded>::new(dst, a, b, UNORDERED).encode(code),
            |code| vcmppd_b::<Encoded>::new(dst, a, b, UNORDERED).encode(code),
        );
    }

    /// `dst = mask ? yes : dst`, by the sign of each lane of `mask`.
    fn replace(&mut self, dst: u8, yes: u8, mask: u8) {
        self.by_size(
            |code| vblendvps_rvmr::<Encoded>::new(dst, dst, yes, mask).encode(code),
            |code| vblendvpd_rvmr::<Encoded>::new(dst, dst, yes, mask).encode(code),
        );
    }

    fn multiply(&mut self, dst: u8, a: u8, b: u8) {
        self.by_size(
            |code| vmulps_b::<Encoded>::new(dst, a, b).encode(code),
            |code| vmulpd_b::<Encoded>::new(dst, a, b).encode(code),
        );
    }

    fn or(&mut self, dst: u8, a: u8, b: u8) {
        vorps_b::<Encoded>::new(dst, a, b).encode(&mut self.code);
    }

    fn xor(&mut self, dst: u8, a: u8, b: u8) {
        vxorps_b::<Encoded>::new(dst, a, b).encode(&mut self.code);
    }

    fn and_not(&mut self, dst: u8, a: u8, not: u8) {
        vandnps_b::<Encoded>::new(dst, not, a).encode(&mut self.code);
    }
}

/// A routine that corrects the lanes of a result, in the slots that [`slots`] describes. It
/// preserves every register.
pub(crate) fn routine((rule, size): ArmNanRoutine) -> Vec<u8> {
    const NAN: u8 = 0;
    const QUIET: u8 = 1;
    const MASK: u8 = 2;
    const OTHER: u8 = 3;
    const FIRST: u8 = 4;
    const LAST: u8 = 6;
    const SAVED: i32 = LAST as i32 + 1;

    let r = &mut Routine {
        code: Vec::new(),
        size,
    };
    move_stack(&mut r.code, -SLOT * SAVED);
    for reg in 0..=LAST {
        store(&mut r.code, reg, SLOT * i32::from(reg));
    }
    let result = SLOT * SAVED + RETURN_ADDRESS;
    let operands = FIRST..FIRST + slots(rule) as u8 - 1;
    for (reg, slot) in operands.clone().zip(1..) {
        load(&mut r.code, reg, result + SLOT * slot);
    }
    let (x, y) = (operands.end - 2, operands.end - 1);
    if rule == ArmNanRule::FusedNegated {
        r.ones(MASK, r.lane_bits() - 1, 1);
        r.xor(x, x, MASK);
    }

    let quiet_bit = r.lane_bits() - r.high_bits() - 1;
    r.ones(QUIET, quiet_bit, 1);
    // The default NaN: the exponent and the quiet bit.
    r.ones(NAN, quiet_bit, r.high_bits());
    for input in operands.clone().rev() {
        r.unordered(MASK, input, input);
        r.replace(NAN, input, MASK);
    }
    match rule {
        ArmNanRule::Operands => {}
        ArmNanRule::Number => {
            r.unordered(MASK, x, x);
            vmovaps_a::<Encoded>::new(OTHER, x).encode(&mut r.code);
            r.replace(OTHER, y, MASK);
            // Only one of them is a NaN.
            let lone = LAST;
            r.unordered(lone, y, y);
            r.xor(MASK, MASK, lone);
            r.replace(NAN, OTHER, MASK);
        }
        ArmNanRule::Fused | ArmNanRule::FusedNegated => {
            // The product of an infinity and a zero.
            r.multiply(MASK, x, y);
            r.unordered(MASK, MASK, MASK);
            r.unordered(OTHER, x, y);
            r.and_not(MASK, MASK, OTHER);
            r.ones(OTHER, quiet_bit, r.high_bits());
            r.replace(NAN, OTHER, MASK);
        }
    }
    for input in operands.clone().rev() {
        r.unordered(MASK, input, input);
        // The quiet bit in place of the sign.
        r.shift_left(OTHER, input, r.high_bits());
        r.and_not(MASK, MASK, OTHER);
        r.or(OTHER, input, QUIET);
        r.replace(NAN, OTHER, MASK);
    }

    // A lesser or greater is not always a NaN when an operand is.
    r.unordered(MASK, x, y);
    load(&mut r.code, OTHER, result);
    r.unordered(QUIET, OTHER, OTHER);
    r.or(MASK, MASK, QUIET);
    r.replace(OTHER, NAN, MASK);
    store(&mut r.code, OTHER, result);

    for reg in 0..=LAST {
        load(&mut r.code, reg, SLOT * i32::from(reg));
    }
    move_stack(&mut r.code, SLOT * SAVED);
    ret_zo::new().encode(&mut r.code);
    core::mem::take(&mut r.code)
}
