use crate::*;
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{Read, Write},
};

const MAX_SEARCH_ITERATIONS: usize = 100000000000;

fn bitboard_get_at(n: &u128, (sx, sy): (i32, i32), x: i32, y: i32) -> bool {
    (*n >> ((x + y * sx) as u128) & 1) == 1
}
fn bitboard_set_at(n: &mut u128, (sx, sy): (i32, i32), x: i32, y: i32, v: bool) {
    *n += 1 << ((x + y * sx) as u128)
}

fn bitboard_cross_at(n: &mut u128, (sx, sy): (i32, i32), x: i32, y: i32) {
    let mut mask: u128 = 0;
    mask += 1 << ((x + y * sx) as u128);
    if x - 1 >= 0 {
        mask += 1 << ((x - 1 + y * sx) as u128);
    }
    if x + 1 < sx {
        mask += 1 << ((x + 1 + y * sx) as u128);
    }
    if y - 1 >= 0 {
        mask += 1 << ((x + (y - 1) * sx) as u128);
    }
    if y + 1 < sy {
        mask += 1 << ((x + (y + 1) * sx) as u128);
    }
    *n ^= mask;
}

fn bitboard_symmetry_mirror_x(n: &u128, (sx, sy): (i32, i32)) -> u128 {
    let mut w = 0;
    for y in 0..sy {
        for x in 0..sx {
            let i = (x + y * sx) as u128;
            let j = ((sx - 1 - x) + y * sx) as u128;
            let v = n >> i & 1;
            w += v << j;
        }
    }
    w
}

fn bitboard_symmetry_mirror_y(n: &u128, (sx, sy): (i32, i32)) -> u128 {
    let mut w = 0;
    for y in 0..sy {
        for x in 0..sx {
            let i = (x + y * sx) as u128;
            let j = ((sy - 1 - y) * sx + x) as u128;
            let v = n >> i & 1;
            w += v << j;
        }
    }
    w
}

fn bitboard_symmetry_origin(n: &u128, (sx, sy): (i32, i32)) -> u128 {
    let mut w = 0;
    for y in 0..sy {
        for x in 0..sx {
            let i = (x + y * sx) as u128;
            let j = ((sy - 1 - y) * sx + (sx - 1 - x)) as u128;
            let v = n >> i & 1;
            w += v << j;
        }
    }
    w
}

struct Solutions {
    chains: HashMap<u128, (u128, (i32, i32))>,
    size: UVec2,
}

impl Solutions {
    fn find_all(size: UVec2) -> Option<Self> {
        // exhaustive search, halts when no different boards have been reached
        let (sx, sy) = (size.x as i32, size.y as i32);
        let mut depth = 0;
        let mut generated: Vec<u128> = vec![];
        let mut frontier: Vec<u128> = vec![0];
        let mut previous = HashMap::<u128, (u128, (i32, i32))>::new();
        for _ in 0..MAX_SEARCH_ITERATIONS {
            if frontier.is_empty() {
                depth += 1;
                println!("depth: {}, generated: {}", depth, generated.len());
                if generated.is_empty() {
                    return Some(Solutions {
                        chains: previous,
                        size,
                    });
                }
                frontier.append(&mut generated);
            }
            let sample = frontier.remove(frontier.len() - 1);
            fn view_from_u128(size: UVec2, n: u128) -> String {
                let mut b = Board::new(size);
                b.from_u128(n);
                b.view()
            }
            for i in 0..(sx * sy) {
                let (x, y) = (i % sx, i / sx);
                let mut sample_num = sample;
                bitboard_cross_at(&mut sample_num, (sx, sy), x, y);
                if !previous.get(&sample_num).is_some() && sample_num != 0 {
                    generated.push(sample_num);
                    previous.insert(sample_num, (sample, (x, y)));
                }
            }
        }
        println!("no solution found");
        None
    }

    fn write(&self) {
        let (sx, sy) = (self.size.x as i32, self.size.y as i32);
        let mut bytes: Vec<u8> = vec![];
        bytes.extend(self.size.x.to_le_bytes());
        bytes.extend(self.size.y.to_le_bytes());
        for (a, (b, (s, t))) in &self.chains {
            bytes.extend(a.to_le_bytes());
            bytes.extend(b.to_le_bytes());
            bytes.extend(s.to_le_bytes());
            bytes.extend(t.to_le_bytes());
        }
        let mut file =
            File::create(format!("solutions_{}x{}.bin", sx, sy)).expect("can't create file");
        file.write_all(&bytes).expect("can't write file");
        println!("written bytes: {}", bytes.len());
    }

