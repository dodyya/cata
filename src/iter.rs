use crate::coalgebra;
use crate::fix::hylo;
use crate::functor::Functor;
use std::marker::PhantomData;

pub enum StepF<Ans, R> {
    Stop(Ans),
    Go(R),
}
pub struct StepFunctor<F>(PhantomData<F>);

impl<Ans> Functor for StepFunctor<Ans> {
    type Layer<R> = StepF<Ans, R>;

    fn fmap<R, S>(layer: Self::Layer<R>, mut g: impl FnMut(R) -> S) -> Self::Layer<S> {
        match layer {
            StepF::Stop(a) => StepF::Stop(a),
            StepF::Go(r) => StepF::Go(g(r)),
        }
    }
}

// Hylo with a codiagonal? idk i dont know enough category theory to be sure
// Anyway, this is just iteration (tail recursion?), where the catamorphism
// (fold) just unwraps the result.
pub fn iter<Ans, R>(coalg: &coalgebra!(StepFunctor<Ans>, R), seed: R) -> Ans {
    hylo(
        PhantomData::<StepFunctor<Ans>>,
        &|layer: StepF<Ans, Ans>| match layer {
            StepF::Stop(found) => found,
            StepF::Go(idx) => idx,
        },
        coalg,
        seed,
    )
}
