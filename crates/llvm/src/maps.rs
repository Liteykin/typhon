//! Probes of maps with keys whose hash and equality are known at compile time.

use crate::module::{Constants, OWN, RUNTIME};
use std::fmt::Write;
use typhon_ir::{HASH_OF_NONE, Hook, Layout, Part, Type, layout, place};
use typhon_runtime::{CONTEXT_SEED, LARGE, MAP_FACTOR, MAP_GONE, MAP_IS_SORTED, MAP_MARKS, MAP_SIZE, MAP_TABLE};

/// For each map shape, `Some((entry_size, is_dict))` if it uses a specialized fast path.
type MapShapes = Vec<Option<(usize, bool)>>;

/// Identifies text-keyed maps and non-exact integer-keyed dicts for inline open-addressing helpers.
pub fn scalar_maps(layouts: &[Layout]) -> (MapShapes, Vec<Option<usize>>) {
    let entry_size = |layout: &Layout| -> Option<usize> {
        let mut parts = vec![];
        layout.entry()?.into_iter().for_each(|ty| layout::parts(layouts, ty, &mut parts));
        let size = 8 * parts.len();
        (size >= 8).then_some(size)
    };
    let text_maps = layouts
        .iter()
        .map(|layout| match *layout {
            Layout::Set(Type::Text) => entry_size(layout).map(|s| (s, false)),
            Layout::Dict(Type::Text, _) => entry_size(layout).map(|s| (s, true)),
            _ => None,
        })
        .collect();
    let int_dicts = layouts
        .iter()
        .map(|layout| match *layout {
            Layout::Dict(Type::Int, _) => entry_size(layout),
            _ => None,
        })
        .collect();
    (text_maps, int_dicts)
}

/// Identifies map shapes whose keys are guaranteed to use identity hashing and equality (`Places`),
/// matching `typhon_runtime::keys::are_places`.
pub fn identity_maps(layouts: &[Layout], hooks: &[typhon_lower::Hooked]) -> Vec<Option<(usize, bool)>> {
    let mut key_hooked = vec![false; layouts.len()];
    for hooked in hooks {
        if matches!(hooked.hook, Hook::Hash | Hook::Equal | Hook::Number | Hook::Plain | Hook::Real | Hook::Others) {
            for &shape in &hooked.shapes {
                if let Some(slot) = key_hooked.get_mut(shape as usize) {
                    *slot = true;
                }
            }
        }
    }
    let root_of = |layout: &Layout| match layout {
        Layout::Class { root, .. } => Some(*root),
        _ => None,
    };
    let is_identity_class = |ty: Type| -> bool {
        let Type::Ref(shape) = ty else { return false };
        let Some(layout) = layouts.get(shape.0 as usize) else { return false };
        let Some(root) = root_of(layout) else { return false };
        layouts.iter().enumerate().all(|(other, other_layout)| {
            root_of(other_layout) != Some(root)
                || (!key_hooked[other]
                    && matches!(other_layout, Layout::Class { equality: layout::Equality::Identity, .. }))
        })
    };
    layouts
        .iter()
        .map(|layout| {
            let (key, is_dict) = match *layout {
                Layout::Set(key) => (key, false),
                Layout::Dict(key, _) => (key, true),
                _ => return None,
            };
            if !is_identity_class(key) {
                return None;
            }
            let mut parts = vec![];
            layout.entry()?.into_iter().for_each(|ty| layout::parts(layouts, ty, &mut parts));
            let size = 8 * parts.len();
            (size >= 8).then_some((size, is_dict))
        })
        .collect()
}