    fn read(size: UVec2) -> Self {
        let (sx, sy) = (size.x as i32, size.y as i32);
        let mut bytes: Vec<u8> = vec![];
        let mut f = File::open(format!("solutions_{}x{}.bin", sx, sy)).expect("cant' open file");
        f.read_to_end(&mut bytes).expect("can't read file");
        println!("read bytes: {}", bytes.len());
        let mut i = 0;
        let sx = i32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
        i += 4;
        let sy = i32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
        i += 4;
        let mut solutions = Solutions {
            size: IVec2::new(sx, sy).as_uvec2(),
            chains: HashMap::new(),
        };
        let chain_size = 16 + 16 + 8;
        assert_eq!((bytes.len() - i) % chain_size, 0);
        while i < bytes.len() {
            let a = u128::from_le_bytes(bytes[i..i + 16].try_into().unwrap());
            i += 16;
            let b = u128::from_le_bytes(bytes[i..i + 16].try_into().unwrap());
            i += 16;
            let s = i32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
            i += 4;
            let t = i32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
            i += 4;
            solutions.chains.insert(a, (b, (s, t)));
        }
        solutions
    }
    fn assert_eq(&self, other: &Self) {
        assert_eq!(self.size, other.size);
        for (a, (b, (s, t))) in &self.chains {
            let (b_rtt, (s_rtt, t_rtt)) = other.chains.get(a).unwrap();
            assert_eq!(b, b_rtt);
            assert_eq!(s, s_rtt);
            assert_eq!(t, t_rtt);
        }
    }
}

fn examination() {
    let find_solutions = false;
    let size = UVec2::splat(5);
    let sz = (size.x as i32, size.y as i32);
    let (sx, sy) = (size.x as i32, size.y as i32);
    let solutions = if find_solutions {
        let solutions = Solutions::find_all(size).unwrap();
        println!("solutions: {} for size: {}", solutions.chains.len(), size);
        let mut symmetric = HashSet::<u128>::new();
        for (sol, _) in &solutions.chains {
            if !symmetric.contains(&sol)
                && !symmetric.contains(&bitboard_symmetry_mirror_y(sol, sz))
                && !symmetric.contains(&bitboard_symmetry_mirror_x(sol, sz))
                && !symmetric.contains(&bitboard_symmetry_origin(sol, sz))
            {
                symmetric.insert(*sol);
            }
        }
        println!("symmetric: {}", symmetric.len());
        println!(
            "symmetric compression: {}",
            solutions.chains.len() as f32 / symmetric.len() as f32
        );
        solutions.write();
        solutions
    } else {
        Solutions::read(size)
    };

    // construct all the optimal solution paths
    // check that each solution goes to zero
    let mut paths = vec![];
    let mut moves = vec![];
    for (i, (sol, (_, m))) in solutions.chains.iter().enumerate() {
        if i % 100000 == 0 {
            println!("seen {}/{}", i, solutions.chains.len());
        }
        let mut tracer = sol;
        let mut path = vec![tracer];
        let mut path_moves = vec![];
        for _ in 0..100 {
            let (prev, w) = solutions.chains.get(tracer).unwrap();
            tracer = prev;
            path.push(tracer);
            path_moves.push(w);
            if *tracer == 0 {
                paths.push(path);
                moves.push(path_moves);
                break;
            }
        }
    }

    let mut sum = 0;
    for path in &paths {
        sum += path.len();
    }
    let avg_path_len = sum as f64 / paths.len() as f64;
    println!("average path lenght: {}", avg_path_len);

    let mut overlapping = 0;
    for ms in &moves {
        let mut visited = vec![];
        for step in ms {
            if !visited.contains(step) {
                visited.push(step);
            } else {
                println!("overlapping: {:?}", moves);
                overlapping += 1;
            }
        }
    }
    println!("overlapping paths: {}/{}", overlapping, paths.len());

    let mut suboptimal = 0;
    for (path, ms) in paths.iter().zip(moves) {
        let mut board = Board::new(size);
        board.from_u128(*path[0]);
        if let Some(solved_path) = board.solve_gauss() {
            if solved_path.len() == path.len() - 1 {
                //println!("solvable anyway");
            } else {
                suboptimal += 1;
                println!(
                    "suboptimal solution: {}/{}",
                    solved_path.len(),
                    path.len() - 1
                );
            }
        }
    }
    println!("suboptimal solutions: {}/{}", suboptimal, paths.len());
}

