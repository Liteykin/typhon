//! The marks under a line of code in a traceback.

use alloc::string::String;

/// In this order, each as often as [`Marks`] says.
const SIGNS: [char; 4] = [' ', '~', '^', '~'];

/// How often each of the [`SIGNS`] stands there, in one number. It is 0 if there are no marks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct Marks(pub u64);

impl Marks {
    pub const NONE: Marks = Marks(0);

    /// There is nothing if the line is too long for that.
    pub fn new(counts: [usize; 4]) -> Option<Marks> {
        let mut all = 0;
        for count in counts {
            all = all << 16 | u64::from(u16::try_from(count).ok()?);
        }
        Some(Marks(all))
    }

    pub fn write(self, out: &mut String) {
        write(core::array::from_fn(|index| (self.0 >> (48 - 16 * index)) as usize & 0xFFFF), out);
    }
}

/// Writes each of the [`SIGNS`] so many times.
pub fn write(counts: [usize; 4], out: &mut String) {
    for (sign, count) in SIGNS.into_iter().zip(counts) {
        out.extend(core::iter::repeat_n(sign, count));
    }
}

#[test]
fn marks_fit_into_a_number() {
    let mut out = String::new();
    Marks::new([4, 3, 2, 1]).expect("it is short").write(&mut out);
    assert_eq!(out, "    ~~~^^~");
    assert_eq!(Marks::new([0; 4]), Some(Marks::NONE));
    assert_eq!(Marks::new([0, 0, 1 << 16, 0]), None);
}