pub fn emit_map_helpers(constants: &mut Constants, functions: &mut String) {
    let header = constants.memory_note(place::HEADER);
    let items_part = constants.memory_note(Part::Items as u32);
    let len_part = constants.memory_note(Part::Length as u32);
    let room_part = constants.memory_note(Part::Room as u32);
    let used_part = constants.memory_note(Part::Used as u32);
    let ver_part = constants.memory_note(Part::Version as u32);
    let factor_u128 = u128::from(MAP_FACTOR);
    let factor_i64 = MAP_FACTOR as i64;
    let hash_none = HASH_OF_NONE;
    let forever = layout::FOREVER;

    let entry_ptr = |entry_size: usize, place: &str, out: &str| -> String {
        if entry_size == 8 {
            format!("  {out} = getelementptr inbounds ptr, ptr %items, i64 {place}\n")
        } else {
            format!(
                "  {out}_off = mul i64 {place}, {entry_size}\n  {out} = getelementptr inbounds i8, ptr %items, i64 {out}_off\n"
            )
        }
    };

    for &entry_size in &constants.needs_map_find_place.clone() {
        let mut lanes = String::new();
        for lane in 0..4 {
            let next = if lane < 3 { format!("chk{}", lane + 1) } else { String::from("check_zero") };
            let ep = entry_ptr(entry_size, &format!("%p{lane}"), &format!("%ep{lane}"));
            let _ = write!(
                lanes,
                "chk{lane}:\n\
                   %x{lane} = xor i32 %s{lane}, %tag\n\
                   %m{lane} = icmp ult i32 %x{lane}, %size32\n\
                   br i1 %m{lane}, label %hit{lane}, label %{next}\n\
                 hit{lane}:\n\
                   %pm{lane} = and i32 %s{lane}, %mask32\n\
                   %pm64_{lane} = zext i32 %pm{lane} to i64\n\
                   %p{lane} = sub i64 %pm64_{lane}, 2\n\
                 {ep}\
                   %k{lane} = load ptr, ptr %ep{lane}\n\
                   %eq{lane} = icmp eq ptr %k{lane}, %key\n\
                   br i1 %eq{lane}, label %found{lane}, label %{next}\n\
                 found{lane}:\n\
                   ret i64 %p{lane}\n"
            );
        }
        let _ = write!(
            functions,
            "define internal {OWN} i64 @map_find_place_{entry_size}(ptr readonly %map, ptr %key) nounwind memory(read) willreturn #0 {{\n\
             entry:\n\
               %up = getelementptr inbounds i8, ptr %map, i64 32\n\
               %used = load i64, ptr %up, !tbaa !{used_part}\n\
               %empty = icmp eq i64 %used, 0\n\
               br i1 %empty, label %miss, label %probe_init\n\
             probe_init:\n\
               %ki = ptrtoint ptr %key to i64\n\
               %kn = icmp eq i64 %ki, 0\n\
               %ks = ashr i64 %ki, 4\n\
               %rh = select i1 %kn, i64 {hash_none}, i64 %ks\n\
               %seed = load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {CONTEXT_SEED})\n\
               %hx = xor i64 %rh, %seed\n\
               %hx128 = zext i64 %hx to i128\n\
               %prod = mul i128 %hx128, {factor_u128}\n\
               %lo = trunc i128 %prod to i64\n\
               %hi128 = lshr i128 %prod, 64\n\
               %hi = trunc i128 %hi128 to i64\n\
               %hash = xor i64 %lo, %hi\n\
               %sp = getelementptr inbounds i8, ptr %map, i64 {MAP_SIZE}\n\
               %size32 = load i32, ptr %sp\n\
               %mask32 = sub i32 %size32, 1\n\
               %tm = mul i64 %hash, {factor_i64}\n\
               %th = lshr i64 %tm, 32\n\
               %t32 = trunc i64 %th to i32\n\
               %nm32 = xor i32 %mask32, -1\n\
               %tmk = and i32 %t32, %nm32\n\
               %tag = or i32 %tmk, -2147483648\n\
               %mask = zext i32 %mask32 to i64\n\
               %gmask = and i64 %mask, -4\n\
               %at0 = and i64 %hash, %gmask\n\
               %tp = getelementptr inbounds i8, ptr %map, i64 {MAP_TABLE}\n\
               %table = load ptr, ptr %tp\n\
               %ip = getelementptr inbounds i8, ptr %map, i64 8\n\
               %items = load ptr, ptr %ip, !tbaa !{items_part}\n\
               br label %loop\n\
             loop:\n\
               %at = phi i64 [ %at0, %probe_init ], [ %nat, %next_group ]\n\
               %gp0 = getelementptr inbounds i32, ptr %table, i64 %at\n\
               %s0 = load i32, ptr %gp0\n\
               %gp1 = getelementptr inbounds i32, ptr %gp0, i64 1\n\
               %s1 = load i32, ptr %gp1\n\
               %gp2 = getelementptr inbounds i32, ptr %gp0, i64 2\n\
               %s2 = load i32, ptr %gp2\n\
               %gp3 = getelementptr inbounds i32, ptr %gp0, i64 3\n\
               %s3 = load i32, ptr %gp3\n\
               br label %chk0\n\
             {lanes}\
             check_zero:\n\
               %z0 = icmp eq i32 %s0, 0\n\
               %z1 = icmp eq i32 %s1, 0\n\
               %z2 = icmp eq i32 %s2, 0\n\
               %z3 = icmp eq i32 %s3, 0\n\
               %z01 = or i1 %z0, %z1\n\
               %z23 = or i1 %z2, %z3\n\
               %zany = or i1 %z01, %z23\n\
               br i1 %zany, label %miss, label %next_group\n\
             next_group:\n\
               %a4 = add i64 %at, 4\n\
               %nat = and i64 %a4, %mask\n\
               br label %loop\n\
             miss:\n\
               ret i64 -1\n\
             }}\n\n"
        );
    }

    for &(entry_size, is_dict) in &constants.needs_map_place_identity.clone() {
        let dict_flag = usize::from(is_dict);
        let mut lanes = String::new();
        for lane in 0..4 {
            let next = if lane < 3 { format!("chk{}", lane + 1) } else { String::from("check_zero") };
            let ep = entry_ptr(entry_size, &format!("%p{lane}"), &format!("%ep{lane}"));
            let _ = write!(
                lanes,
                "chk{lane}:\n\
                   %x{lane} = xor i32 %s{lane}, %tag\n\
                   %m{lane} = icmp ult i32 %x{lane}, %size32\n\
                   br i1 %m{lane}, label %hit{lane}, label %{next}\n\
                 hit{lane}:\n\
                   %pm{lane} = and i32 %s{lane}, %mask32\n\
                   %pm64_{lane} = zext i32 %pm{lane} to i64\n\
                   %p{lane} = sub i64 %pm64_{lane}, 2\n\
                 {ep}\
                   %k{lane} = load ptr, ptr %ep{lane}\n\
                   %eq{lane} = icmp eq ptr %k{lane}, %key\n\
                   br i1 %eq{lane}, label %found{lane}, label %{next}\n\
                 found{lane}:\n\
                   ret i64 %p{lane}\n"
            );
        }
        let room_check = if is_dict {
            "  %need = add nuw i64 %len, 1\n  %has_room = icmp ult i64 %need, %room\n"
        } else {
            "  %has_room = icmp ult i64 %len, %room\n"
        };
        let insert_ep = entry_ptr(entry_size, "%len", "%ins_ep");
        let mut zero_val = String::new();
        if is_dict {
            for off in (8..entry_size).step_by(8) {
                let _ = write!(
                    zero_val,
                    "  %zv{off} = getelementptr inbounds i8, ptr %ins_ep, i64 {off}\n  store i64 0, ptr %zv{off}\n"
                );
            }
        }
        let _ = write!(
            functions,
            "define internal {OWN} i64 @map_place_identity_{entry_size}_{dict_flag}(ptr %map, ptr %key) nounwind #0 {{\n\
             entry:\n\
               %sp = getelementptr inbounds i8, ptr %map, i64 {MAP_SIZE}\n\
               %size32 = load i32, ptr %sp\n\
               %empty = icmp eq i32 %size32, 0\n\
               br i1 %empty, label %slow, label %probe_init, !prof !0\n\
             probe_init:\n\
               %ki = ptrtoint ptr %key to i64\n\
               %kn = icmp eq i64 %ki, 0\n\
               %ks = ashr i64 %ki, 4\n\
               %rh = select i1 %kn, i64 {hash_none}, i64 %ks\n\
               %seed = load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {CONTEXT_SEED})\n\
               %hx = xor i64 %rh, %seed\n\
               %hx128 = zext i64 %hx to i128\n\
               %prod = mul i128 %hx128, {factor_u128}\n\
               %lo = trunc i128 %prod to i64\n\
               %hi128 = lshr i128 %prod, 64\n\
               %hi = trunc i128 %hi128 to i64\n\
               %hash = xor i64 %lo, %hi\n\
               %mask32 = sub i32 %size32, 1\n\
               %tm = mul i64 %hash, {factor_i64}\n\
               %th = lshr i64 %tm, 32\n\
               %t32 = trunc i64 %th to i32\n\
               %nm32 = xor i32 %mask32, -1\n\
               %tmk = and i32 %t32, %nm32\n\
               %tag = or i32 %tmk, -2147483648\n\
               %size = zext i32 %size32 to i64\n\
               %mask = zext i32 %mask32 to i64\n\
               %gmask = and i64 %mask, -4\n\
               %at0 = and i64 %hash, %gmask\n\
               %tp = getelementptr inbounds i8, ptr %map, i64 {MAP_TABLE}\n\
               %table = load ptr, ptr %tp\n\
               %ip = getelementptr inbounds i8, ptr %map, i64 8\n\
               %items = load ptr, ptr %ip, !tbaa !{items_part}\n\
               br label %loop\n\
             loop:\n\
               %at = phi i64 [ %at0, %probe_init ], [ %nat, %next_group ]\n\
               %gp0 = getelementptr inbounds i32, ptr %table, i64 %at\n\
               %s0 = load i32, ptr %gp0\n\
               %gp1 = getelementptr inbounds i32, ptr %gp0, i64 1\n\
               %s1 = load i32, ptr %gp1\n\
               %gp2 = getelementptr inbounds i32, ptr %gp0, i64 2\n\
               %s2 = load i32, ptr %gp2\n\
               %gp3 = getelementptr inbounds i32, ptr %gp0, i64 3\n\
               %s3 = load i32, ptr %gp3\n\
               br label %chk0\n\
             {lanes}\
             check_zero:\n\
               %z0 = icmp eq i32 %s0, 0\n\
               %z1 = icmp eq i32 %s1, 0\n\
               %z2 = icmp eq i32 %s2, 0\n\
               %z3 = icmp eq i32 %s3, 0\n\
               %z01 = or i1 %z0, %z1\n\
               %z23 = or i1 %z2, %z3\n\
               %zany = or i1 %z01, %z23\n\
               br i1 %zany, label %try_insert, label %next_group\n\
             next_group:\n\
               %a4 = add i64 %at, 4\n\
               %nat = and i64 %a4, %mask\n\
               br label %loop\n\
             try_insert:\n\
               %gonep = getelementptr inbounds i8, ptr %map, i64 {MAP_GONE}\n\
               %gone = load i32, ptr %gonep\n\
               %no_gone = icmp eq i32 %gone, 0\n\
               %not_null = icmp ne i64 %ki, 0\n\
               %ok0 = and i1 %no_gone, %not_null\n\
               %lp = getelementptr inbounds i8, ptr %map, i64 16\n\
               %len = load i64, ptr %lp, !tbaa !{len_part}\n\
               %rp = getelementptr inbounds i8, ptr %map, i64 24\n\
               %room = load i64, ptr %rp, !tbaa !{room_part}\n\
               %size2 = shl nuw i64 %size, 1\n\
               %limit = udiv i64 %size2, 3\n\
               %under = icmp ult i64 %len, %limit\n\
             {room_check}\
               %ok1 = and i1 %under, %has_room\n\
               %can_ins = and i1 %ok0, %ok1\n\
               br i1 %can_ins, label %insert, label %slow, !prof !1\n\
             insert:\n\
               %f23 = select i1 %z2, i64 2, i64 3\n\
               %f123 = select i1 %z1, i64 1, i64 %f23\n\
               %flane = select i1 %z0, i64 0, i64 %f123\n\
               %fat = add i64 %at, %flane\n\
             {insert_ep}\
               store ptr %key, ptr %ins_ep\n\
             {zero_val}\
               %kh = load i64, ptr %key, !tbaa !{header}\n\
               %kfl = and i64 %kh, {forever}\n\
               %kcnt = icmp eq i64 %kfl, 0\n\
               br i1 %kcnt, label %keep_key, label %after_keep, !prof !1\n\
             keep_key:\n\
               %kh1 = add i64 %kh, 1\n\
               store i64 %kh1, ptr %key, !tbaa !{header}\n\
               br label %after_keep\n\
             after_keep:\n\
               %len1 = add nuw i64 %len, 1\n\
               store i64 %len1, ptr %lp, !tbaa !{len_part}\n\
               %len32 = trunc i64 %len to i32\n\
               %pl = add i32 %len32, 2\n\
               %snew = or i32 %tag, %pl\n\
               %ftp = getelementptr inbounds i32, ptr %table, i64 %fat\n\
               store i32 %snew, ptr %ftp\n\
               %up = getelementptr inbounds i8, ptr %map, i64 32\n\
               %used = load i64, ptr %up, !tbaa !{used_part}\n\
               %used1 = add nuw i64 %used, 1\n\
               store i64 %used1, ptr %up, !tbaa !{used_part}\n\
               %vp = getelementptr inbounds i8, ptr %map, i64 40\n\
               %ver = load i64, ptr %vp, !tbaa !{ver_part}\n\
               %ver1 = add i64 %ver, 1\n\
               store i64 %ver1, ptr %vp, !tbaa !{ver_part}\n\
               %isp = getelementptr inbounds i8, ptr %map, i64 {MAP_IS_SORTED}\n\
               store i8 0, ptr %isp\n\
               ret i64 %len\n\
             slow:\n\
               %sr = tail call {RUNTIME}i64 @typhon_MapPlaceObject(ptr @typhon_context, ptr %map, ptr %key)\n\
               ret i64 %sr\n\
             }}\n\n"
        );
    }

    let sizes_note = constants.memory_note(place::SIZES);
    let letters_note = constants.memory_note(place::LETTERS);
    let marks_note = constants.memory_note(place::MAP_MARKS);
    let text_size_off = layout::SIZE;
    let text_bytes_off = layout::BYTES;
    const HASH_PRIME: u64 = (1 << 61) - 1;

    for &entry_size in &constants.needs_map_find_text.clone() {
        let mut lanes = String::new();
        for lane in 0..4 {
            let next = if lane < 3 { format!("chk{}", lane + 1) } else { String::from("check_zero") };
            let ep = entry_ptr(entry_size, &format!("%p{lane}"), &format!("%ep{lane}"));
            let _ = write!(
                lanes,
                "chk{lane}:\n\
                   %x{lane} = xor i32 %s{lane}, %tag\n\
                   %m{lane} = icmp ult i32 %x{lane}, %size32\n\
                   br i1 %m{lane}, label %hit{lane}, label %{next}\n\
                 hit{lane}:\n\
                   %pm{lane} = and i32 %s{lane}, %mask32\n\
                   %pm64_{lane} = zext i32 %pm{lane} to i64\n\
                   %p{lane} = sub i64 %pm64_{lane}, 2\n\
                 {ep}\
                   %k{lane} = load ptr, ptr %ep{lane}\n\
                   %eqp{lane} = icmp eq ptr %k{lane}, %key\n\
                   br i1 %eqp{lane}, label %found{lane}, label %cmp{lane}\n\
                 cmp{lane}:\n\
                   %kn{lane} = icmp eq ptr %k{lane}, null\n\
                   br i1 %kn{lane}, label %{next}, label %cmpb{lane}\n\
                 cmpb{lane}:\n\
                   %ksp{lane} = getelementptr inbounds i8, ptr %k{lane}, i64 {text_size_off}\n\
                   %csz{lane} = load i32, ptr %ksp{lane}, !tbaa !{sizes_note}\n\
                   %kwp{lane} = getelementptr inbounds i8, ptr %k{lane}, i64 {text_bytes_off}\n\
                   %cw{lane} = load i64, ptr %kwp{lane}, !tbaa !{letters_note}\n\
                   %ds{lane} = xor i32 %csz{lane}, %ksz\n\
                   %ds64_{lane} = zext i32 %ds{lane} to i64\n\
                   %dw{lane} = xor i64 %cw{lane}, %kw\n\
                   %df{lane} = or i64 %ds64_{lane}, %dw{lane}\n\
                   %eq{lane} = icmp eq i64 %df{lane}, 0\n\
                   br i1 %eq{lane}, label %found{lane}, label %{next}\n\
                 found{lane}:\n\
                   ret i64 %p{lane}\n"
            );
        }
        let _ = write!(
            functions,
            "define internal {OWN} i64 @map_find_text_{entry_size}(ptr readonly %map, ptr readonly %key) nounwind memory(read) willreturn #0 {{\n\
             entry:\n\
               %kn = icmp eq ptr %key, null\n\
               br i1 %kn, label %slow, label %check_used, !prof !0\n\
             check_used:\n\
               %up = getelementptr inbounds i8, ptr %map, i64 32\n\
               %used = load i64, ptr %up, !tbaa !{used_part}\n\
               %empty = icmp eq i64 %used, 0\n\
               br i1 %empty, label %miss, label %check_len\n\
             check_len:\n\
               %szp = getelementptr inbounds i8, ptr %key, i64 {text_size_off}\n\
               %ksz = load i32, ptr %szp, !tbaa !{sizes_note}\n\
               %short = icmp ule i32 %ksz, 8\n\
               br i1 %short, label %mark, label %slow, !prof !1\n\
             mark:\n\
               %wp = getelementptr inbounds i8, ptr %key, i64 {text_bytes_off}\n\
               %kw = load i64, ptr %wp, !tbaa !{letters_note}\n\
               %mp = getelementptr inbounds i8, ptr %map, i64 {MAP_MARKS}\n\
               %marks = load i64, ptr %mp, !tbaa !{marks_note}\n\
               %mh = mul i64 %kw, {factor_i64}\n\
               %msh = lshr i64 %mh, 58\n\
               %mbit = shl i64 1, %msh\n\
               %hit = and i64 %marks, %mbit\n\
               %missing = icmp eq i64 %hit, 0\n\
               br i1 %missing, label %miss, label %probe_init\n\
             probe_init:\n\
               %seed = load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {CONTEXT_SEED})\n\
               %a = xor i64 %kw, {factor_i64}\n\
               %a128 = zext i64 %a to i128\n\
               %b128 = zext i64 %seed to i128\n\
               %prod = mul i128 %a128, %b128\n\
               %lo = trunc i128 %prod to i64\n\
               %hi128 = lshr i128 %prod, 64\n\
               %hi = trunc i128 %hi128 to i64\n\
               %folded = xor i64 %lo, %hi\n\
               %ksz64 = zext i32 %ksz to i64\n\
               %hash = xor i64 %folded, %ksz64\n\
               %sp = getelementptr inbounds i8, ptr %map, i64 {MAP_SIZE}\n\
               %size32 = load i32, ptr %sp\n\
               %mask32 = sub i32 %size32, 1\n\
               %tm = mul i64 %hash, {factor_i64}\n\
               %th = lshr i64 %tm, 32\n\
               %t32 = trunc i64 %th to i32\n\
               %nm32 = xor i32 %mask32, -1\n\
               %tmk = and i32 %t32, %nm32\n\
               %tag = or i32 %tmk, -2147483648\n\
               %mask = zext i32 %mask32 to i64\n\
               %gmask = and i64 %mask, -4\n\
               %at0 = and i64 %hash, %gmask\n\
               %tp = getelementptr inbounds i8, ptr %map, i64 {MAP_TABLE}\n\
               %table = load ptr, ptr %tp\n\
               %ip = getelementptr inbounds i8, ptr %map, i64 8\n\
               %items = load ptr, ptr %ip, !tbaa !{items_part}\n\
               br label %loop\n\
             loop:\n\
               %at = phi i64 [ %at0, %probe_init ], [ %nat, %next_group ]\n\
               %gp0 = getelementptr inbounds i32, ptr %table, i64 %at\n\
               %s0 = load i32, ptr %gp0\n\
               %gp1 = getelementptr inbounds i32, ptr %gp0, i64 1\n\
               %s1 = load i32, ptr %gp1\n\
               %gp2 = getelementptr inbounds i32, ptr %gp0, i64 2\n\
               %s2 = load i32, ptr %gp2\n\
               %gp3 = getelementptr inbounds i32, ptr %gp0, i64 3\n\
               %s3 = load i32, ptr %gp3\n\
               br label %chk0\n\
             {lanes}\
             check_zero:\n\
               %z0 = icmp eq i32 %s0, 0\n\
               %z1 = icmp eq i32 %s1, 0\n\
               %z2 = icmp eq i32 %s2, 0\n\
               %z3 = icmp eq i32 %s3, 0\n\
               %z01 = or i1 %z0, %z1\n\
               %z23 = or i1 %z2, %z3\n\
               %zany = or i1 %z01, %z23\n\
               br i1 %zany, label %miss, label %next_group\n\
             next_group:\n\
               %a4 = add i64 %at, 4\n\
               %nat = and i64 %a4, %mask\n\
               br label %loop\n\
             miss:\n\
               ret i64 -1\n\
             slow:\n\
               %sr = tail call {RUNTIME}i64 @typhon_MapFindText(ptr @typhon_context, ptr %map, ptr %key)\n\
               ret i64 %sr\n\
             }}\n\n"
        );
    }

    for &(entry_size, is_dict) in &constants.needs_map_place_text.clone() {
        let dict_flag = usize::from(is_dict);
        let mut lanes = String::new();
        for lane in 0..4 {
            let next = if lane < 3 { format!("chk{}", lane + 1) } else { String::from("check_zero") };
            let ep = entry_ptr(entry_size, &format!("%p{lane}"), &format!("%ep{lane}"));
            let _ = write!(
                lanes,
                "chk{lane}:\n\
                   %x{lane} = xor i32 %s{lane}, %tag\n\
                   %m{lane} = icmp ult i32 %x{lane}, %size32\n\
                   br i1 %m{lane}, label %hit{lane}, label %{next}\n\
                 hit{lane}:\n\
                   %pm{lane} = and i32 %s{lane}, %mask32\n\
                   %pm64_{lane} = zext i32 %pm{lane} to i64\n\
                   %p{lane} = sub i64 %pm64_{lane}, 2\n\
                 {ep}\
                   %k{lane} = load ptr, ptr %ep{lane}\n\
                   %eqp{lane} = icmp eq ptr %k{lane}, %key\n\
                   br i1 %eqp{lane}, label %found{lane}, label %cmp{lane}\n\
                 cmp{lane}:\n\
                   %kn{lane} = icmp eq ptr %k{lane}, null\n\
                   br i1 %kn{lane}, label %{next}, label %cmpb{lane}\n\
                 cmpb{lane}:\n\
                   %ksp{lane} = getelementptr inbounds i8, ptr %k{lane}, i64 {text_size_off}\n\
                   %csz{lane} = load i32, ptr %ksp{lane}, !tbaa !{sizes_note}\n\
                   %kwp{lane} = getelementptr inbounds i8, ptr %k{lane}, i64 {text_bytes_off}\n\
                   %cw{lane} = load i64, ptr %kwp{lane}, !tbaa !{letters_note}\n\
                   %ds{lane} = xor i32 %csz{lane}, %ksz\n\
                   %ds64_{lane} = zext i32 %ds{lane} to i64\n\
                   %dw{lane} = xor i64 %cw{lane}, %kw\n\
                   %df{lane} = or i64 %ds64_{lane}, %dw{lane}\n\
                   %eq{lane} = icmp eq i64 %df{lane}, 0\n\
                   br i1 %eq{lane}, label %found{lane}, label %{next}\n\
                 found{lane}:\n\
                   ret i64 %p{lane}\n"
            );
        }
        let room_check = if is_dict {
            "  %need = add nuw i64 %len, 1\n  %has_room = icmp ult i64 %need, %room\n"
        } else {
            "  %has_room = icmp ult i64 %len, %room\n"
        };
        let insert_ep = entry_ptr(entry_size, "%len", "%ins_ep");
        let mut zero_val = String::new();
        if is_dict {
            for off in (8..entry_size).step_by(8) {
                let _ = write!(
                    zero_val,
                    "  %zv{off} = getelementptr inbounds i8, ptr %ins_ep, i64 {off}\n  store i64 0, ptr %zv{off}\n"
                );
            }
        }
        let _ = write!(
            functions,
            "define internal {OWN} i64 @map_place_text_{entry_size}_{dict_flag}(ptr %map, ptr %key) nounwind #0 {{\n\
             entry:\n\
               %sp = getelementptr inbounds i8, ptr %map, i64 {MAP_SIZE}\n\
               %size32 = load i32, ptr %sp\n\
               %empty = icmp eq i32 %size32, 0\n\
               %kn = icmp eq ptr %key, null\n\
               %bad0 = or i1 %empty, %kn\n\
               br i1 %bad0, label %slow, label %check_len, !prof !0\n\
             check_len:\n\
               %szp = getelementptr inbounds i8, ptr %key, i64 {text_size_off}\n\
               %ksz = load i32, ptr %szp, !tbaa !{sizes_note}\n\
               %short = icmp ule i32 %ksz, 8\n\
               br i1 %short, label %probe_init, label %slow, !prof !1\n\
             probe_init:\n\
               %wp = getelementptr inbounds i8, ptr %key, i64 {text_bytes_off}\n\
               %kw = load i64, ptr %wp, !tbaa !{letters_note}\n\
               %seed = load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {CONTEXT_SEED})\n\
               %a = xor i64 %kw, {factor_i64}\n\
               %a128 = zext i64 %a to i128\n\
               %b128 = zext i64 %seed to i128\n\
               %prod = mul i128 %a128, %b128\n\
               %lo = trunc i128 %prod to i64\n\
               %hi128 = lshr i128 %prod, 64\n\
               %hi = trunc i128 %hi128 to i64\n\
               %folded = xor i64 %lo, %hi\n\
               %ksz64 = zext i32 %ksz to i64\n\
               %hash = xor i64 %folded, %ksz64\n\
               %mask32 = sub i32 %size32, 1\n\
               %tm = mul i64 %hash, {factor_i64}\n\
               %th = lshr i64 %tm, 32\n\
               %t32 = trunc i64 %th to i32\n\
               %nm32 = xor i32 %mask32, -1\n\
               %tmk = and i32 %t32, %nm32\n\
               %tag = or i32 %tmk, -2147483648\n\
               %size = zext i32 %size32 to i64\n\
               %mask = zext i32 %mask32 to i64\n\
               %gmask = and i64 %mask, -4\n\
               %at0 = and i64 %hash, %gmask\n\
               %tp = getelementptr inbounds i8, ptr %map, i64 {MAP_TABLE}\n\
               %table = load ptr, ptr %tp\n\
               %ip = getelementptr inbounds i8, ptr %map, i64 8\n\
               %items = load ptr, ptr %ip, !tbaa !{items_part}\n\
               br label %loop\n\
             loop:\n\
               %at = phi i64 [ %at0, %probe_init ], [ %nat, %next_group ]\n\
               %gp0 = getelementptr inbounds i32, ptr %table, i64 %at\n\
               %s0 = load i32, ptr %gp0\n\
               %gp1 = getelementptr inbounds i32, ptr %gp0, i64 1\n\
               %s1 = load i32, ptr %gp1\n\
               %gp2 = getelementptr inbounds i32, ptr %gp0, i64 2\n\
               %s2 = load i32, ptr %gp2\n\
               %gp3 = getelementptr inbounds i32, ptr %gp0, i64 3\n\
               %s3 = load i32, ptr %gp3\n\
               br label %chk0\n\
             {lanes}\
             check_zero:\n\
               %z0 = icmp eq i32 %s0, 0\n\
               %z1 = icmp eq i32 %s1, 0\n\
               %z2 = icmp eq i32 %s2, 0\n\
               %z3 = icmp eq i32 %s3, 0\n\
               %z01 = or i1 %z0, %z1\n\
               %z23 = or i1 %z2, %z3\n\
               %zany = or i1 %z01, %z23\n\
               br i1 %zany, label %try_insert, label %next_group\n\
             next_group:\n\
               %a4 = add i64 %at, 4\n\
               %nat = and i64 %a4, %mask\n\
               br label %loop\n\
             try_insert:\n\
               %gonep = getelementptr inbounds i8, ptr %map, i64 {MAP_GONE}\n\
               %gone = load i32, ptr %gonep\n\
               %no_gone = icmp eq i32 %gone, 0\n\
               %lp = getelementptr inbounds i8, ptr %map, i64 16\n\
               %len = load i64, ptr %lp, !tbaa !{len_part}\n\
               %rp = getelementptr inbounds i8, ptr %map, i64 24\n\
               %room = load i64, ptr %rp, !tbaa !{room_part}\n\
               %size2 = shl nuw i64 %size, 1\n\
               %limit = udiv i64 %size2, 3\n\
               %under = icmp ult i64 %len, %limit\n\
             {room_check}\
               %ok1 = and i1 %under, %has_room\n\
               %can_ins = and i1 %no_gone, %ok1\n\
               br i1 %can_ins, label %insert, label %slow, !prof !1\n\
             insert:\n\
               %f23 = select i1 %z2, i64 2, i64 3\n\
               %f123 = select i1 %z1, i64 1, i64 %f23\n\
               %flane = select i1 %z0, i64 0, i64 %f123\n\
               %fat = add i64 %at, %flane\n\
               %mp = getelementptr inbounds i8, ptr %map, i64 {MAP_MARKS}\n\
               %marks = load i64, ptr %mp, !tbaa !{marks_note}\n\
               %mh = mul i64 %kw, {factor_i64}\n\
               %msh = lshr i64 %mh, 58\n\
               %mbit = shl i64 1, %msh\n\
               %marks1 = or i64 %marks, %mbit\n\
               store i64 %marks1, ptr %mp, !tbaa !{marks_note}\n\
             {insert_ep}\
               store ptr %key, ptr %ins_ep\n\
             {zero_val}\
               %kh = load i64, ptr %key, !tbaa !{header}\n\
               %kfl = and i64 %kh, {forever}\n\
               %kcnt = icmp eq i64 %kfl, 0\n\
               br i1 %kcnt, label %keep_key, label %after_keep, !prof !1\n\
             keep_key:\n\
               %kh1 = add i64 %kh, 1\n\
               store i64 %kh1, ptr %key, !tbaa !{header}\n\
               br label %after_keep\n\
             after_keep:\n\
               %len1 = add nuw i64 %len, 1\n\
               store i64 %len1, ptr %lp, !tbaa !{len_part}\n\
               %len32 = trunc i64 %len to i32\n\
               %pl = add i32 %len32, 2\n\
               %snew = or i32 %tag, %pl\n\
               %ftp = getelementptr inbounds i32, ptr %table, i64 %fat\n\
               store i32 %snew, ptr %ftp\n\
               %up = getelementptr inbounds i8, ptr %map, i64 32\n\
               %used = load i64, ptr %up, !tbaa !{used_part}\n\
               %used1 = add nuw i64 %used, 1\n\
               store i64 %used1, ptr %up, !tbaa !{used_part}\n\
               %vp = getelementptr inbounds i8, ptr %map, i64 40\n\
               %ver = load i64, ptr %vp, !tbaa !{ver_part}\n\
               %ver1 = add i64 %ver, 1\n\
               store i64 %ver1, ptr %vp, !tbaa !{ver_part}\n\
               %isp = getelementptr inbounds i8, ptr %map, i64 {MAP_IS_SORTED}\n\
               store i8 0, ptr %isp\n\
               ret i64 %len\n\
             slow:\n\
               %sr = tail call {RUNTIME}i64 @typhon_MapPlaceText(ptr @typhon_context, ptr %map, ptr %key)\n\
               ret i64 %sr\n\
             }}\n\n"
        );
    }

    for &entry_size in &constants.needs_map_find_int.clone() {
        let lanes = integer_group(entry_ptr(entry_size, "%position", "%candidate_ep"));
        let _ = write!(
            functions,
            "define internal {OWN} i64 @map_find_int_{entry_size}(ptr readonly %map, i64 %key) nounwind memory(read) willreturn #0 {{\n\
             entry:\n\
               %lrg = load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {LARGE})\n\
               %small_ctx = icmp eq i64 %lrg, 0\n\
               %in_range = icmp ult i64 %key, {HASH_PRIME}\n\
               %ok = and i1 %small_ctx, %in_range\n\
               br i1 %ok, label %check_used, label %slow, !prof !1\n\
             check_used:\n\
               %up = getelementptr inbounds i8, ptr %map, i64 32\n\
               %used = load i64, ptr %up, !tbaa !{used_part}\n\
               %empty = icmp eq i64 %used, 0\n\
               br i1 %empty, label %miss, label %probe_init\n\
             probe_init:\n\
               %seed = load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {CONTEXT_SEED})\n\
               %hx = xor i64 %key, %seed\n\
               %hx128 = zext i64 %hx to i128\n\
               %prod = mul i128 %hx128, {factor_u128}\n\
               %lo = trunc i128 %prod to i64\n\
               %hi128 = lshr i128 %prod, 64\n\
               %hi = trunc i128 %hi128 to i64\n\
               %hash = xor i64 %lo, %hi\n\
               %mp = getelementptr inbounds i8, ptr %map, i64 {MAP_MARKS}\n\
               %marks = load i64, ptr %mp, !tbaa !{marks_note}\n\
               %full = icmp eq i64 %marks, -1\n\
               br i1 %full, label %probe, label %mark\n\
             mark:\n\
               %mh = mul i64 %hash, {factor_i64}\n\
               %msh = lshr i64 %mh, 58\n\
               %mbit = shl i64 1, %msh\n\
               %hit = and i64 %marks, %mbit\n\
               %maybe = icmp ne i64 %hit, 0\n\
               br i1 %maybe, label %probe, label %miss\n\
             probe:\n\
               %sp = getelementptr inbounds i8, ptr %map, i64 {MAP_SIZE}\n\
               %size32 = load i32, ptr %sp\n\
               %mask32 = sub i32 %size32, 1\n\
               %tm = mul i64 %hash, {factor_i64}\n\
               %th = lshr i64 %tm, 32\n\
               %t32 = trunc i64 %th to i32\n\
               %nm32 = xor i32 %mask32, -1\n\
               %tmk = and i32 %t32, %nm32\n\
               %tag = or i32 %tmk, -2147483648\n\
               %mask = zext i32 %mask32 to i64\n\
               %gmask = and i64 %mask, -4\n\
               %at0 = and i64 %hash, %gmask\n\
               %tp = getelementptr inbounds i8, ptr %map, i64 {MAP_TABLE}\n\
               %table = load ptr, ptr %tp\n\
               %ip = getelementptr inbounds i8, ptr %map, i64 8\n\
               %items = load ptr, ptr %ip, !tbaa !{items_part}\n\
               br label %loop\n\
             loop:\n\
               %at = phi i64 [ %at0, %probe ], [ %nat, %next_group ]\n\
               %gp0 = getelementptr inbounds i32, ptr %table, i64 %at\n\
             {lanes}\
               br i1 %zany, label %miss, label %next_group\n\
             next_group:\n\
               %a4 = add i64 %at, 4\n\
               %nat = and i64 %a4, %mask\n\
               br label %loop\n\
             miss:\n\
               ret i64 -1\n\
             slow:\n\
               %sr = tail call {RUNTIME}i64 @typhon_MapFindInt(ptr @typhon_context, ptr %map, i64 %key)\n\
               ret i64 %sr\n\
             }}\n\n"
        );
    }

    for &entry_size in &constants.needs_map_place_int.clone() {
        let lanes = integer_group(entry_ptr(entry_size, "%position", "%candidate_ep"));
        let insert_ep = entry_ptr(entry_size, "%len", "%ins_ep");
        let mut zero_val = String::new();
        for off in (8..entry_size).step_by(8) {
            let _ = write!(
                zero_val,
                "  %zv{off} = getelementptr inbounds i8, ptr %ins_ep, i64 {off}\n  store i64 0, ptr %zv{off}\n"
            );
        }
        let _ = write!(
            functions,
            "define internal {OWN} i64 @map_place_int_{entry_size}(ptr %map, i64 %key) nounwind #0 {{\n\
             entry:\n\
               %lrg = load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {LARGE})\n\
               %small_ctx = icmp eq i64 %lrg, 0\n\
               %in_range = icmp ult i64 %key, {HASH_PRIME}\n\
               %sp = getelementptr inbounds i8, ptr %map, i64 {MAP_SIZE}\n\
               %size32 = load i32, ptr %sp\n\
               %has_tbl = icmp ne i32 %size32, 0\n\
               %ok0 = and i1 %small_ctx, %in_range\n\
               %ok = and i1 %ok0, %has_tbl\n\
               br i1 %ok, label %probe_init, label %slow, !prof !1\n\
             probe_init:\n\
               %seed = load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {CONTEXT_SEED})\n\
               %hx = xor i64 %key, %seed\n\
               %hx128 = zext i64 %hx to i128\n\
               %prod = mul i128 %hx128, {factor_u128}\n\
               %lo = trunc i128 %prod to i64\n\
               %hi128 = lshr i128 %prod, 64\n\
               %hi = trunc i128 %hi128 to i64\n\
               %hash = xor i64 %lo, %hi\n\
               %mask32 = sub i32 %size32, 1\n\
               %tm = mul i64 %hash, {factor_i64}\n\
               %th = lshr i64 %tm, 32\n\
               %t32 = trunc i64 %th to i32\n\
               %nm32 = xor i32 %mask32, -1\n\
               %tmk = and i32 %t32, %nm32\n\
               %tag = or i32 %tmk, -2147483648\n\
               %size = zext i32 %size32 to i64\n\
               %mask = zext i32 %mask32 to i64\n\
               %gmask = and i64 %mask, -4\n\
               %at0 = and i64 %hash, %gmask\n\
               %tp = getelementptr inbounds i8, ptr %map, i64 {MAP_TABLE}\n\
               %table = load ptr, ptr %tp\n\
               %ip = getelementptr inbounds i8, ptr %map, i64 8\n\
               %items = load ptr, ptr %ip, !tbaa !{items_part}\n\
               br label %loop\n\
             loop:\n\
               %at = phi i64 [ %at0, %probe_init ], [ %nat, %next_group ]\n\
               %gp0 = getelementptr inbounds i32, ptr %table, i64 %at\n\
             {lanes}\
               br i1 %zany, label %try_insert, label %next_group\n\
             next_group:\n\
               %a4 = add i64 %at, 4\n\
               %nat = and i64 %a4, %mask\n\
               br label %loop\n\
             try_insert:\n\
               %gonep = getelementptr inbounds i8, ptr %map, i64 {MAP_GONE}\n\
               %gone = load i32, ptr %gonep\n\
               %no_gone = icmp eq i32 %gone, 0\n\
               %lp = getelementptr inbounds i8, ptr %map, i64 16\n\
               %len = load i64, ptr %lp, !tbaa !{len_part}\n\
               %rp = getelementptr inbounds i8, ptr %map, i64 24\n\
               %room = load i64, ptr %rp, !tbaa !{room_part}\n\
               %size2 = shl nuw i64 %size, 1\n\
               %limit = udiv i64 %size2, 3\n\
               %under = icmp ult i64 %len, %limit\n\
               %need = add nuw i64 %len, 1\n\
               %has_room = icmp ult i64 %need, %room\n\
               %ok1 = and i1 %under, %has_room\n\
               %can_ins = and i1 %no_gone, %ok1\n\
               br i1 %can_ins, label %insert, label %slow, !prof !1\n\
             insert:\n\
               %first = call i32 @llvm.cttz.i32(i32 %empty_slots, i1 true)\n\
               %flane = zext i32 %first to i64\n\
               %fat = add i64 %at, %flane\n\
               %mp = getelementptr inbounds i8, ptr %map, i64 {MAP_MARKS}\n\
               %marks = load i64, ptr %mp, !tbaa !{marks_note}\n\
               %mh = mul i64 %hash, {factor_i64}\n\
               %msh = lshr i64 %mh, 58\n\
               %mbit = shl i64 1, %msh\n\
               %marks1 = or i64 %marks, %mbit\n\
               store i64 %marks1, ptr %mp, !tbaa !{marks_note}\n\
             {insert_ep}\
               store i64 %key, ptr %ins_ep\n\
             {zero_val}\
               %len1 = add nuw i64 %len, 1\n\
               store i64 %len1, ptr %lp, !tbaa !{len_part}\n\
               %len32 = trunc i64 %len to i32\n\
               %pl = add i32 %len32, 2\n\
               %snew = or i32 %tag, %pl\n\
               %ftp = getelementptr inbounds i32, ptr %table, i64 %fat\n\
               store i32 %snew, ptr %ftp\n\
               %up = getelementptr inbounds i8, ptr %map, i64 32\n\
               %used = load i64, ptr %up, !tbaa !{used_part}\n\
               %used1 = add nuw i64 %used, 1\n\
               store i64 %used1, ptr %up, !tbaa !{used_part}\n\
               %vp = getelementptr inbounds i8, ptr %map, i64 40\n\
               %ver = load i64, ptr %vp, !tbaa !{ver_part}\n\
               %ver1 = add i64 %ver, 1\n\
               store i64 %ver1, ptr %vp, !tbaa !{ver_part}\n\
               %isp = getelementptr inbounds i8, ptr %map, i64 {MAP_IS_SORTED}\n\
               store i8 0, ptr %isp\n\
               ret i64 %len\n\
             slow:\n\
               %sr = tail call {RUNTIME}i64 @typhon_MapPlaceInt(ptr @typhon_context, ptr %map, i64 %key)\n\
               ret i64 %sr\n\
             }}\n\n"
        );
    }
}

