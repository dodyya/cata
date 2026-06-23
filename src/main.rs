use std::cmp::Ordering;
use std::marker::PhantomData;

// ---- HKT by defunctionalization ----
// A functor is named by a *tag* type. `Layer<R>` is "this functor applied to R".
trait Functor {
    type Layer<R>;
    fn fmap<R, S>(layer: Self::Layer<R>, g: impl FnMut(R) -> S) -> Self::Layer<S>;
}

// One layer of a list. `R` is the recursive slot.
enum ListF<A, R> {
    NilF,
    ConsF(A, R),
}

// Tag for ListF with element type A. Carries no data; A is phantom.
struct ListFunctor<A>(PhantomData<A>);

impl<A> Functor for ListFunctor<A> {
    type Layer<R> = ListF<A, R>;
    fn fmap<R, S>(layer: ListF<A, R>, mut g: impl FnMut(R) -> S) -> ListF<A, S> {
        match layer {
            ListF::NilF => ListF::NilF,
            ListF::ConsF(a, r) => ListF::ConsF(a, g(r)),
        }
    }
}

// One layer of a binary tree.
enum TreeF<A, R> {
    LeafF,
    NodeF(A, R, R),
}

struct TreeFunctor<A>(PhantomData<A>);

impl<A> Functor for TreeFunctor<A> {
    type Layer<R> = TreeF<A, R>;
    fn fmap<R, S>(layer: TreeF<A, R>, mut g: impl FnMut(R) -> S) -> TreeF<A, S> {
        match layer {
            TreeF::LeafF => TreeF::LeafF,
            TreeF::NodeF(a, l, r) => TreeF::NodeF(a, g(l), g(r)),
        }
    }
}

// One layer of a natural number (aka just option)
struct OptionFunctor;
impl Functor for OptionFunctor {
    type Layer<R> = Option<R>;
    fn fmap<R, S>(layer: Option<R>, g: impl FnMut(R) -> S) -> Option<S> {
        layer.map(g)
    }
}

// ---- Fix ----
// Fix<F> = In (F applied to Fix<F>). Box is forced: Rust is strict, so without
// indirection this type would have infinite size.
struct Fix<F: Functor>(Box<F::Layer<Fix<F>>>);

fn in_<F: Functor>(layer: F::Layer<Fix<F>>) -> Fix<F> {
    Fix(Box::new(layer))
}
fn out<F: Functor>(x: Fix<F>) -> F::Layer<Fix<F>> {
    *x.0
}

// ---- Algebras and coalgebras ----
// An F-algebra collapses one functor layer (whose recursive slots already hold
// results of type C) down into a single C. It is what `cata` consumes.
// An F-coalgebra unfolds a seed C into one functor layer whose recursive slots
// hold the next seeds. It is what `ana` consumes.
//
macro_rules! algebra {
    ($f:ty, $c:ty) => { impl Fn(<$f as Functor>::Layer<$c>) -> $c };
}
macro_rules! coalgebra {
    ($f:ty, $c:ty) => { impl Fn($c) -> <$f as Functor>::Layer<$c> };
}

// ---- cata ----
// cata alg = alg . fmap (cata alg) . out
// Collapses x: Fix F into type C applying alg
fn cata<F: Functor, C>(alg: &algebra!(F, C), x: Fix<F>) -> C {
    let layer: F::Layer<Fix<F>> = out(x);
    let mapped: F::Layer<C> = F::fmap(layer, |sub| cata(alg, sub));
    alg(mapped)

    // alg . fmap (cata alg) . out
}

// in . fmap (ana coalg) . coalg
// Expands x: C into type Fix F applying coalg.
fn ana<F: Functor, C>(_tag: PhantomData<F>, coalg: &coalgebra!(F, C), x: C) -> Fix<F> {
    let layer: F::Layer<C> = coalg(x);
    let mapped = F::fmap(layer, |sup| ana(PhantomData::<F>, coalg, sup));
    in_(mapped)
}

// From a seed A, doesn't actually build the entire Fix F, applying coalg, then shrinks it into type B again applying alg
fn hylo<F: Functor, A, B>(
    _tag: PhantomData<F>,
    alg: &algebra!(F, B),
    coalg: &coalgebra!(F, A),
    x: A,
) -> B {
    let layer = coalg(x);
    let mapped = F::fmap(layer, |s| hylo(PhantomData::<F>, alg, coalg, s));
    alg(mapped)
}

// Applying Fix to stuff makes recursive structures!!
type List<A> = Fix<ListFunctor<A>>;

fn nil<A>() -> List<A> {
    in_::<ListFunctor<A>>(ListF::NilF)
}
fn cons<A>(x: A, xs: List<A>) -> List<A> {
    in_::<ListFunctor<A>>(ListF::ConsF(x, xs))
}

fn len_list(xs: List<i32>) -> i32 {
    let alg = |layer: ListF<i32, i32>| match layer {
        ListF::NilF => 0,
        ListF::ConsF(_, acc) => 1 + acc,
    };
    cata(&alg, xs)
}