impl Board {
    // uniform cost search
    fn solve(&self, skip_stranded: bool) -> Option<Vec<(i32, i32)>> {
        let (sx, sy) = (self.size.x as i32, self.size.y as i32);
        let mut depth = 0;
        let max_depth = 15;
        let num = self.to_u128();
        if num == 0 {
            return Some(vec![]);
        }
        let mut generated: Vec<u128> = vec![];
        let mut frontier: Vec<u128> = vec![num];
        let mut previous = HashMap::<u128, (u128, (i32, i32))>::new();
        let mut overlaps = HashMap::<u128, u128>::new();
        for _ in 0..MAX_SEARCH_ITERATIONS {
            if frontier.is_empty() {
                depth += 1;
                println!("depth: {}, generated: {}", depth, generated.len());
                if depth >= max_depth {
                    return None;
                }
                if generated.is_empty() {
                    return None;
                }
                frontier.append(&mut generated);
            }
            let sample = frontier.remove(frontier.len() - 1);
            let overlap_opt = overlaps.get(&sample);
            let mut new_overlaps = vec![];
            for (x, y) in self.iter() {
                // only if adjacent to a true tile
                if skip_stranded {
                    if !bitboard_get_at(&sample, (sx, sy), x, y)
                        && (x - 1 >= 0 && !bitboard_get_at(&sample, (sx, sy), x - 1, y))
                        && (x + 1 < sx && !bitboard_get_at(&sample, (sx, sy), x + 1, y))
                        && (y - 1 >= 0 && !bitboard_get_at(&sample, (sx, sy), x, y - 1))
                        && (y + 1 < sy && !bitboard_get_at(&sample, (sx, sy), x, y + 1))
                    {
                        continue;
                    }
                }

                if let Some(ref overlap) = overlap_opt {
                    if bitboard_get_at(overlap, (sx, sy), x, y) {
                        continue;
                    }
                }

                let mut sample_num = sample;
                bitboard_cross_at(&mut sample_num, (sx, sy), x, y);
                if sample_num == 0 {
                    let mut path = vec![(x, y)];
                    let mut tracer = sample;
                    for _ in 0..depth {
                        if tracer == num {
                            break;
                        }
                        let Some((prev, xy)) = previous.get(&tracer) else {
                            println!("what?");
                            return None;
                        };
                        let mut b = Board::new(self.size);
                        b.from_u128(tracer);
                        path.push(*xy);
                        tracer = *prev;
                    }
                    path.reverse();
                    return Some(path);
                }
                if previous.get(&sample_num).is_none() {
                    generated.push(sample_num);
                    previous.insert(sample_num, (sample, (x, y)));
                    new_overlaps.push((sample_num, x, y))
                }
            }
            for (sample, x, y) in new_overlaps {
                overlaps
                    .entry(sample)
                    .and_modify(|n| bitboard_set_at(n, (sx, sy), x, y, true))
                    .or_insert({
                        let mut n = 0;
                        bitboard_set_at(&mut n, (sx, sy), x, y, true);
                        n
                    });
            }
        }
        println!("no solution found");
        None
    }
    fn iter(&self) -> impl Iterator<Item = (i32, i32)> {
        let size = self.size.clone();
        (0..size.x * size.y).map(move |i| ((i % size.x) as i32, (i / size.y) as i32))
    }
    fn view(&self) -> String {
        let mut s = String::new();
        for (x, y) in self.iter() {
            s.push(if self.get_at(x, y) { '#' } else { '.' });
            if x == self.size.x as i32 - 1 && y < self.size.y as i32 - 1 {
                s.push('\n');
            }
        }
        s
    }
    fn from_u128(&mut self, n: u128) {
        for i in 0..self.tiles.len() {
            let nth_bit = (n >> i) & 1;
            self.tiles[i] = if nth_bit == 1 { true } else { false }
        }
    }
    fn to_normal(&mut self) {
        for y in (0..(self.size.y as i32 - 1)).rev() {
            for x in 0..self.size.x as i32 {
                if self.get_at(x, y + 1) {
                    self.cross_at(x, y);
                }
            }
        }
    }
}

#[cfg(test)]
mod board_test {
    use super::*;
    #[test]
    fn solver() {
        let mut board = Board::new(UVec2::splat(2));
        board.set_at(1, 1, true);
        println!("starting:\n{}", board.view());
        //let path = board.solve(true).unwrap();
        let path = board.solve_gauss().unwrap();
        println!("path: {:?}", path);
        for (x, y) in path {
            board.cross_at(x, y);
        }
        assert_eq!(board.to_u128(), 0, "resulting board:\n{}", board.view());
        panic!()
    }
}
