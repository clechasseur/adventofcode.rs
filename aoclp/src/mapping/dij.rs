//! Relatively bare-bones implementation of [Dijkstra's pathfinding algorithm].
//!
//! [Dijkstra's pathfinding algorithm]: https://en.wikipedia.org/wiki/Dijkstra%27s_algorithm

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// Trait representing the graph in which we want to find paths.
pub trait Graph<T> {
    /// Returns all nodes that are direct neighbours of the given node in the graph.
    fn neighbours(&self, node: &T) -> impl Iterator<Item = T>;

    /// Calculates the distance between the two given graph nodes.
    ///
    /// ## Notes
    ///
    /// The default implementation assumes that the distance between every
    /// neighbouring nodes in the graph is 1.
    fn dist(&self, a: &T, b: &T) -> usize {
        let (_, _) = (a, b);
        1
    }
}

/// Output of the pathfinding, returned by [`build`].
pub struct Output<T> {
    /// Maps graph nodes to the length of the shortest path between that node and the
    /// starting node (as passed to [`build`]).
    pub dist: HashMap<T, usize>,

    /// Maps graph nodes to the previous node in the shortest path from that node to the
    /// starting node (as passed to [`build`]).
    pub prev: HashMap<T, T>,
}

/// Uses [Dijkstra's pathfinding algorithm] to travel the given [`Graph`], finding the shortest
/// path from the `start` node to each node in the graph we can reach from the start.
///
/// See [`Output`] for information on how the result is returned.
///
/// [Dijkstra's pathfinding algorithm]: https://en.wikipedia.org/wiki/Dijkstra%27s_algorithm
pub fn build<T, G>(graph: &G, start: T) -> Output<T>
where
    T: Clone + Eq + Hash,
    G: Graph<T>,
{
    let mut dist = HashMap::new();
    let mut prev = HashMap::new();
    dist.insert(start.clone(), 0);

    let mut q = HashSet::new();
    q.insert(start.clone());

    while !q.is_empty() {
        let u = q
            .iter()
            .map(|n| (n.clone(), dist.get(n).copied().unwrap_or(usize::MAX)))
            .min_by_key(|(_, u_dist)| *u_dist);
        match u {
            None => break,
            Some((u, u_dist)) => {
                q.remove(&u);
                graph.neighbours(&u).for_each(|v| {
                    let alt = u_dist + graph.dist(&u, &v);
                    match dist.entry(v.clone()) {
                        Entry::Vacant(e) => {
                            q.insert(v.clone());
                            e.insert(alt);
                            prev.insert(v, u.clone());
                        },
                        Entry::Occupied(mut e) if alt < *e.get() => {
                            e.insert(alt);
                            prev.insert(v, u.clone());
                        },
                        _ => (),
                    }
                });
            },
        }
    }

    Output { dist, prev }
}

/// Using the [`prev`] map of a Dijkstra [`Output`] (as returned by [`build`]), assembles the
/// path from the given `start` node to the given `end` node and returns an iterator of all nodes
/// on that path, from `start` to `end`.
///
/// [`prev`]: Output::prev
pub fn assemble_path<T>(prev: &HashMap<T, T>, start: &T, end: &T) -> impl Iterator<Item = T>
where
    T: Clone + Eq + Hash,
{
    let mut path = Vec::new();
    let mut n = end.clone();
    while n != *start {
        path.push(n.clone());
        n = match prev.get(&n) {
            Some(p) => p.clone(),
            None => break,
        }
    }
    path.push(start.clone());
    path.into_iter().rev()
}
