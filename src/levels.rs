use std::collections::{HashMap, HashSet, VecDeque};

pub type CellCoord = (i32, i32); // (row, col)

#[derive(Clone, Debug)]
pub struct ShapeDef {
    pub id: &'static str,
    pub name: &'static str,
    pub cells: &'static [CellCoord],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaserWall {
    pub r1: i32,
    pub c1: i32,
    pub r2: i32,
    pub c2: i32,
}

#[derive(Clone, Debug)]
pub struct SolutionPiece {
    pub shape_id: String,
    pub cells: Vec<CellCoord>,
    pub color_index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
    Expert,
    Master,
}

impl Difficulty {
    pub fn as_str(&self) -> &'static str {
        match self {
            Difficulty::Easy => "EASY",
            Difficulty::Medium => "MEDIUM",
            Difficulty::Hard => "HARD",
            Difficulty::Expert => "EXPERT",
            Difficulty::Master => "MASTER",
        }
    }
}

#[derive(Clone, Debug)]
pub struct LevelConfig {
    pub level: u32,
    pub grid_size: usize,
    pub difficulty: Difficulty,
    pub allowed_shape_ids: Vec<String>,
    pub laser_walls: Vec<LaserWall>,
    pub solution: Vec<SolutionPiece>,
    pub par_time_sec: f32,
    pub wisdom_reward: u32,
    pub biome_index: usize,
}

pub const SHAPE_LIBRARY: &[ShapeDef] = &[
    ShapeDef { id: "DOMINO", name: "2-Bar",     cells: &[(0, 0), (0, 1)] },
    ShapeDef { id: "I3",     name: "3-Bar",     cells: &[(0, 0), (0, 1), (0, 2)] },
    ShapeDef { id: "L3",     name: "Mini-L",    cells: &[(0, 0), (1, 0), (1, 1)] },
    ShapeDef { id: "SQ2",    name: "2x2 Cube",  cells: &[(0, 0), (0, 1), (1, 0), (1, 1)] },
    ShapeDef { id: "I4",     name: "4-Bar",     cells: &[(0, 0), (0, 1), (0, 2), (0, 3)] },
    ShapeDef { id: "L4",     name: "L-Shape",   cells: &[(0, 0), (1, 0), (2, 0), (2, 1)] },
    ShapeDef { id: "T4",     name: "T-Shape",   cells: &[(0, 0), (0, 1), (0, 2), (1, 1)] },
    ShapeDef { id: "Z4",     name: "Z-Shape",   cells: &[(0, 0), (0, 1), (1, 1), (1, 2)] },
    ShapeDef { id: "RECT23", name: "2x3 Block", cells: &[(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)] },
    ShapeDef { id: "PLUS5",  name: "Plus",      cells: &[(0, 1), (1, 0), (1, 1), (1, 2), (2, 1)] },
    ShapeDef { id: "L5",     name: "Long-L",    cells: &[(0, 0), (1, 0), (2, 0), (2, 1), (2, 2)] },
    ShapeDef { id: "U5",     name: "U-Shape",   cells: &[(0, 0), (0, 2), (1, 0), (1, 1), (1, 2)] },
];

pub fn get_shape_def(id: &str) -> Option<&'static ShapeDef> {
    SHAPE_LIBRARY.iter().find(|s| s.id == id)
}

pub fn normalize_cells(cells: &[CellCoord]) -> Vec<CellCoord> {
    if cells.is_empty() {
        return Vec::new();
    }
    let mut min_r = i32::MAX;
    let mut min_c = i32::MAX;
    for &(r, c) in cells {
        if r < min_r { min_r = r; }
        if c < min_c { min_c = c; }
    }
    let mut out: Vec<CellCoord> = cells.iter().map(|&(r, c)| (r - min_r, c - min_c)).collect();
    out.sort_unstable();
    out
}

pub fn cells_signature(cells: &[CellCoord]) -> Vec<CellCoord> {
    normalize_cells(cells)
}

pub fn get_shape_orientations(cells: &[CellCoord]) -> Vec<Vec<CellCoord>> {
    let mut seen: HashSet<Vec<CellCoord>> = HashSet::new();
    let mut out: Vec<Vec<CellCoord>> = Vec::new();
    let mut cur: Vec<CellCoord> = cells.to_vec();

    for _flip in 0..2 {
        for _rot in 0..4 {
            let norm = normalize_cells(&cur);
            if seen.insert(norm.clone()) {
                out.push(norm);
            }
            cur = cur.iter().map(|&(r, c)| (c, -r)).collect();
        }
        cur = cells.iter().map(|&(r, c)| (r, -c)).collect();
    }
    out
}

