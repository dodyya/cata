use crate::fix::{cata, in_, Fix};
use crate::functor::Functor;
use std::marker::PhantomData;

// One layer of a list. `R` is the recursive slot.
pub enum ListF<A, R> {
    NilF,
    ConsF(A, R),
}

// Tag for ListF with element type A. Carries no data; A is phantom.
pub struct ListFunctor<A>(PhantomData<A>);

impl<A> Functor for ListFunctor<A> {
    type Layer<R> = ListF<A, R>;
    fn fmap<R, S>(layer: ListF<A, R>, mut g: impl FnMut(R) -> S) -> ListF<A, S> {
        match layer {
            ListF::NilF => ListF::NilF,
            ListF::ConsF(a, r) => ListF::ConsF(a, g(r)),
        }
    }
}

// Applying Fix to stuff makes recursive structures!!
pub type List<A> = Fix<ListFunctor<A>>;

pub fn nil<A>() -> List<A> {
    in_::<ListFunctor<A>>(ListF::NilF)
}
pub fn cons<A>(x: A, xs: List<A>) -> List<A> {
    in_::<ListFunctor<A>>(ListF::ConsF(x, xs))
}

pub fn len_list(xs: List<i32>) -> i32 {
    let alg = |layer: ListF<i32, i32>| match layer {
        ListF::NilF => 0,
        ListF::ConsF(_, acc) => 1 + acc,
    };
    cata(&alg, xs)
}

pub fn sum_list(xs: List<i32>) -> i32 {
    let alg = |layer: ListF<i32, i32>| match layer {
        ListF::NilF => 0,
        ListF::ConsF(x, acc) => x + acc,
    };
    cata(&alg, xs)
}
