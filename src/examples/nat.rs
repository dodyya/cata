use crate::fix::{cata, in_, Fix};
use crate::functor::Functor;

// One layer of a natural number (aka just option)
pub struct OptionFunctor;
impl Functor for OptionFunctor {
    type Layer<R> = Option<R>;
    fn fmap<R, S>(layer: Option<R>, g: impl FnMut(R) -> S) -> Option<S> {
        layer.map(g)
    }
}

pub type Nat = Fix<OptionFunctor>;

pub fn zero() -> Nat {
    in_::<OptionFunctor>(None)
}
pub fn succ(n: Nat) -> Nat {
    in_::<OptionFunctor>(Some(n))
}
pub fn to_int(n: Nat) -> i32 {
    let alg = |layer: Option<i32>| match layer {
        None => 0,
        Some(k) => k + 1,
    };
    cata(&alg, n)
}