pub fn edge_key(r1: i32, c1: i32, r2: i32, c2: i32) -> (i32, i32, i32, i32) {
    if r1 < r2 || (r1 == r2 && c1 < c2) {
        (r1, c1, r2, c2)
    } else {
        (r2, c2, r1, c1)
    }
}

pub fn is_connected_without_crossing_lasers(
    cells: &[CellCoord],
    laser_set: &HashSet<(i32, i32, i32, i32)>,
) -> bool {
    if cells.is_empty() {
        return false;
    }
    let cell_set: HashSet<CellCoord> = cells.iter().copied().collect();
    let mut visited: HashSet<CellCoord> = HashSet::new();
    let mut queue: VecDeque<CellCoord> = VecDeque::new();
    queue.push_back(cells[0]);
    visited.insert(cells[0]);

    let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    while let Some((r, c)) = queue.pop_front() {
        for (dr, dc) in dirs {
            let nr = r + dr;
            let nc = c + dc;
            let next = (nr, nc);
            if cell_set.contains(&next)
                && !visited.contains(&next)
                && !laser_set.contains(&edge_key(r, c, nr, nc))
            {
                visited.insert(next);
                queue.push_back(next);
            }
        }
    }
    visited.len() == cells.len()
}

pub fn match_allowed_shape(
    cells: &[CellCoord],
    allowed_shape_ids: &[String],
    laser_set: &HashSet<(i32, i32, i32, i32)>,
) -> Option<String> {
    if cells.len() < 2 {
        return None;
    }
    if !is_connected_without_crossing_lasers(cells, laser_set) {
        return None;
    }
    let sig = cells_signature(cells);
    for id in allowed_shape_ids {
        if let Some(def) = get_shape_def(id) {
            let orients = get_shape_orientations(def.cells);
            if orients.iter().any(|o| o == &sig) {
                return Some(id.clone());
            }
        }
    }
    None
}

// Deterministic Mulberry32 PRNG matching the original JS generator
struct Mulberry32 {
    state: u32,
}

impl Mulberry32 {
    fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6D2B_79F5);
        let mut t = (self.state ^ (self.state >> 15)).wrapping_mul(1 | self.state);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }

    fn shuffle<T>(&mut self, slice: &mut [T]) {
        if slice.len() <= 1 {
            return;
        }
        for i in (1..slice.len()).rev() {
            let j = (self.next_f64() * ((i + 1) as f64)) as usize;
            slice.swap(i, j.min(i));
        }
    }
}

fn tile_grid(
    grid_size: usize,
    shape_ids: &[&str],
    rng: &mut Mulberry32,
    max_steps: usize,
) -> Option<Vec<SolutionPiece>> {
    let mut occupied = vec![vec![false; grid_size]; grid_size];
    let orients_by_shape: Vec<(&str, Vec<Vec<CellCoord>>)> = shape_ids
        .iter()
        .filter_map(|&id| get_shape_def(id).map(|def| (id, get_shape_orientations(def.cells))))
        .collect();

    let mut placed: Vec<SolutionPiece> = Vec::new();
    let mut steps = 0usize;

    fn backtrack(
        grid_size: usize,
        occupied: &mut [Vec<bool>],
        orients_by_shape: &[(&str, Vec<Vec<CellCoord>>)],
        placed: &mut Vec<SolutionPiece>,
        rng: &mut Mulberry32,
        steps: &mut usize,
        max_steps: usize,
    ) -> bool {
        *steps += 1;
        if *steps > max_steps {
            return false;
        }
        let mut target = None;
        'outer: for r in 0..grid_size {
            for c in 0..grid_size {
                if !occupied[r][c] {
                    target = Some((r as i32, c as i32));
                    break 'outer;
                }
            }
        }
        let Some((tr, tc)) = target else {
            return true;
        };

        let mut candidates: Vec<(&str, Vec<CellCoord>)> = Vec::new();
        for (id, orients) in orients_by_shape {
            for orient in orients {
                let (ar, ac) = orient[0];
                let dr = tr - ar;
                let dc = tc - ac;
                let mut ok = true;
                let mut abs_cells = Vec::with_capacity(orient.len());
                for &(or, oc) in orient {
                    let r = or + dr;
                    let c = oc + dc;
                    if r < 0
                        || r >= grid_size as i32
                        || c < 0
                        || c >= grid_size as i32
                        || occupied[r as usize][c as usize]
                    {
                        ok = false;
                        break;
                    }
                    abs_cells.push((r, c));
                }
                if ok {
                    candidates.push((*id, abs_cells));
                }
            }
        }

        rng.shuffle(&mut candidates);

        for (shape_id, cells) in candidates {
            for &(r, c) in &cells {
                occupied[r as usize][c as usize] = true;
            }
            let color_index = placed.len() % 5;
            placed.push(SolutionPiece {
                shape_id: shape_id.to_string(),
                cells: cells.clone(),
                color_index,
            });
            if backtrack(grid_size, occupied, orients_by_shape, placed, rng, steps, max_steps) {
                return true;
            }
            placed.pop();
            for &(r, c) in &cells {
                occupied[r as usize][c as usize] = false;
            }
        }
        false
    }

    if backtrack(
        grid_size,
        &mut occupied,
        &orients_by_shape,
        &mut placed,
        rng,
        &mut steps,
        max_steps,
    ) {
        Some(placed)
    } else {
        None
    }
}

