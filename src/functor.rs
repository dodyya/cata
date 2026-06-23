// Trust me this is the only way to do it.
pub trait Functor {
    type Layer<R>;
    fn fmap<R, S>(layer: Self::Layer<R>, g: impl FnMut(R) -> S) -> Self::Layer<S>;
}

// ---- Algebras and coalgebras ----
// Given a functor F:
//
// An F-algebra is a tuple (c, shrink: F c -> c). It
// collapses one functor layer (whose recursive slots already hold
// results of type C) down into a single C. Catamorphism repeatedly applies it.
//
// An F-coalgebra is a tuple (c, grow: c -> F c). It
// unfolds a seed C into one functor layer whose recursive slots
// hold the next seeds. Anamorphism repeatedly applies it.
#[macro_export]
macro_rules! algebra {
    ($f:ty, $c:ty) => { impl Fn(<$f as $crate::functor::Functor>::Layer<$c>) -> $c };
}
#[macro_export]
macro_rules! coalgebra {
    ($f:ty, $c:ty) => { impl Fn($c) -> <$f as $crate::functor::Functor>::Layer<$c> };
}
// The above exists purely because writing the signatures is annoying.
