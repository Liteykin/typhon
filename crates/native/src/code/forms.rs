//! Some instructions of each kind, with the bytes that the assembler of LLVM makes of them.

use super::buffer::{Buffer, Reach};
use super::{Change::*, Code::*, Cond::*, Math::*, Sides::*, Size::*, arm::Arm, intel::Intel};
use super::{Constant, Frame, Inst, Machine, NONE, Test};

/// An instruction with its result, its arguments and its number, then its bytes, and how they read.
type Row = (super::Code, &'static [u32], i64, &'static str, &'static str);

/// The same for a jump. It goes to the instruction after it on ARM, and to itself on x86-64.
type Jump = (Test, [u32; 2], i64, Reach, &'static str, &'static str);

const fn test(cond: super::Cond, sides: super::Sides) -> Test {
    Test { cond, sides }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn check<M: Machine>(rows: &[Row]) {
    let frame = Frame { exists: true, saved: M::SAVED & 0x1000, size: 64 };
    for &(code, registers, number, bytes, text) in rows {
        let mut all = [NONE; 5];
        all[..registers.len()].copy_from_slice(registers);
        let [to, args @ ..] = all;
        let mut out = Buffer::new(Reach::Near, 64);
        M::write(&mut out, &Inst { code, to, args, number, from: NONE }, &frame);
        assert!(out.finish(M::fill_in));
        assert_eq!(hex(&out.bytes), bytes, "{text}");
    }
}

fn check_jumps<M: Machine>(jumps: &[Jump], is_ahead: bool) {
    for &(test, [a, b], number, reach, bytes, text) in jumps {
        let mut out = Buffer::new(reach, 64);
        let label = out.new_label();
        if !is_ahead {
            out.place(label);
        }
        M::jump_if(&mut out, test, [a, b, NONE, NONE], number, label);
        if is_ahead {
            out.place(label);
        }
        assert!(out.finish(M::fill_in));
        assert_eq!(hex(&out.bytes), bytes, "{text}");
    }
}

#[test]
fn arm() {
    check::<Arm>(ARM);
    check_jumps::<Arm>(ARM_JUMPS, true);
}

#[test]
fn intel() {
    check::<Intel>(INTEL);
    check_jumps::<Intel>(INTEL_JUMPS, false);
}

#[rustfmt::skip]
const ARM: &[Row] = &[
    (Move, &[28, 27], 0, "fc031baa", "mov x28, x27"),
    (Constant(Constant::Int(0)), &[0], 0, "000080d2", "mov x0, #0x0"),
    (Constant(Constant::Int(1)), &[0], 0, "200080d2", "mov x0, #0x1"),
    (Constant(Constant::Int(305419896)), &[0], 0, "00cf8ad28046a2f2", "mov x0, #0x5678; movk x0, #0x1234, lsl #16"),
    (Constant(Constant::Int(-1)), &[0], 0, "00008092", "mov x0, #-0x1"),
    (Constant(Constant::Int(-129)), &[0], 0, "00108092", "mov x0, #-0x81"),
    (Constant(Constant::Int(6148914691236517205)), &[0], 0, "e0f300b2", "mov x0, #0x5555555555555555"),
    (Constant(Constant::Float(0)), &[32], 0, "00e4002f", "movi d0, #0000000000000000"),
    (Constant(Constant::Float(4607182418800017408)), &[32], 0, "00106e1e", "fmov d0, #1.00000000"),
    (Reload(3), &[28], 0, "fc1340f9", "ldr x28, [sp, #0x20]"),
    (Spill(5000), &[NONE, 27], 0, "f0809392fb6b30f8", "mov x16, #-0x9c08; str x27, [sp, x16]"),
    (Math(Add), &[28, 27, 26], 0, "7c031a8b", "add x28, x27, x26"),
    (Math(Sub), &[28, 27, 26], 0, "7c031acb", "sub x28, x27, x26"),
    (Math(And), &[28, 27, 26], 0, "7c031a8a", "and x28, x27, x26"),
    (Math(Or), &[28, 27, 26], 0, "7c031aaa", "orr x28, x27, x26"),
    (Math(Xor), &[28, 27, 26], 0, "7c031aca", "eor x28, x27, x26"),
    (Math(Mul), &[28, 27, 26], 0, "7c7f1a9b", "mul x28, x27, x26"),
    (Math(Shl), &[28, 27, 26], 0, "7c23da9a", "lsl x28, x27, x26"),
    (Math(Shr), &[28, 27, 26], 0, "7c27da9a", "lsr x28, x27, x26"),
    (Math(Sar), &[28, 27, 26], 0, "7c2bda9a", "asr x28, x27, x26"),
    (Math(MulHigh), &[28, 27, 26], 0, "7c7f5a9b", "smulh x28, x27, x26"),
    (Math(MulHighPlain), &[28, 27, 26], 0, "7c7fda9b", "umulh x28, x27, x26"),
    (Math(Div), &[28, 27, 26], 0, "7c0fda9a", "sdiv x28, x27, x26"),
    (Math(DivPlain), &[28, 27, 26], 0, "7c0bda9a", "udiv x28, x27, x26"),
    (Math(AddFloat), &[60, 59, 58], 0, "7c2b7a1e", "fadd d28, d27, d26"),
    (Math(SubFloat), &[60, 59, 58], 0, "7c3b7a1e", "fsub d28, d27, d26"),
    (Math(MulFloat), &[60, 59, 58], 0, "7c0b7a1e", "fmul d28, d27, d26"),
    (Math(DivFloat), &[60, 59, 58], 0, "7c1b7a1e", "fdiv d28, d27, d26"),
    (MathNumber(Add), &[28, 27], 255, "7cff0391", "add x28, x27, #0xff"),
    (MathNumber(Add), &[28, 27], 8384512, "7cff5f91", "add x28, x27, #0x7ff, lsl #12"),
    (MathNumber(Add), &[28, 27], -8, "7c2300d1", "sub x28, x27, #0x8"),
    (MathNumber(And), &[28, 27], -8, "7cf37d92", "and x28, x27, #0xfffffffffffffff8"),
    (MathNumber(Or), &[28, 27], -8, "7cf37db2", "orr x28, x27, #0xfffffffffffffff8"),
    (MathNumber(Xor), &[28, 27], -8, "7cf37dd2", "eor x28, x27, #0xfffffffffffffff8"),
    (MathNumber(Shl), &[28, 27], 3, "7cf37dd3", "lsl x28, x27, #3"),
    (MathNumber(Shr), &[28, 27], 3, "7cff43d3", "lsr x28, x27, #3"),
    (MathNumber(Sar), &[28, 27], 3, "7cff4393", "asr x28, x27, #3"),
    (MathShifted(Add), &[28, 27, 26], 3, "7c0f1a8b", "add x28, x27, x26, lsl #3"),
    (MathShifted(Add), &[28, 27, 26], -63, "7cff9a8b", "add x28, x27, x26, asr #63"),
    (MathShifted(Xor), &[28, 27, 26], 3, "7c0f1aca", "eor x28, x27, x26, lsl #3"),
    (MathShifted(Xor), &[28, 27, 26], -63, "7cff9aca", "eor x28, x27, x26, asr #63"),
    (Checked(Add), &[28, 27, 26], 0, "7c031aab", "adds x28, x27, x26"),
    (Checked(Sub), &[28, 27, 26], 0, "7c031aeb", "subs x28, x27, x26"),
    (Checked(Mul), &[28, 27, 26], 0, "707f5a9b7c7f1a9b1ffe9ceb", "smulh x16, x27, x26; mul x28, x27, x26; cmp x16, x28, asr #63"),
    (CheckedNumber(Add), &[28, 27], 4096, "7c0740b1", "adds x28, x27, #0x1, lsl #12"),
    (CheckedNumber(Sub), &[28, 27], 4096, "7c0740f1", "subs x28, x27, #0x1, lsl #12"),
    (MulAdd, &[28, 27, 26, 25], 0, "7c671a9b", "madd x28, x27, x26, x25"),
    (MulSub, &[28, 27, 26, 25], 0, "7ce71a9b", "msub x28, x27, x26, x25"),
    (Change(Negate), &[28, 27], 0, "fc031bcb", "neg x28, x27"),
    (Change(Not), &[28, 27], 0, "fc033baa", "mvn x28, x27"),
    (Change(Absolute), &[28, 27], 0, "7f0300f17c579bda", "cmp x27, #0x0; cneg x28, x27, mi"),
    (Change(LeadingZeros), &[28, 27], 0, "7c13c0da", "clz x28, x27"),
    (Change(BitCount), &[28, 27], 0, "7f03679eff5b200effbb310efc03261e", "fmov d31, x27; cnt.8b v31, v31; addv.8b b31, v31; fmov w28, s31"),
    (Change(NegateFloat), &[60, 59], 0, "7c43611e", "fneg d28, d27"),
    (Change(AbsoluteFloat), &[60, 59], 0, "7cc3601e", "fabs d28, d27"),
    (Change(Root), &[60, 59], 0, "7cc3611e", "fsqrt d28, d27"),
    (Change(Nearest), &[60, 59], 0, "7c43641e", "frintn d28, d27"),
    (Change(Floor), &[60, 59], 0, "7c43651e", "frintm d28, d27"),
    (Change(IntToFloat), &[60, 27], 0, "7c03629e", "scvtf d28, x27"),
    (Change(FloatToInt), &[28, 59], 0, "7c03789e", "fcvtzs x28, d27"),
    (Load(Byte, 0), &[28, 27], 8, "7c234039", "ldrb w28, [x27, #0x8]"),
    (Load(Half, 0), &[28, 27], 8, "7c0b40b9", "ldr w28, [x27, #0x8]"),
    (Load(Word, 0), &[28, 27], 8, "7c0740f9", "ldr x28, [x27, #0x8]"),
    (Load(Float, 0), &[60, 27], 8, "7c0740fd", "ldr d28, [x27, #0x8]"),
    (Load(Word, 0), &[28, 27], 32768, "100090d27c6b70f8", "mov x16, #0x8000; ldr x28, [x27, x16]"),
    (Load(Word, 0), &[28, 27], -8, "7c835ff8", "ldur x28, [x27, #-0x8]"),
    (Load(Word, 3), &[28, 27, 26], 0, "7c7b7af8", "ldr x28, [x27, x26, lsl #3]"),
    (Load(Float, 3), &[60, 27, 26], 0, "7c7b7afc", "ldr d28, [x27, x26, lsl #3]"),
    (Store(Byte, 0), &[NONE, 27, NONE, 25], 4096, "100082d2796b3038", "mov x16, #0x1000; strb w25, [x27, x16]"),
    (Store(Half, 0), &[NONE, 27, NONE, 25], 4096, "790310b9", "str w25, [x27, #0x1000]"),
    (Store(Word, 0), &[NONE, 27, NONE, 25], 4096, "790308f9", "str x25, [x27, #0x1000]"),
    (Store(Float, 0), &[NONE, 27, NONE, 57], 4096, "790308fd", "str d25, [x27, #0x1000]"),
    (Set(test(Equal, Number)), &[28, 27, 26], 3, "7f0f00f1fc179f9a", "cmp x27, #0x3; cset x28, eq"),
    (Set(test(Equal, Number)), &[28, 27, 26], 63, "7fff00f1fc179f9a", "cmp x27, #0x3f; cset x28, eq"),
    (Set(test(Equal, BitsNumber)), &[28, 27, 26], 3, "7f0740f2fc179f9a", "tst x27, #0x3; cset x28, eq"),
    (Set(test(Equal, BitsNumber)), &[28, 27, 26], 63, "7f1740f2fc179f9a", "tst x27, #0x3f; cset x28, eq"),
    (Set(test(Equal, Shifted)), &[28, 27, 26], 63, "7fff9aebfc179f9a", "cmp x27, x26, asr #63; cset x28, eq"),
    (Set(test(LessFloats, Both)), &[28, 59, 58], 0, "60237a1efc579f9a", "fcmp d27, d26; cset x28, mi"),
    (Set(test(LessEqualFloats, Both)), &[28, 59, 58], 0, "60237a1efc879f9a", "fcmp d27, d26; cset x28, ls"),
    (Select(test(Less, Both)), &[15, 0, 20, 15, 8], 0, "1f0014ebefb1889a", "cmp x0, x20; csel x15, x15, x8, lt"),
    (Select(test(Less, Number)), &[15, 0, 20, 15, 8], 0, "1f0000f1efb1889a", "cmp x0, #0x0; csel x15, x15, x8, lt"),
    (Select(test(NotEqualFloats, Both)), &[15, 32, 52, 15, 8], 0, "0020741eef11889a", "fcmp d0, d20; csel x15, x15, x8, ne"),
    (Keep { can_be_none: true, can_be_code: true }, &[28, 27], 0, "bb0000b47c0340f97c0068b79c0700917c0300f9", "cbz x27, after; ldr x28, [x27]; tbnz x28, #0x2d, after; add x28, x28, #0x1; str x28, [x27]"),
];

#[rustfmt::skip]
const ARM_JUMPS: &[Jump] = &[
    (test(Equal, Number), [3, 28], 0, Reach::Near, "230000b4", "cbz x3 there"),
    (test(NotEqual, Number), [3, 28], 8, Reach::Near, "7f2000f121000054", "cmp x3, #0x8; b.ne there"),
    (test(NotEqual, BitsNumber), [3, 28], 1073741824, Reach::Near, "2300f037", "tbnz w3, #0x1e there"),
    (test(Less, Number), [3, 28], 0, Reach::Near, "2300f8b7", "tbnz x3, #0x3f there"),
    (test(Less, Number), [3, 28], 0, Reach::Middle, "7f0000f12b000054", "cmp x3, #0x0; b.lt there"),
    (test(Less, Number), [3, 28], 0, Reach::Far, "7f0000f14a00005401000014", "cmp x3, #0x0; b.ge there; b there"),
    (test(Below, Both), [3, 28], 0, Reach::Near, "7f001ceb23000054", "cmp x3, x28; b.lo there"),
    (test(LessFloats, Both), [35, 60], 0, Reach::Near, "60207c1e24000054", "fcmp d3, d28; b.mi there"),
    (test(Overflow, Flags), [3, 28], 0, Reach::Near, "26000054", "b.vs there"),
];

#[rustfmt::skip]
const INTEL: &[Row] = &[
    (Move, &[14, 13], 0, "4d89ee", "mov r14, r13"),
    (Constant(Constant::Int(0)), &[0], 0, "31c0", "xor eax, eax"),
    (Constant(Constant::Int(1)), &[0], 0, "b801000000", "mov eax, 0x1"),
    (Constant(Constant::Int(305419896)), &[0], 0, "b878563412", "mov eax, 0x12345678"),
    (Constant(Constant::Int(-1)), &[0], 0, "48c7c0ffffffff", "mov rax, -0x1"),
    (Constant(Constant::Int(-129)), &[0], 0, "48c7c07fffffff", "mov rax, -0x81"),
    (Constant(Constant::Int(6148914691236517205)), &[0], 0, "48b85555555555555555", "movabs rax, 0x5555555555555555"),
    (Constant(Constant::Float(0)), &[32], 0, "0f57c0", "xorps xmm0, xmm0"),
    (Reload(3), &[14], 0, "4c8b75d8", "mov r14, qword [rbp - 0x28]"),
    (Spill(5000), &[NONE, 13], 0, "4c89adb063ffff", "mov qword [rbp - 0x9c50], r13"),
    (Math(Add), &[6, 0, 3], 0, "488d3418", "lea rsi, [rax + rbx]"),
    (Math(Sub), &[6, 0, 3], 0, "4889c64829de", "mov rsi, rax; sub rsi, rbx"),
    (Math(And), &[6, 0, 3], 0, "4889c64821de", "mov rsi, rax; and rsi, rbx"),
    (Math(Or), &[6, 0, 3], 0, "4889c64809de", "mov rsi, rax; or rsi, rbx"),
    (Math(Xor), &[6, 0, 3], 0, "4889c64831de", "mov rsi, rax; xor rsi, rbx"),
    (Math(Mul), &[6, 0, 3], 0, "4889c6480faff3", "mov rsi, rax; imul rsi, rbx"),
    (Math(Shl), &[6, 0, 3], 0, "4889d94889c648d3e6", "mov rcx, rbx; mov rsi, rax; shl rsi, cl"),
    (Math(Shr), &[6, 0, 3], 0, "4889d94889c648d3ee", "mov rcx, rbx; mov rsi, rax; shr rsi, cl"),
    (Math(Sar), &[6, 0, 3], 0, "4889d94889c648d3fe", "mov rcx, rbx; mov rsi, rax; sar rsi, cl"),
    (Math(MulHigh), &[2, 0, 3], 0, "48f7eb", "imul rbx"),
    (Math(MulHighPlain), &[2, 0, 3], 0, "48f7e3", "mul rbx"),
    (Math(Div), &[0, 0, 3], 0, "489948f7fb", "cqo; idiv rbx"),
    (Math(Rem), &[2, 0, 3], 0, "489948f7fb", "cqo; idiv rbx"),
    (Math(DivPlain), &[0, 0, 3], 0, "31d248f7f3", "xor edx, edx; div rbx"),
    (Math(AddFloat), &[38, 32, 35], 0, "0f28f0f20f58f3", "movaps xmm6, xmm0; addsd xmm6, xmm3"),
    (Math(SubFloat), &[38, 32, 35], 0, "0f28f0f20f5cf3", "movaps xmm6, xmm0; subsd xmm6, xmm3"),
    (Math(MulFloat), &[38, 32, 35], 0, "0f28f0f20f59f3", "movaps xmm6, xmm0; mulsd xmm6, xmm3"),
    (Math(DivFloat), &[38, 32, 35], 0, "0f28f0f20f5ef3", "movaps xmm6, xmm0; divsd xmm6, xmm3"),
    (MathNumber(Add), &[14, 13], 255, "4d8db5ff000000", "lea r14, [r13 + 0xff]"),
    (MathNumber(Sub), &[14, 13], 255, "4d89ee4981eeff000000", "mov r14, r13; sub r14, 0xff"),
    (MathNumber(And), &[14, 13], 255, "4d89ee4981e6ff000000", "mov r14, r13; and r14, 0xff"),
    (MathNumber(Or), &[14, 13], 255, "4d89ee4981ceff000000", "mov r14, r13; or r14, 0xff"),
    (MathNumber(Xor), &[14, 13], 255, "4d89ee4981f6ff000000", "mov r14, r13; xor r14, 0xff"),
    (MathNumber(Mul), &[14, 13], 255, "4d69f5ff000000", "imul r14, r13, 0xff"),
    (MathNumber(Add), &[14, 13], -8, "4d8d75f8", "lea r14, [r13 - 0x8]"),
    (MathNumber(Mul), &[14, 13], -8, "4d6bf5f8", "imul r14, r13, -0x8"),
    (MathNumber(Shl), &[14, 13], 3, "4d89ee49c1e603", "mov r14, r13; shl r14, 0x3"),
    (MathNumber(Shr), &[14, 13], 3, "4d89ee49c1ee03", "mov r14, r13; shr r14, 0x3"),
    (MathNumber(Sar), &[14, 13], 3, "4d89ee49c1fe03", "mov r14, r13; sar r14, 0x3"),
    (MathShifted(Add), &[14, 13, 12], 3, "4f8d74e500", "lea r14, [r13 + 8*r12]"),
    (CheckedNumber(Add), &[14, 13], 4096, "4d89ee4981c600100000", "mov r14, r13; add r14, 0x1000"),
    (CheckedNumber(Sub), &[14, 13], 4096, "4d89ee4981ee00100000", "mov r14, r13; sub r14, 0x1000"),
    (Change(Negate), &[14, 13], 0, "4d89ee49f7de", "mov r14, r13; neg r14"),
    (Change(Not), &[14, 13], 0, "4d89ee49f7d6", "mov r14, r13; not r14"),
    (Change(Absolute), &[14, 13], 0, "4d89ee49f7de4d0f48f5", "mov r14, r13; neg r14; cmovs r14, r13"),
    (Change(LeadingZeros), &[14, 13], 0, "49c7c3ffffffff4d0fbdf54d0f44f349f7de4983c63f", "mov r11, -0x1; bsr r14, r13; cmove r14, r11; neg r14; add r14, 0x3f"),
    (Change(BitCount), &[14, 13], 0, "f34d0fb8f5", "popcnt r14, r13"),
    (Change(NegateFloat), &[46, 45], 0, "664d0f7eeb490fbafb3f664d0f6ef3", "movq r11, xmm13; btc r11, 0x3f; movq xmm14, r11"),
    (Change(AbsoluteFloat), &[46, 45], 0, "664d0f7eeb490fbaf33f664d0f6ef3", "movq r11, xmm13; btr r11, 0x3f; movq xmm14, r11"),
    (Change(Root), &[46, 45], 0, "450f28f5f2450f51f6", "movaps xmm14, xmm13; sqrtsd xmm14, xmm14"),
    (Change(Nearest), &[46, 45], 0, "450f28f566450f3a0bf608", "movaps xmm14, xmm13; roundsd xmm14, xmm14, 0x8"),
    (Change(Floor), &[46, 45], 0, "450f28f566450f3a0bf609", "movaps xmm14, xmm13; roundsd xmm14, xmm14, 0x9"),
    (Change(IntToFloat), &[46, 13], 0, "450f57f6f24d0f2af5", "xorps xmm14, xmm14; cvtsi2sd xmm14, r13"),
    (Change(FloatToInt), &[14, 45], 0, "f24d0f2cf5", "cvttsd2si r14, xmm13"),
    (Load(Byte, 0), &[14, 13], 8, "450fb67508", "movzx r14d, byte [r13 + 0x8]"),
    (Load(Byte, 0), &[14, 13, 12], 8, "470fb6742508", "movzx r14d, byte [r13 + r12 + 0x8]"),
    (Load(Half, 0), &[14, 13], 8, "458b7508", "mov r14d, dword [r13 + 0x8]"),
    (Load(Half, 0), &[14, 13, 12], 8, "478b742508", "mov r14d, dword [r13 + r12 + 0x8]"),
    (Load(Word, 0), &[14, 13], 8, "4d8b7508", "mov r14, qword [r13 + 0x8]"),
    (Load(Word, 0), &[14, 13, 12], 8, "4f8b742508", "mov r14, qword [r13 + r12 + 0x8]"),
    (Load(Float, 0), &[46, 13], 8, "f2450f107508", "movsd xmm14, qword [r13 + 0x8]"),
    (Load(Float, 0), &[46, 13, 12], 8, "f2470f10742508", "movsd xmm14, qword [r13 + r12 + 0x8]"),
    (Load(Word, 3), &[14, 13, 12], 32768, "4f8bb4e500800000", "mov r14, qword [r13 + 8*r12 + 0x8000]"),
    (Load(Word, 3), &[14, 13, 12], -8, "4f8b74e5f8", "mov r14, qword [r13 + 8*r12 - 0x8]"),
    (Load(Float, 3), &[46, 13, 12], 32768, "f2470f10b4e500800000", "movsd xmm14, qword [r13 + 8*r12 + 0x8000]"),
    (Load(Float, 3), &[46, 13, 12], -8, "f2470f1074e5f8", "movsd xmm14, qword [r13 + 8*r12 - 0x8]"),
    (Store(Byte, 0), &[NONE, 13, NONE, 10], 4096, "45889500100000", "mov byte [r13 + 0x1000], r10b"),
    (Store(Byte, 0), &[NONE, 13, 12, 10], 4096, "4788942500100000", "mov byte [r13 + r12 + 0x1000], r10b"),
    (Store(Half, 0), &[NONE, 13, NONE, 10], 4096, "45899500100000", "mov dword [r13 + 0x1000], r10d"),
    (Store(Half, 0), &[NONE, 13, 12, 10], 4096, "4789942500100000", "mov dword [r13 + r12 + 0x1000], r10d"),
    (Store(Word, 0), &[NONE, 13, NONE, 10], 4096, "4d899500100000", "mov qword [r13 + 0x1000], r10"),
    (Store(Word, 0), &[NONE, 13, 12, 10], 4096, "4f89942500100000", "mov qword [r13 + r12 + 0x1000], r10"),
    (Store(Float, 0), &[NONE, 13, NONE, 42], 4096, "f2450f119500100000", "movsd qword [r13 + 0x1000], xmm10"),
    (Store(Float, 0), &[NONE, 13, 12, 42], 4096, "f2470f11942500100000", "movsd qword [r13 + r12 + 0x1000], xmm10"),
    (Set(test(Equal, Number)), &[14, 13, 12], 3, "4983fd03410f94c6450fb6f6", "cmp r13, 0x3; sete r14b; movzx r14d, r14b"),
    (Set(test(Equal, BitsNumber)), &[14, 13, 12], 3, "41f7c503000000410f94c6450fb6f6", "test r13d, 0x3; sete r14b; movzx r14d, r14b"),
    (Set(test(EqualFloats, Both)), &[14, 45, 44], 0, "66450f2eec410f94c6410f9bc34d21de450fb6f6", "ucomisd xmm13, xmm12; sete r14b; setnp r11b; and r14, r11; movzx r14d, r14b"),
    (Set(test(LessFloats, Both)), &[14, 45, 44], 0, "66450f2ee5410f97c6450fb6f6", "ucomisd xmm12, xmm13; seta r14b; movzx r14d, r14b"),
    (Set(test(LessEqualFloats, Both)), &[14, 45, 44], 0, "66450f2ee5410f93c6450fb6f6", "ucomisd xmm12, xmm13; setae r14b; movzx r14d, r14b"),
    (Select(test(Less, Both)), &[14, 13, 12, 10, 9], 0, "4d39e54d89ce4d0f4cf2", "cmp r13, r12; mov r14, r9; cmovl r14, r10"),
    (Select(test(Less, Number)), &[14, 13, 12, 10, 9], 0, "4d85ed4d89ce4d0f4cf2", "test r13, r13; mov r14, r9; cmovl r14, r10"),
    (Select(test(EqualFloats, Both)), &[14, 45, 44, 10, 9], 0, "66450f2eec4d89d64d0f45f14d0f4af1", "ucomisd xmm13, xmm12; mov r14, r10; cmovne r14, r9; cmovp r14, r9"),
    (Select(test(NotEqualFloats, Both)), &[14, 45, 44, 10, 9], 0, "66450f2eec4d89ce4d0f45f24d0f4af2", "ucomisd xmm13, xmm12; mov r14, r9; cmovne r14, r10; cmovp r14, r10"),
    (Keep { can_be_none: true, can_be_code: true }, &[14, 13], 0, "4d85ed74104d8b7500490fbae62d72054983450001", "test r13, r13; je, after; mov r14, qword [r13]; bt r14, 0x2d; jb, after; add qword [r13], 0x1"),
];

#[rustfmt::skip]
const INTEL_JUMPS: &[Jump] = &[
    (test(Equal, Number), [3, 12], 0, Reach::Near, "4885db74fb", "test rbx, rbx; je there"),
    (test(NotEqual, Number), [3, 12], 8, Reach::Near, "4883fb0875fa", "cmp rbx, 0x8; jne there"),
    (test(NotEqual, BitsNumber), [3, 12], 1073741824, Reach::Near, "f7c30000004075f8", "test ebx, 0x40000000; jne there"),
    (test(Less, Number), [3, 12], 0, Reach::Near, "4885db7cfb", "test rbx, rbx; jl there"),
    (test(Below, Both), [3, 12], 0, Reach::Near, "4c39e372fb", "cmp rbx, r12; jb there"),
    (test(LessFloats, Both), [35, 44], 0, Reach::Near, "66440f2ee377f9", "ucomisd xmm12, xmm3; ja there"),
    (test(EqualFloats, Both), [35, 44], 0, Reach::Near, "66410f2edc7a0274f7", "ucomisd xmm3, xmm12; jp there; je there"),
    (test(NotEqualFloats, Both), [35, 44], 0, Reach::Near, "66410f2edc7af975f7", "ucomisd xmm3, xmm12; jp there; jne there"),
    (test(Overflow, Flags), [3, 12], 0, Reach::Near, "70fe", "jo there"),
];