#[derive(Default)]
pub struct LevelCache {
    cache: HashMap<u32, LevelConfig>,
}

impl LevelCache {
    pub fn get(&mut self, level_num: u32) -> LevelConfig {
        let lvl = level_num.clamp(1, 100);
        if let Some(cfg) = self.cache.get(&lvl) {
            return cfg.clone();
        }
        let cfg = generate_level(lvl);
        self.cache.insert(lvl, cfg.clone());
        cfg
    }
}

pub fn generate_level(lvl: u32) -> LevelConfig {
    let (grid_size, difficulty, shape_pool, laser_ratio): (usize, Difficulty, Vec<&str>, f32) =
        if lvl == 1 {
            (4, Difficulty::Easy, vec!["L4", "SQ2"], 0.25)
        } else if lvl == 2 {
            (5, Difficulty::Easy, vec!["L3", "I3", "SQ2"], 0.28)
        } else if lvl <= 10 {
            let presets: &[&[&str]] = &[
                &["L4", "SQ2", "L3"],
                &["L3", "I3", "DOMINO"],
                &["T4", "L4", "I3"],
                &["L3", "I3", "SQ2"],
                &["I4", "L4", "L3"],
            ];
            let gs = if lvl <= 4 { 4 } else { 5 };
            let lr = if lvl >= 3 { 0.26 } else { 0.18 };
            (gs, Difficulty::Easy, presets[((lvl - 1) as usize) % presets.len()].to_vec(), lr)
        } else if lvl <= 30 {
            let presets: &[&[&str]] = &[
                &["L4", "I3", "SQ2"],
                &["T4", "L4", "I4"],
                &["RECT23", "L3", "I3"],
                &["Z4", "L4", "SQ2"],
                &["L4", "T4", "I3"],
            ];
            (6, Difficulty::Medium, presets[((lvl - 11) as usize) % presets.len()].to_vec(), 0.30)
        } else if lvl <= 60 {
            let presets: &[&[&str]] = &[
                &["T4", "Z4", "L4", "SQ2"],
                &["RECT23", "L4", "I3"],
                &["L5", "L3", "I3"],
                &["U5", "L4", "I3", "DOMINO"],
                &["PLUS5", "L4", "L3", "DOMINO"],
            ];
            (6, Difficulty::Hard, presets[((lvl - 31) as usize) % presets.len()].to_vec(), 0.34)
        } else if lvl <= 85 {
            let presets: &[&[&str]] = &[
                &["L4", "T4", "I3", "L3"],
                &["Z4", "L4", "I3", "SQ2"],
                &["RECT23", "L4", "I3", "L3"],
                &["L5", "L4", "L3", "I3"],
            ];
            (7, Difficulty::Expert, presets[((lvl - 61) as usize) % presets.len()].to_vec(), 0.36)
        } else {
            let presets: &[&[&str]] = &[
                &["T4", "Z4", "L4", "I3"],
                &["U5", "L4", "I3", "L3"],
                &["PLUS5", "L4", "L3", "I3"],
                &["RECT23", "T4", "L3", "I3"],
            ];
            (7, Difficulty::Master, presets[((lvl - 86) as usize) % presets.len()].to_vec(), 0.40)
        };

    let mut solution = None;
    let mut used_rng = Mulberry32::new(lvl.wrapping_mul(7919).wrapping_add(1337));

    for attempt in 0..25u32 {
        let mut rng = Mulberry32::new(
            lvl.wrapping_mul(7919)
                .wrapping_add(attempt.wrapping_mul(104729))
                .wrapping_add(42),
        );
        if let Some(res) = tile_grid(grid_size, &shape_pool, &mut rng, 5000) {
            solution = Some(res);
            used_rng = rng;
            break;
        }
    }

    let mut solution = solution.unwrap_or_else(|| {
        let mut fallback_pool = shape_pool.clone();
        for extra in ["L3", "I3", "DOMINO"] {
            if !fallback_pool.contains(&extra) {
                fallback_pool.push(extra);
            }
        }
        let mut rng = Mulberry32::new(lvl.wrapping_mul(9973).wrapping_add(7));
        if let Some(res) = tile_grid(grid_size, &fallback_pool, &mut rng, 15_000) {
            used_rng = rng;
            return res;
        }
        // Guaranteed constructive fallback: tile each row with DOMINO + trailing I3 if odd
        let mut fallback_pieces = Vec::new();
        for r in 0..grid_size as i32 {
            let mut c = 0i32;
            let limit = if grid_size % 2 == 1 {
                grid_size as i32 - 3
            } else {
                grid_size as i32
            };
            while c < limit {
                let color_index = fallback_pieces.len() % 5;
                fallback_pieces.push(SolutionPiece {
                    shape_id: "DOMINO".to_string(),
                    cells: vec![(r, c), (r, c + 1)],
                    color_index,
                });
                c += 2;
            }
            if grid_size % 2 == 1 {
                let color_index = fallback_pieces.len() % 5;
                fallback_pieces.push(SolutionPiece {
                    shape_id: "I3".to_string(),
                    cells: vec![(r, c), (r, c + 1), (r, c + 2)],
                    color_index,
                });
            }
        }
        used_rng = rng;
        fallback_pieces
    });

    // Unique allowed shapes used in the solution (preserving stable order)
    let mut allowed_shape_ids = Vec::new();
    for p in &solution {
        if !allowed_shape_ids.contains(&p.shape_id) {
            allowed_shape_ids.push(p.shape_id.clone());
        }
    }

    // Piece ownership map
    let mut owner = vec![vec![-1i32; grid_size]; grid_size];
    for (idx, p) in solution.iter().enumerate() {
        for &(r, c) in &p.cells {
            owner[r as usize][c as usize] = idx as i32;
        }
    }

    // Inter-piece boundaries for Golden Laser Walls
    let mut boundary_edges = Vec::new();
    for r in 0..grid_size {
        for c in 0..grid_size {
            if c + 1 < grid_size && owner[r][c] != owner[r][c + 1] {
                boundary_edges.push(LaserWall {
                    r1: r as i32,
                    c1: c as i32,
                    r2: r as i32,
                    c2: (c + 1) as i32,
                });
            }
            if r + 1 < grid_size && owner[r][c] != owner[r + 1][c] {
                boundary_edges.push(LaserWall {
                    r1: r as i32,
                    c1: c as i32,
                    r2: (r + 1) as i32,
                    c2: c as i32,
                });
            }
        }
    }

    let target_walls = boundary_edges
        .len()
        .min(3usize.max(((boundary_edges.len() as f32) * laser_ratio).round() as usize));
    used_rng.shuffle(&mut boundary_edges);
    let laser_walls = boundary_edges.into_iter().take(target_walls).collect::<Vec<_>>();

    // Assign vibrant non-adjacent crystal colors
    let mut piece_colors = vec![0usize; solution.len()];
    let dirs = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)];
    for i in 0..solution.len() {
        let mut neighbor_colors = HashSet::new();
        for &(r, c) in &solution[i].cells {
            for (dr, dc) in dirs {
                let nr = r + dr;
                let nc = c + dc;
                if nr >= 0 && nr < grid_size as i32 && nc >= 0 && nc < grid_size as i32 {
                    let nb = owner[nr as usize][nc as usize];
                    if nb >= 0 && (nb as usize) < i {
                        neighbor_colors.insert(piece_colors[nb as usize]);
                    }
                }
            }
        }
        let mut chosen = i % 5;
        for c in 0..5 {
            let cand = (i + c) % 5;
            if !neighbor_colors.contains(&cand) {
                chosen = cand;
                break;
            }
        }
        piece_colors[i] = chosen;
        solution[i].color_index = chosen;
    }

    let par_time_sec = ((grid_size * grid_size) as f32 * 2.1 + (laser_walls.len() as f32) * 1.5).round();
    let wisdom_reward = 80 + lvl * 12 + (grid_size as u32) * 25;
    let biome_index = (((lvl - 1) / 4) as usize) % 4;

    LevelConfig {
        level: lvl,
        grid_size,
        difficulty,
        allowed_shape_ids,
        laser_walls,
        solution,
        par_time_sec,
        wisdom_reward,
        biome_index,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_100_levels_generate_valid_tilings() {
        for lvl in 1..=100 {
            let cfg = generate_level(lvl);
            let n = cfg.grid_size;
            let mut covered = vec![vec![false; n]; n];
            let mut count = 0usize;
            for piece in &cfg.solution {
                assert!(cfg.allowed_shape_ids.contains(&piece.shape_id));
                for &(r, c) in &piece.cells {
                    assert!(r >= 0 && r < n as i32 && c >= 0 && c < n as i32);
                    assert!(!covered[r as usize][c as usize]);
                    covered[r as usize][c as usize] = true;
                    count += 1;
                }
            }
            assert_eq!(count, n * n, "Level {lvl} did not tile full {n}x{n} grid");
        }
    }
}
