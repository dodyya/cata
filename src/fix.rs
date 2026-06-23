use crate::functor::Functor;
use crate::{algebra, coalgebra};
use std::marker::PhantomData;

// ---- Fix ----
// Fix<F> = In (F applied to Fix<F>).
pub struct Fix<F: Functor>(Box<F::Layer<Fix<F>>>);

pub fn in_<F: Functor>(layer: F::Layer<Fix<F>>) -> Fix<F> {
    Fix(Box::new(layer))
}
pub fn out<F: Functor>(x: Fix<F>) -> F::Layer<Fix<F>> {
    *x.0
}

// ---- cata ----
// cata alg = alg . fmap (cata alg) . out
// Collapses x: Fix F into type C applying alg
pub fn cata<F: Functor, C>(alg: &algebra!(F, C), x: Fix<F>) -> C {
    let layer: F::Layer<Fix<F>> = out(x);
    let mapped: F::Layer<C> = F::fmap(layer, |sub| cata(alg, sub));
    alg(mapped)

    // alg . fmap (cata alg) . out
}

// in . fmap (ana coalg) . coalg
// Expands x: C into type Fix F applying coalg.
pub fn ana<F: Functor, C>(_tag: PhantomData<F>, coalg: &coalgebra!(F, C), x: C) -> Fix<F> {
    let layer: F::Layer<C> = coalg(x);
    let mapped = F::fmap(layer, |sup| ana(PhantomData::<F>, coalg, sup));
    in_(mapped)
}

// From a seed A, doesn't actually build the entire Fix F, applying coalg, then shrinks it into type B again applying alg
pub fn hylo<F: Functor, A, B>(
    _tag: PhantomData<F>,
    alg: &algebra!(F, B),
    coalg: &coalgebra!(F, A),
    x: A,
) -> B {
    let layer = coalg(x);
    let mapped = F::fmap(layer, |s| hylo(PhantomData::<F>, alg, coalg, s));
    alg(mapped)
}