/// Compare all four tags at once. If a tag matches but the key does not,
/// the runtime checks the other slots, including any with the same tag.
fn integer_group(entry: String) -> String {
    format!(
        "  %group = load <4 x i32>, ptr %gp0, align 4\n\
           %upper = insertelement <4 x i32> poison, i32 %nm32, i32 0\n\
           %upper4 = shufflevector <4 x i32> %upper, <4 x i32> poison, <4 x i32> zeroinitializer\n\
           %tags = and <4 x i32> %group, %upper4\n\
           %want = insertelement <4 x i32> poison, i32 %tag, i32 0\n\
           %want4 = shufflevector <4 x i32> %want, <4 x i32> poison, <4 x i32> zeroinitializer\n\
           %matches = icmp eq <4 x i32> %tags, %want4\n\
           %bits = bitcast <4 x i1> %matches to i4\n\
           %none = icmp eq i4 %bits, 0\n\
           br i1 %none, label %check_zero, label %candidate\n\
         candidate:\n\
           %bits32 = zext i4 %bits to i32\n\
           %lane = call i32 @llvm.cttz.i32(i32 %bits32, i1 true)\n\
           %slot = extractelement <4 x i32> %group, i32 %lane\n\
           %number = and i32 %slot, %mask32\n\
           %wide = zext i32 %number to i64\n\
           %position = sub i64 %wide, 2\n\
         {entry}\
           %value = load i64, ptr %candidate_ep\n\
           %equal = icmp eq i64 %value, %key\n\
           br i1 %equal, label %found, label %slow, !prof !1\n\
         found:\n\
           ret i64 %position\n\
         check_zero:\n\
           %empty4 = icmp eq <4 x i32> %group, zeroinitializer\n\
           %empty_bits = bitcast <4 x i1> %empty4 to i4\n\
           %empty_slots = zext i4 %empty_bits to i32\n\
           %zany = icmp ne i32 %empty_slots, 0\n"
    )
}
