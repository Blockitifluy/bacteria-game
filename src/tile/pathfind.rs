//! Uses the a-star algorithm to pathfind between tiles.
use std::collections::{BinaryHeap, HashMap};

// credits: https://tuttlem.github.io/2024/11/06/a-star-pathfinding-algorithm.html

use ultraviolet::{IVec2, Vec2};

use crate::tile::{
    manager::TileManager,
    mesh::TileMesh,
    util::{global_coord_to_global, global_to_global_coord},
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    /// The position of the node
    pub pos: IVec2,
    /// Cost from start to this node
    pub g_cost: i32,
    /// Estimated cost from this node to goal
    pub h_cost: i32,
}

impl Node {
    const fn f_cost(&self) -> i32 {
        self.g_cost + self.h_cost
    }
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.f_cost().cmp(&self.f_cost())
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// The a-star pathfinding algorithm.
/// # Parameters
/// - `start`: the start position,
/// - `goal`: the end goal,
/// - `neighbours`: the neighbours function,
/// - `cost`: the cost function,
/// - `heuristic`: the heuristic function
/// # Generic Parameters
/// - `Neighbours`: Function to get valid neighbours,
/// - `Cost`: The get the costs of a path,
/// - `Heuristic`: Estimations
/// # Returns
/// Returns [`None`], when no path is found, but returns [`Some`] if a path has been found; with
/// the positions.
pub fn a_star<Neighbours, Cost, Heuristic>(
    start: IVec2,
    goal: IVec2,
    mut neighbours: Neighbours,
    mut cost: Cost,
    mut heuristic: Heuristic,
) -> Option<Vec<IVec2>>
where
    Neighbours: FnMut(IVec2) -> Vec<IVec2>,
    Cost: FnMut(IVec2, IVec2) -> i32,
    Heuristic: FnMut(IVec2, IVec2) -> i32,
{
    let mut open_set = BinaryHeap::new();
    let mut came_from = HashMap::new();
    let mut g_costs = HashMap::new();
    open_set.push(Node {
        pos: start,
        g_cost: 0,
        h_cost: heuristic(start, goal),
    });
    g_costs.insert(start, 0);

    while let Some(current) = open_set.pop() {
        if current.pos == goal {
            return Some(reconstruct_path(&came_from, current.pos));
        }

        for neighbor in neighbours(current.pos) {
            let tentative_g_cost = g_costs[&current.pos] + cost(current.pos, neighbor);

            if tentative_g_cost < *g_costs.get(&neighbor).unwrap_or(&i32::MAX) {
                came_from.insert(neighbor, current.pos);
                g_costs.insert(neighbor, tentative_g_cost);
                open_set.push(Node {
                    pos: neighbor,
                    g_cost: tentative_g_cost,
                    h_cost: heuristic(neighbor, goal),
                });
            }
        }
    }

    None
}

fn reconstruct_path(came_from: &HashMap<IVec2, IVec2>, mut current: IVec2) -> Vec<IVec2> {
    let mut path = Vec::new();
    while let Some(&prev) = came_from.get(&current) {
        path.push(current);
        current = prev;
    }
    path.reverse();
    path
}

fn get_neighbours(pos: IVec2, manager: &TileManager) -> Vec<IVec2> {
    let directions = [
        IVec2::unit_y(),
        -IVec2::unit_y(),
        IVec2::unit_x(),
        -IVec2::unit_x(),
    ];
    directions
        .into_iter()
        .map(|dir| pos + dir)
        .filter(|near| {
            manager
                .get_tile_def_at_global(*near)
                .is_some_and(|def| !def.is_collidable)
        })
        .collect()
}

fn move_cost(manager: &TileManager, _from: IVec2, to: IVec2) -> i32 {
    let Some(tile_def) = manager.get_tile_def_at_global(to) else {
        return 1;
    };

    tile_def.cost
}

const fn manhattan_heuristic(pos: IVec2, goal: IVec2) -> i32 {
    (pos.x - goal.x).abs() + (pos.y - goal.y).abs()
}

/// Finds a path to a goal in a [`TileMesh`] with a global position.
/// # Parameters
/// - `start`: the starting position,
/// - `goal`: the end goal,
/// # Returns
/// Returns [`None`], when no path is found, but returns [`Some`] if a path has been found; with
/// the positions.
#[must_use]
pub fn find_path(start: Vec2, goal: Vec2, manager: &TileManager) -> Option<Vec<Vec2>> {
    // FIXME: with a tile scale that is not 2.0 the pathfinding algorithm doesn't work
    // The error is probably here
    let start = global_to_global_coord(start);
    let goal = global_to_global_coord(goal);

    let path = find_path_int(start, goal, manager)?;

    Some(
        path.into_iter()
            .map(|coord| global_coord_to_global(coord) + TileMesh::size_of_tile() / 2.0)
            .collect(),
    )
}

/// Finds a path to a goal in a [`TileMesh`].
/// # Parameters
/// - `start`: the starting position,
/// - `goal`: the end goal,
/// # Returns
/// Returns [`None`], when no path is found, but returns [`Some`] if a path has been found; with
/// the positions.
pub fn find_path_int(start: IVec2, goal: IVec2, manager: &TileManager) -> Option<Vec<IVec2>> {
    a_star(
        start,
        goal,
        |pos| get_neighbours(pos, manager),
        |from, to| move_cost(manager, from, to),
        manhattan_heuristic,
    )
}
