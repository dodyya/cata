use crate::iter::{iter, StepF};
use std::cmp::Ordering;

pub fn binary_search<T: Ord>(inp: &[T], val: T) -> Option<usize> {
    // seed is (base, slice): base is where this slice starts in the original
    // input, so the index we stop on is already absolute.
    iter(
        &|(base, slice): (usize, &[T])| match slice.len() {
            0 => StepF::Stop(None),
            n => {
                let mid = n / 2;
                match slice[mid].cmp(&val) {
                    Ordering::Less => StepF::Go((base + mid + 1, &slice[mid + 1..])),
                    Ordering::Equal => StepF::Stop(Some(base + mid)),
                    Ordering::Greater => StepF::Go((base, &slice[..mid])),
                }
            }
        },
        (0, inp),
    )
}
