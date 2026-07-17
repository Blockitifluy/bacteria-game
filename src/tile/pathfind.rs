use std::{
    collections::{BinaryHeap, HashMap, HashSet},
    hash::Hash,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Node<C> {
    /// The position of the node
    pub pos: C,
    /// The g-cost + h-cost (total estimated cost)
    pub cost: u32,
    /// Actual cost from start
    pub g: u32,
    /// Parent node position
    pub parent: Option<C>,
}

impl<C: Eq> PartialOrd for Node<C> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        other.cost.partial_cmp(&self.cost)
    }
}

impl<C: Eq> Ord for Node<C> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.cost.cmp(&self.cost)
    }
}

pub fn a_star<C, Neighbours, Cost, Heuristic>(
    start: C,
    goal: C,
    mut neighbours: Neighbours,
    mut cost: Cost,
    mut heuristic: Heuristic,
) -> Option<Vec<C>>
where
    C: Eq + Hash + Clone + Copy,
    Neighbours: FnMut(C) -> Vec<C>,
    Cost: FnMut(C, C) -> u32,
    Heuristic: FnMut(C, C) -> u32,
{
    let mut open_set = BinaryHeap::new();
    let mut came_from: HashMap<C, C> = HashMap::new();
    let mut g_score: HashMap<C, u32> = HashMap::new();
    let mut closed_set: HashSet<C> = HashSet::new();

    g_score.insert(start, 0);
    open_set.push(Node {
        pos: start,
        cost: heuristic(start, goal),
        g: 0,
        parent: None,
    });

    while let Some(current) = open_set.pop() {
        if current.pos == goal {
            return Some(reconstruct_path(came_from, start, goal));
        }

        if closed_set.contains(&current.pos) {
            continue;
        }
        closed_set.insert(current.pos);

        for next in neighbours(current.pos) {
            if closed_set.contains(&next) {
                continue;
            }

            let tentative_g = current.g + cost(current.pos, next);
            let existing_g = g_score.get(&next).copied().unwrap_or(u32::MAX);

            if tentative_g < existing_g {
                came_from.insert(next, current.pos);
                g_score.insert(next, tentative_g);
                let f_score = tentative_g + heuristic(next, goal);
                open_set.push(Node {
                    pos: next,
                    cost: f_score,
                    g: tentative_g,
                    parent: Some(current.pos),
                });
            }
        }
    }

    None
}

/// Reconstruct the path from the `came_from` map.
fn reconstruct_path<C: Eq + Hash + Clone + Copy>(
    came_from: HashMap<C, C>,
    start: C,
    goal: C,
) -> Vec<C> {
    let mut path = Vec::new();
    let mut current = goal;
    while current != start {
        path.push(current);
        current = *came_from.get(&current).expect("path reconstruction failed");
    }

    path.push(start);
    path.reverse();
    path
}
