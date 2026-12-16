use crate::dsl::{Feature::*, Inst, Location::*};
use crate::dsl::{align, fmt, inst, r, rex, rw, w};

#[rustfmt::skip] // Keeps instructions on a single line.
pub fn list() -> Vec<Inst> {
    vec![
        inst("aesenc", fmt("A", [rw(xmm1), r(align(xmm_m128))]), rex([0x66, 0x0F, 0x38, 0xDC]).r(), (_64b | compat) & aes),
        inst("aesenclast", fmt("A", [rw(xmm1), r(align(xmm_m128))]), rex([0x66, 0x0F, 0x38, 0xDD]).r(), (_64b | compat) & aes),
        inst("aesdec", fmt("A", [rw(xmm1), r(align(xmm_m128))]), rex([0x66, 0x0F, 0x38, 0xDE]).r(), (_64b | compat) & aes),
        inst("aesdeclast", fmt("A", [rw(xmm1), r(align(xmm_m128))]), rex([0x66, 0x0F, 0x38, 0xDF]).r(), (_64b | compat) & aes),
        inst("aesimc", fmt("A", [w(xmm1), r(align(xmm_m128))]), rex([0x66, 0x0F, 0x38, 0xDB]).r(), (_64b | compat) & aes),

        inst("pclmulqdq", fmt("A", [rw(xmm1), r(align(xmm_m128)), r(imm8)]), rex([0x66, 0x0F, 0x3A, 0x44]).r().ib(), (_64b | compat) & pclmulqdq),

        inst("crc32b", fmt("RM", [rw(r32), r(rm8)]), rex([0xF2, 0x0F, 0x38, 0xF0]).r(), (_64b | compat) & sse42),
        inst("crc32w", fmt("RM", [rw(r32), r(rm16)]), rex([0x66, 0xF2, 0x0F, 0x38, 0xF1]).r(), (_64b | compat) & sse42),
        inst("crc32l", fmt("RM", [rw(r32), r(rm32)]), rex([0xF2, 0x0F, 0x38, 0xF1]).r(), (_64b | compat) & sse42),
        inst("crc32q", fmt("RM", [rw(r64), r(rm64)]), rex([0xF2, 0x0F, 0x38, 0xF1]).w().r(), _64b & sse42),
    ]
}