fn sum_list(xs: List<i32>) -> i32 {
    let alg = |layer: ListF<i32, i32>| match layer {
        ListF::NilF => 0,
        ListF::ConsF(x, acc) => x + acc,
    };
    cata(&alg, xs)
}

type Tree<A> = Fix<TreeFunctor<A>>;

fn leaf<A>() -> Tree<A> {
    in_::<TreeFunctor<A>>(TreeF::LeafF)
}
fn node<A>(x: A, l: Tree<A>, r: Tree<A>) -> Tree<A> {
    in_::<TreeFunctor<A>>(TreeF::NodeF(x, l, r))
}
fn sum_tree(t: Tree<i32>) -> i32 {
    let alg = |layer: TreeF<i32, i32>| match layer {
        TreeF::LeafF => 0,
        TreeF::NodeF(a, l, r) => a + l + r,
    };
    cata(&alg, t)
}

fn count_tree(t: Tree<i32>) -> usize {
    let alg = |layer: TreeF<i32, usize>| match layer {
        TreeF::LeafF => 0,
        TreeF::NodeF(_, l, r) => 1 + l + r,
    };
    cata(&alg, t)
}

fn depth_tree(t: Tree<i32>) -> usize {
    let alg = |layer: TreeF<i32, usize>| match layer {
        TreeF::LeafF => 0,
        TreeF::NodeF(_, l, r) => 1 + l.max(r),
    };
    cata(&alg, t)
}

type Nat = Fix<OptionFunctor>;
fn zero() -> Nat {
    in_::<OptionFunctor>(None)
}
fn succ(n: Nat) -> Nat {
    in_::<OptionFunctor>(Some(n))
}
fn to_int(n: Nat) -> i32 {
    let alg = |layer: Option<i32>| match layer {
        None => 0,
        Some(k) => k + 1,
    };
    cata(&alg, n)
}

fn quicksort<T: PartialOrd>(list: Vec<T>) -> Vec<T> {
    let split = |inp: Vec<T>| {
        let mut inp = inp.into_iter();
        match inp.next() {
            Some(x) => {
                let (l, r) = inp.partition(|y| &x > y);
                TreeF::NodeF(x, l, r)
            }
            None => TreeF::LeafF,
        }
    };
    let merge = |inp: TreeF<T, Vec<T>>| match inp {
        TreeF::LeafF => vec![],
        TreeF::NodeF(x, mut l, mut r) => {
            l.push(x);
            l.append(&mut r);
            l
        }
    };
    hylo(PhantomData::<TreeFunctor<T>>, &merge, &split, list)
}

fn quicksort_inp<T: PartialOrd>(list: &mut [T]) {
    fn partition_inp<T: PartialOrd>(s: &mut [T]) -> usize {
        let mut store = 0;
        for j in 1..s.len() {
            if s[j] < s[0] {
                store += 1;
                s.swap(store, j);
            }
        }
        s.swap(0, store);
        store
    }

    ana(
        PhantomData::<TreeFunctor<()>>,
        &|s: &mut [T]| {
            if s.len() < 2 {
                TreeF::LeafF
            } else {
                let p = partition_inp(s);
                let (left, rest) = s.split_at_mut(p);
                let (_pivot, right) = rest.split_first_mut().unwrap();
                TreeF::NodeF((), left, right)
            }
        },
        list,
    );
}

enum StepF<Ans, R> {
    Stop(Ans),
    Go(R),
}
struct StepFunctor<F>(PhantomData<F>);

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
fn iter<Ans,R>(coalg: &coalgebra!(StepFunctor<Ans>, R), seed:R) -> Ans {
    hylo(
        PhantomData::<StepFunctor<Ans>>,
        &|layer: StepF<Ans, Ans>| match layer {
            StepF::Stop(found) => found,
            StepF::Go(idx) => idx,
        },
        coalg,
        seed
    )
}

fn binary_search<T: Ord>(inp: &[T], val: T) -> Option<usize> {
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

fn main() {
    let xs = cons(1, cons(2, cons(3, nil())));
    println!("sum_list [1,2,3] = {}", sum_list(xs));

    let t = node(
        1,
        node(2, leaf(), leaf()),
        node(3, leaf(), node(4, leaf(), leaf())),
    );
    println!("sum_tree = {}", sum_tree(t));

    let t = node(
        1,
        node(2, leaf(), leaf()),
        node(3, leaf(), node(4, leaf(), leaf())),
    );
    println!("count_tree = {}", count_tree(t));

    let three = succ(succ(succ(zero())));
    println!("to_int (S S S Z) = {}", to_int(three));

    let mut list = vec![99i32, 88, 12, 45968, 3, -2];
    quicksort_inp(&mut list);
    println!("Sorted: {:?}", list);

    // list is now sorted: [-2, 3, 12, 88, 99, 45968]
    println!("binary_search 88 = {:?}", binary_search(&list, 88));
    println!("binary_search -2 = {:?}", binary_search(&list, -2));
    println!("binary_search 45968 = {:?}", binary_search(&list, 45968));
    println!("binary_search 7 = {:?}", binary_search(&list, 7));
}
