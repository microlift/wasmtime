use crate::cdsl::isa::TargetIsa;
use crate::cdsl::settings::SettingGroupBuilder;

pub(crate) fn define() -> TargetIsa {
    let mut settings = SettingGroupBuilder::new("arm64");

    settings.add_bool(
        "has_lse",
        "Has Large System Extensions (FEAT_LSE) support.",
        "",
        false,
    );
    settings.add_bool(
        "has_lrcpc",
        "Has load-acquire RCpc (FEAT_LRCPC) support.",
        "",
        false,
    );
    settings.add_bool(
        "has_lrcpc2",
        "Has load-acquire RCpc and store-release with an offset (FEAT_LRCPC2) support.",
        "",
        false,
    );

    settings.add_bool(
        "has_pauth",
        "Has Pointer authentication (FEAT_PAuth) support; enables the use of \
         non-HINT instructions, but does not have an effect on code generation \
         by itself.",
        "",
        false,
    );
    settings.add_bool(
        "has_fp16",
        "Use half-precision floating point (FEAT_FP16) instructions.",
        "",
        false,
    );
    settings.add_bool(
        "has_dotprod",
        "Has Dot Product (FEAT_DotProd) support; enables lowering i8 dot \
         products (e.g. the relaxed-SIMD i8x16 dot) to SDOT/UDOT instead of \
         a smull/saddlp widening fallback.",
        "",
        false,
    );
    settings.add_bool(
        "has_i8mm",
        "Has Int8 Matrix Multiplication (FEAT_I8MM) support; enables lowering \
         the mixed unsigned-by-signed i8 dot product to USDOT instead of a \
         umull/smull + saddlp widening fallback.",
        "",
        false,
    );
    settings.add_bool(
        "has_aes",
        "Has AES (FEAT_AES) and 64-bit polynomial multiply (FEAT_PMULL) \
         support; enables lowering the x86 AES round and carry-less multiply \
         instructions to AESE/AESD/AESMC/AESIMC and PMULL.",
        "",
        false,
    );
    settings.add_bool(
        "has_crc32",
        "Has CRC32 (FEAT_CRC32) support; enables lowering `x86_crc32` to \
         CRC32C.",
        "",
        false,
    );
    settings.add_bool(
        "has_frintts",
        "Has FRINT32/FRINT64 (FEAT_FRINTTS) support; enables lowering the \
         `x86_rint_*` and `x86_trunc_*` instructions.",
        "",
        false,
    );
    settings.add_bool(
        "has_afp",
        "Has alternate floating-point behavior (FEAT_AFP) support; does not \
         have an effect on code generation by itself.",
        "",
        false,
    );
    settings.add_bool(
        "use_afp",
        "Generate code that runs with FPCR.AH and FPCR.NEP set (FEAT_AFP), \
         where NaNs, minimum and maximum follow the x86 SSE rules and scalar \
         operations keep the upper elements of their first operand. The code \
         misbehaves when those bits are clear. `fneg`, `fabs`, `fmin` and \
         `fmax` have no lowering in this mode.",
        "",
        false,
    );
    settings.add_bool(
        "sign_return_address_all",
        "If function return address signing is enabled, then apply it to all \
        functions; does not have an effect on code generation by itself.",
        "",
        false,
    );
    settings.add_bool(
        "sign_return_address",
        "Use pointer authentication instructions to sign function return \
         addresses; HINT-space instructions using the A key are generated \
         and simple functions that do not use the stack are not affected \
         unless overridden by other settings.",
        "",
        false,
    );
    settings.add_bool(
        "sign_return_address_with_bkey",
        "Use the B key with pointer authentication instructions instead of \
        the default A key; does not have an effect on code generation by \
        itself. Some platform ABIs may require this, for example.",
        "",
        false,
    );
    settings.add_bool(
        "use_bti",
        "Use Branch Target Identification (FEAT_BTI) instructions.",
        "",
        false,
    );
    settings.add_bool(
        "use_csdb",
        "Use the `csdb` instruction when spectre mitigations are enabled",
        "",
        false,
    );

    TargetIsa::new("arm64", settings.build())
}
