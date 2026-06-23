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

// ---- cata ----
// cata alg = alg . fmap (cata alg) . out
// Collapses x: Fix F into type C applying alg
fn cata<F, C>(alg: &impl Fn(F::Layer<C>) -> C, x: Fix<F>) -> C
where
    F: Functor,
{
    let layer: F::Layer<Fix<F>> = out(x);
    let mapped: F::Layer<C> = F::fmap(layer, |sub| cata(alg, sub));
    alg(mapped)

    // alg . fmap (cata alg) . out
}

// in . fmap (ana coalg) . coalg
// Expands x: C into type Fix F applying coalg
fn ana<F, C>(coalg: &impl Fn(C) -> F::Layer<C>, x: C) -> Fix<F>
where
    F: Functor,
{
    let layer: F::Layer<C> = coalg(x);
    let mapped = F::fmap(layer, |sup| ana(coalg, sup));
    in_(mapped)
}

// From a seed A, doesn't actually build the entire Fix F, applying coalg, then shrinks it into type B again applying alg
fn hylo<F, A, B>(alg: &impl Fn(F::Layer<B>) -> B, coalg: &impl Fn(A) -> F::Layer<A>, x: A) -> B
where
    F: Functor,
{
    let layer = coalg(x);
    let mapped = F::fmap(layer, |s| hylo::<F, A, B>(alg, coalg, s));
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
    cata::<ListFunctor<i32>, i32>(
        &|layer| match layer {
            ListF::NilF => 0,
            ListF::ConsF(_, acc) => 1 + acc,
        },
        xs,
    )
}

fn sum_list(xs: List<i32>) -> i32 {
    cata::<ListFunctor<i32>, i32>(
        &|layer| match layer {
            ListF::NilF => 0,
            ListF::ConsF(x, acc) => x + acc,
        },
        xs,
    )
}

type Tree<A> = Fix<TreeFunctor<A>>;

fn leaf<A>() -> Tree<A> {
    in_::<TreeFunctor<A>>(TreeF::LeafF)
}
fn node<A>(x: A, l: Tree<A>, r: Tree<A>) -> Tree<A> {
    in_::<TreeFunctor<A>>(TreeF::NodeF(x, l, r))
}
fn sum_tree(t: Tree<i32>) -> i32 {
    cata::<TreeFunctor<i32>, i32>(
        &|layer| match layer {
            TreeF::LeafF => 0,
            TreeF::NodeF(a, l, r) => a + l + r,
        },
        t,
    )
}

fn count_tree(t: Tree<i32>) -> usize {
    cata::<TreeFunctor<i32>, usize>(
        &|layer| match layer {
            TreeF::LeafF => 0,
            TreeF::NodeF(_, l, r) => 1 + l + r,
        },
        t,
    )
}

fn depth_tree(t: Tree<i32>) -> usize {
    cata::<TreeFunctor<i32>, usize>(
        &|layer| match layer {
            TreeF::LeafF => 0,
            TreeF::NodeF(_, l, r) => 1 + l.max(r),
        },
        t,
    )
}

type Nat = Fix<OptionFunctor>;
fn zero() -> Nat {
    in_::<OptionFunctor>(None)
}
fn succ(n: Nat) -> Nat {
    in_::<OptionFunctor>(Some(n))
}
fn to_int(n: Nat) -> i32 {
    cata::<OptionFunctor, i32>(
        &|layer| match layer {
            None => 0,
            Some(k) => k + 1,
        },
        n,
    )
}

fn quicksort<T: PartialOrd>(list: Vec<T>) -> Vec<T> {
    fn split<T: PartialOrd>(inp: Vec<T>) -> TreeF<T, Vec<T>> {
        let mut list = inp.into_iter();
        match list.next() {
            Some(x) => {
                let (l, r) = list.partition(|y| &x > y);
                TreeF::NodeF(x, l, r)
            }
            None => TreeF::LeafF,
        }
    }
    fn merge<T>(inp: TreeF<T, Vec<T>>) -> Vec<T> {
        match inp {
            TreeF::LeafF => vec![],
            TreeF::NodeF(x, mut l, mut r) => {
                l.push(x);
                l.append(&mut r);
                l
            }
        }
    }

    hylo::<TreeFunctor<T>, Vec<T>, Vec<T>>(&merge, &split, list)
}

fn quicksort_inp<T: PartialOrd>(mut list: Vec<T>) -> Vec<T> {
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

    fn split_inp<T: PartialOrd>(s: &mut [T]) -> TreeF<(), &mut [T]> {
        if s.len() < 2 {
            TreeF::LeafF
        } else {
            let p = partition_inp(s);
            let (left, rest) = s.split_at_mut(p);
            let (_pivot, right) = rest.split_first_mut().unwrap();
            TreeF::NodeF((), left, right)
        }
    }

    ana::<TreeFunctor<()>, &mut [T]>(&split_inp, &mut list);
    list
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

    let list = vec![99i32, 88, 12, 45968, 3, -2];
    println!("Sorted: {:?}", quicksort_inp(list));
}
