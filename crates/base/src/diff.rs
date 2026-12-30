//! What changed between two texts, or between two lists of anything.

/// One item of the way from the old list to the new one, with how many items of the old and of the
/// new list come before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Same(usize, usize),
    Gone(usize, usize),
    New(usize, usize),
}

/// The fewest items that have to go and to come so that one list becomes the other. This is the
/// algorithm by Myers: it finds out how far each number of changes gets, starting with none.
pub fn steps<T: PartialEq>(old: &[T], new: &[T]) -> Vec<Step> {
    let (all_old, all_new) = (old.len() as isize, new.len() as isize);
    // How far the old list is read, for each number of items that it is read further than the new
    // one. That can be less than none, so they start in the middle.
    let middle = all_old + all_new + 1;
    let mut reached = vec![0; 2 * middle as usize + 1];
    // An item is added after the place on one side, or one is taken away after that on the other.
    let next = |changes: isize, lead: isize, reached: &dyn Fn(isize) -> isize| {
        let is_new = lead == -changes || lead != changes && reached(lead - 1) < reached(lead + 1);
        (is_new, if is_new { reached(lead + 1) } else { reached(lead - 1) + 1 })
    };
    let mut rounds = vec![];
    'search: for changes in 0.. {
        rounds.push(reached[(middle - changes - 1) as usize..=(middle + changes + 1) as usize].to_vec());
        for lead in (-changes..=changes).step_by(2) {
            let (_, mut at) = next(changes, lead, &|lead| reached[(middle + lead) as usize]);
            while at < all_old && at - lead < all_new && old[at as usize] == new[(at - lead) as usize] {
                at += 1;
            }
            reached[(middle + lead) as usize] = at;
            if at >= all_old && at - lead >= all_new {
                break 'search;
            }
        }
    }
    let (mut at, mut there, mut steps) = (old.len(), new.len(), vec![]);
    for (changes, reached) in rounds.iter().enumerate().rev() {
        let changes = changes as isize;
        let lead = at as isize - there as isize;
        let (is_new, start) = next(changes, lead, &|lead| reached[(changes + 1 + lead) as usize]);
        while at as isize > start {
            (at, there) = (at - 1, there - 1);
            steps.push(Step::Same(at, there));
        }
        if changes > 0 && is_new {
            there -= 1;
            steps.push(Step::New(at, there));
        } else if changes > 0 {
            at -= 1;
            steps.push(Step::Gone(at, there));
        }
    }
    steps.reverse();
    steps
}

/// Where two texts are the same: the parts in the order of both, with where each one starts in the
/// old and in the new text, and how long it is.
pub fn common_parts(old: &str, new: &str) -> Vec<(usize, usize, usize)> {
    let mut parts: Vec<(usize, usize, usize)> = vec![];
    let mut add = |at: usize, there: usize, len: usize| match parts.last_mut() {
        Some(last) if last.0 + last.2 == at && last.1 + last.2 == there => last.2 += len,
        _ => parts.push((at, there, len)),
    };
    let [old_lines, new_lines] = [old, new].map(|text| text.split_inclusive('\n').collect::<Vec<_>>());
    let (mut at, mut there) = (0, 0);
    let is_same = |step: &Step| matches!(step, Step::Same(..));
    for group in steps(&old_lines, &new_lines).chunk_by(|a, b| is_same(a) == is_same(b)) {
        let old_len =
            |step: &Step| if let Step::Same(at, _) | Step::Gone(at, _) = *step { old_lines[at].len() } else { 0 };
        let new_len =
            |step: &Step| if let Step::Same(_, at) | Step::New(_, at) = *step { new_lines[at].len() } else { 0 };
        let (len, more) = (group.iter().map(old_len).sum::<usize>(), group.iter().map(new_len).sum::<usize>());
        if is_same(&group[0]) {
            add(at, there, len);
        } else {
            // Some letters of these lines are still there.
            let (gone, come) = (&old.as_bytes()[at..at + len], &new.as_bytes()[there..there + more]);
            for step in steps(gone, come) {
                if let Step::Same(one, other) = step {
                    add(at + one, there + other, 1);
                }
            }
        }
        (at, there) = (at + len, there + more);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_lead_from_one_list_to_the_other() {
        assert_eq!(steps(b"ab", b"ab"), [Step::Same(0, 0), Step::Same(1, 1)]);
        assert_eq!(steps(b"ab", b"xb"), [Step::Gone(0, 0), Step::New(1, 0), Step::Same(1, 1)]);
        assert_eq!(steps::<u8>(b"", b""), []);
    }

    #[test]
    fn common_parts_are_the_same_in_both() {
        let old = "def f(x, y=1):\n    return x\nprint(f(2))\n";
        let new = "from a import B\ndef f(x: int, y: B = 1) -> int:\n    return x\nprint(f(2))\n";
        let parts = common_parts(old, new);
        assert!(parts.iter().all(|&(lo, there, len)| old[lo..lo + len] == new[there..there + len]));
        assert_eq!(parts.iter().map(|part| part.2).sum::<usize>(), old.len());
        assert_eq!(parts.last(), Some(&(old.len() - 27, new.len() - 27, 27)));
    }
}
