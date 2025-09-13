use glam::*;
use miniquad::*;
use quad_rand as qrand;

mod pass2d;
use pass2d::*;

fn main() {
    let conf = conf::Conf::default();
    miniquad::start(conf, move || Box::new(Game::new()));
}

struct Input {
    mouse_position: Vec2,
    mouse_frame_delta: Vec2,
    mouse_frame_last: Vec2,
    mouse_pressed: (bool, bool, bool),
    mouse_just_pressed: (bool, bool, bool),
    mouse_wheel: (f32, f32),
    key_pressed: Vec<KeyCode>,
    key_just_pressed: Vec<KeyCode>,
    just_touched: Vec<Vec2>,
}

impl Input {
    fn new() -> Self {
        Self {
            mouse_position: Vec2::ZERO,
            mouse_frame_delta: Vec2::ZERO,
            mouse_frame_last: Vec2::ZERO,
            mouse_pressed: (false, false, false),
            mouse_just_pressed: (false, false, false),
            mouse_wheel: (0., 0.),
            key_pressed: vec![],
            key_just_pressed: vec![],
            just_touched: vec![],
        }
    }

    fn frame_start(&mut self) {
        self.mouse_frame_delta = self.mouse_position - self.mouse_frame_last;
        self.mouse_frame_last = self.mouse_position;
    }

    fn frame_end_reset(&mut self) {
        self.mouse_just_pressed.0 = false;
        self.mouse_just_pressed.1 = false;
        self.mouse_just_pressed.2 = false;
        self.mouse_wheel = (0., 0.);
        self.key_just_pressed.clear();
        self.just_touched.clear();
    }

    fn has_selected_rect(&self, rect: &Rect) -> bool {
        let mouse = rect.contains_point(self.mouse_position) && self.mouse_just_pressed.0;
        let touch = self.just_touched.iter().any(|xy| rect.contains_point(*xy));
        mouse || touch
    }
}

const CROSS: [(i32, i32); 5] = [(0, 0), (0, 1), (1, 0), (-1, 0), (0, -1)];

#[derive(Debug, Clone)]
struct Board {
    tiles: Vec<bool>,
    size: UVec2,
}

impl Board {
    fn new(size: UVec2) -> Self {
        Self {
            size,
            tiles: vec![false; (size.x * size.y) as usize],
        }
    }
    fn get_at(&self, x: i32, y: i32) -> bool {
        self.tiles[(x + y * self.size.x as i32) as usize]
    }
    fn set_at(&mut self, x: i32, y: i32, v: bool) {
        self.tiles[(x + y * self.size.x as i32) as usize] = v;
    }
    fn contains(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.size.x as i32 && y >= 0 && y < self.size.y as i32
    }
    fn cross_at(&mut self, x: i32, y: i32) {
        for (s, t) in CROSS {
            if self.contains(x + s, y + t) {
                let v = self.get_at(x + s, y + t);
                let w = !v;
                self.set_at(x + s, y + t, w);
            }
        }
    }
    /// a u128 can encode up to an 11x11 board
    fn to_u128(&self) -> u128 {
        let mut n = 0;
        for i in 0..self.tiles.len() {
            if self.tiles[i] {
                n = n | 1 << i;
            }
        }
        n
    }

    // Thanks to https://keithschwarz.com/interesting/code/?dir=lights-out
    // The link doesn't include the final bruteforce search for optimal solutions
    fn solve_gauss(&self) -> Option<Vec<(i32, i32)>> {
        let num = self.to_u128();
        if num == 0 {
            return Some(vec![]);
        }

        fn rowmajor(h: i32, x: i32, y: i32) -> usize {
            x as usize * h as usize + y as usize
        }
        fn find_pivot(mat: &Vec<bool>, area: i32, start_row: i32, column: i32) -> Option<i32> {
            for row in start_row..area {
                if mat[(row * area + column) as usize] {
                    return Some(row);
                }
            }
            None
        }

        let (sx, sy) = (self.size.x as i32, self.size.y as i32);
        let area = (sx * sy) as usize;
        let hyper = (area * area) as usize;

        let mut toggle = vec![false; hyper];
        for x in 0..sx {
            for y in 0..sy {
                let column = rowmajor(sy, x, y);
                toggle[column * area + rowmajor(sy, x, y)] = true;
                for (s, t) in CROSS {
                    if x + s >= 0 && x + s < sx && y + t >= 0 && y + t < sy {
                        toggle[column * area + rowmajor(sy, x + s, y + t)] = true;
                    }
                }
            }
        }

        let mut puzzle = vec![false; area];
        for x in 0..sx {
            for y in 0..sy {
                puzzle[rowmajor(sy, x, y)] = self.get_at(x, y);
            }
        }

        let mut next_free_row = 0;
        for col in 0..area {
            let Some(pivot_row) = find_pivot(&toggle, area as i32, next_free_row, col as i32)
            else {
                continue;
            };
            for i in 0..area {
                let s = pivot_row as usize * area + i;
                let t = next_free_row as usize * area + i;
                let tmp = toggle[s];
                toggle[s] = toggle[t];
                toggle[t] = tmp;
            }
            let tmp = puzzle[pivot_row as usize];
            puzzle[pivot_row as usize] = puzzle[next_free_row as usize];
            puzzle[next_free_row as usize] = tmp;

            for row in (pivot_row as usize + 1)..area {
                if toggle[row * area + col] {
                    for i in 0..area {
                        toggle[row * area + i] =
                            toggle[row * area + i] != toggle[next_free_row as usize * area + i];
                    }
                    puzzle[row] ^= puzzle[next_free_row as usize];
                }
            }

            next_free_row += 1;
        }

        let mut free_rows = 0;
        for row in (0..area).rev() {
            let mut pivot = None;
            for col in 0..area {
                if toggle[row * area + col] {
                    pivot = Some(col);
                    break;
                }
            }
            if let None = pivot {
                free_rows += 1;
            } else {
                break;
            }
        }

        let mut best_result = vec![false; area];
        let mut current_result = vec![false; area];
        let mut best_result_len = u64::max_value();
        for f in 0..(2_u64.pow(free_rows)) {
            let mut free_row = 0;
            for row in (0..area).rev() {
                if free_row < free_rows {
                    current_result[row] = ((f >> free_row) & 1) == 1;
                } else {
                    current_result[row] = false;
                }
                free_row += 1;
            }
            for row in (0..area).rev() {
                let mut pivot = None;
                for col in 0..area {
                    if toggle[row * area + col] {
                        pivot = Some(col);
                        break;
                    }
                }
                let Some(pivot) = pivot else {
                    if puzzle[row] {
                        return None;
                    } else {
                        continue;
                    }
                };
                current_result[row] = puzzle[row];
                for col in (pivot + 1)..area {
                    current_result[row] =
                        current_result[row] != (toggle[row * area + col] & current_result[col]);
                }
            }
            let current_result_len = current_result.iter().map(|b| if *b { 1 } else { 0 }).sum();
            if current_result_len < best_result_len {
                best_result_len = current_result_len;
                for row in 0..area {
                    best_result[row] = current_result[row];
                }
            }
        }

        let mut pairs = vec![];
        for i in 0..area as i32 {
            if best_result[i as usize] {
                pairs.push((i / sy, i % sy));
            }
        }

        Some(pairs)
    }
}

struct Game {
    ctx: Box<dyn RenderingBackend>,
    pass_2d: Pass2d,
    resolution: Vec2,
    frame_tiles: Vec<RenderTile>,
    frame_time: Option<f64>,
    input: Input,
    board: Board,
    initial_board: Board,
    solution: Vec<(i32, i32)>,
    moves: usize,
    optimal: bool,
    color: Vec4,
    in_settings: bool,
}

impl Game {
    pub fn new() -> Game {
        let mut ctx: Box<dyn RenderingBackend> = window::new_rendering_backend();
        let res = miniquad::window::screen_size();

        let seed = (miniquad::date::now() * 1000000.) as u64;
        qrand::srand(seed);

        let pass_2d = Pass2d::new(&mut ctx);

        Game {
            pass_2d,
            ctx,
            resolution: Vec2::new(res.0, res.1),
            frame_tiles: vec![],
            frame_time: None,
            input: Input::new(),
            board: Board {
                tiles: vec![false; 25],
                size: UVec2::new(5, 5),
            },
            initial_board: Board {
                tiles: vec![false; 25],
                size: UVec2::new(5, 5),
            },
            solution: vec![],
            moves: 0,
            optimal: true,
            color: Vec4::new(1., 0.1, 0., 1.),
            in_settings: false,
        }
    }
}

impl EventHandler for Game {
    fn update(&mut self) {
        let t = date::now();
        self.frame_time = Some(t);

        self.input.frame_start();
        self.frame_tiles.clear();

        let cleared_board = self.board.tiles.iter().all(|t| !t);
        if cleared_board && !self.in_settings {
            // animation, then randomize
            for _ in 0..1024 {
                for i in 0..self.board.tiles.len() {
                    self.board.tiles[i] = qrand::gen_range(0, 2) == 0;
                }
                if let Some(solution) = self.board.solve_gauss() {
                    self.initial_board = self.board.clone();
                    self.solution = solution;
                    self.moves = 0;
                    self.optimal = true;
                    break;
                }
            }

            let (r, g, b) = hsl_to_rgb(qrand::gen_range(0., 360.), 1., 0.7);
            self.color = Vec4::new(r as f32, g as f32, b as f32, 1.);
        }

        let tile_padding = 4.0;
        let min_square = self.resolution.x.min(self.resolution.y);
        let board_padding = min_square * 0.1;
        let remainder = self.resolution - Vec2::splat(min_square);
        let tile_size = (min_square - board_padding * 2.) / self.board.size.as_vec2();

        if !self.in_settings {
            // board and game logic
            for y in 0..self.board.size.y {
                for x in 0..self.board.size.x {
                    let i = (x + y * self.board.size.x) as usize;
                    let xy = Vec2::new(x as f32, y as f32);

                    let world_rect = Rect::new(
                        board_padding + xy * tile_size + tile_padding + remainder / 2.,
                        tile_size - tile_padding * 2.,
                    );

                    if self.input.has_selected_rect(&world_rect) {
                        self.board.cross_at(x as i32, y as i32);
                        self.moves += 1;
                        if let Some(path) = self.board.solve_gauss() {
                            if path.len() + self.moves > self.solution.len() {
                                self.optimal = false;
                            }
                        }
                    }

                    self.frame_tiles.push(RenderTile {
                        world_rect,
                        color: if self.board.tiles[i] {
                            self.color
                        } else {
                            Vec4::new(0.1, 0.1, 0.1, 1.)
                        },
                        z: 0.,
                    });
                }
            }
        } else {
            // settings board
            for y in 0..self.board.size.y {
                for x in 0..self.board.size.x {
                    let xy = Vec2::new(x as f32, y as f32);
                    let world_rect = Rect::new(
                        board_padding + xy * tile_size + tile_padding + remainder / 2.,
                        tile_size - tile_padding * 2.,
                    );
                    self.frame_tiles.push(RenderTile {
                        world_rect,
                        color: Vec4::new(0.1, 0.1, 0.1, 1.),
                        z: 0.,
                    });
                }
            }

            // board size control
            let plus_rect = Rect::new(
                Vec2::new(
                    remainder.x * 0.5 + min_square * 0.5 - board_padding * 0.75,
                    board_padding * 0.25 + remainder.y * 0.5,
                ),
                Vec2::splat(board_padding * 0.5),
            );
            if self.input.has_selected_rect(&plus_rect) {
                self.board.size.y += 1;
                self.board.size.y = self.board.size.y.min(10);
                self.board = Board::new(self.board.size);
            }
            self.frame_tiles.push(RenderTile {
                world_rect: plus_rect,
                color: Vec4::new(0.1, 0.1, 0.1, 1.),
                z: 0.,
            });
            draw_plus_rect(&mut self.frame_tiles, &plus_rect, self.color);

            let minus_rect = Rect::new(
                Vec2::new(
                    remainder.x * 0.5 + min_square * 0.5 + board_padding * 0.25,
                    board_padding * 0.25 + remainder.y * 0.5,
                ),
                Vec2::splat(board_padding * 0.5),
            );
            if self.input.has_selected_rect(&minus_rect) {
                self.board.size.y -= 1;
                self.board.size.y = self.board.size.y.max(1);
                self.board = Board::new(self.board.size);
            }
            self.frame_tiles.push(RenderTile {
                world_rect: minus_rect,
                color: Vec4::new(0.1, 0.1, 0.1, 1.),
                z: 0.,
            });
            draw_minus_rect(&mut self.frame_tiles, &minus_rect, self.color);

            let plus_rect = Rect::new(
                Vec2::new(
                    board_padding * 0.25 + remainder.x * 0.5,
                    remainder.y * 0.5 + min_square * 0.5 - board_padding * 0.75,
                ),
                Vec2::splat(board_padding * 0.5),
            );
            if self.input.has_selected_rect(&plus_rect) {
                self.board.size.x += 1;
                self.board.size.x = self.board.size.x.min(10);
                self.board = Board::new(self.board.size);
            }
            self.frame_tiles.push(RenderTile {
                world_rect: plus_rect,
                color: Vec4::new(0.1, 0.1, 0.1, 1.),
                z: 0.,
            });
            draw_plus_rect(&mut self.frame_tiles, &plus_rect, self.color);

            let minus_rect = Rect::new(
                Vec2::new(
                    board_padding * 0.25 + remainder.x * 0.5,
                    remainder.y * 0.5 + min_square * 0.5 + board_padding * 0.25,
                ),
                Vec2::splat(board_padding * 0.5),
            );
            if self.input.has_selected_rect(&minus_rect) {
                self.board.size.x -= 1;
                self.board.size.x = self.board.size.x.max(1);
                self.board = Board::new(self.board.size);
            }
            self.frame_tiles.push(RenderTile {
                world_rect: minus_rect,
                color: Vec4::new(0.1, 0.1, 0.1, 1.),
                z: 0.,
            });
            draw_minus_rect(&mut self.frame_tiles, &minus_rect, self.color);
        }

        let settings_rect = Rect::new(
            Vec2::new(
                self.resolution.x - remainder.x * 0.5 - board_padding - board_padding * 0.5,
                board_padding * 0.25 + remainder.y * 0.5,
            ),
            Vec2::splat(board_padding * 0.5),
        );
        if self.input.has_selected_rect(&settings_rect) {
            self.in_settings = !self.in_settings;
        }
        self.frame_tiles.push(RenderTile {
            world_rect: settings_rect,
            color: Vec4::new(0.1, 0.1, 0.1, 1.),
            z: 0.,
        });
        draw_settings_rect(&mut self.frame_tiles, &settings_rect, self.color);

        let reset_rect = Rect::new(
            Vec2::new(
                board_padding + remainder.x * 0.5,
                board_padding * 0.25 + remainder.y * 0.5,
            ),
            Vec2::splat(board_padding * 0.5),
        );
        if self.input.has_selected_rect(&reset_rect) {
            self.board = self.initial_board.clone();
            self.moves = 0;
            self.optimal = true;
        }
        self.frame_tiles.push(RenderTile {
            world_rect: reset_rect,
            color: Vec4::new(0.1, 0.1, 0.1, 1.),
            z: 0.,
        });
        draw_reset_rect(&mut self.frame_tiles, &reset_rect, self.color);

        let hint_rect = Rect::new(
            Vec2::new(
                board_padding + remainder.x * 0.5,
                self.resolution.y - remainder.y * 0.5 - board_padding * 0.75,
            ),
            Vec2::splat(board_padding * 0.5),
        );
        if self.input.has_selected_rect(&hint_rect) {
            if let Some(path) = self.board.solve_gauss() {
                if let Some((x, y)) = path.get(0) {
                    self.board.cross_at(*x, *y);
                    self.moves += 1;
                }
            }
        }
        self.frame_tiles.push(RenderTile {
            world_rect: hint_rect,
            color: Vec4::new(0.1, 0.1, 0.1, 1.),
            z: 0.,
        });
        draw_hint_rect(&mut self.frame_tiles, &hint_rect, self.color);

        // move tracker
        let from = board_padding * 2. + remainder.x * 0.5;
        let to = self.resolution.x - remainder.x * 0.5 - board_padding * 2.;
        for i in 0..self.solution.len() {
            let amt = (i as f32) / (self.solution.len() as f32);
            let hint_rect = Rect::new(
                Vec2::new(
                    from + (to - from) * amt,
                    self.resolution.y - remainder.y * 0.5 - board_padding * 0.75,
                ),
                Vec2::new(
                    (to - from) / self.solution.len() as f32 * 0.9,
                    board_padding * 0.5,
                ),
            );

            if self.moves < self.solution.len() && i < self.solution.len() - self.moves {
                self.frame_tiles.push(RenderTile {
                    world_rect: hint_rect,
                    color: if self.optimal {
                        self.color
                    } else {
                        Vec4::new(0.1, 0.1, 0.1, 1.)
                    },
                    z: 0.,
                });
            }
        }

        let skip_rect = Rect::new(
            Vec2::new(
                self.resolution.x - remainder.x * 0.5 - board_padding - board_padding * 0.5,
                self.resolution.y - remainder.y * 0.5 - board_padding * 0.75,
            ),
            Vec2::splat(board_padding * 0.5),
        );
        if self.input.has_selected_rect(&skip_rect) {
            for i in 0..self.board.tiles.len() {
                self.board.tiles[i] = false;
            }
        }
        self.frame_tiles.push(RenderTile {
            world_rect: skip_rect,
            color: Vec4::new(0.1, 0.1, 0.1, 1.),
            z: 0.,
        });
        draw_skip_rect(&mut self.frame_tiles, &skip_rect, self.color);

        self.input.frame_end_reset();
    }

    fn touch_event(&mut self, phase: TouchPhase, _id: u64, x: f32, y: f32) {
        if phase == TouchPhase::Started {
            self.input.just_touched.push(Vec2::new(x, y));
        }
    }

    fn resize_event(&mut self, width: f32, height: f32) {
        self.resolution = Vec2::new(width, height);
    }

    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        self.input.mouse_position = Vec2::new(x, y);
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, _x: f32, _y: f32) {
        match button {
            MouseButton::Left => self.input.mouse_pressed.0 = true,
            MouseButton::Middle => self.input.mouse_pressed.1 = true,
            MouseButton::Right => self.input.mouse_pressed.2 = true,
            MouseButton::Unknown => {}
        }
        self.input.mouse_just_pressed = self.input.mouse_pressed;
    }

    fn mouse_button_up_event(&mut self, button: MouseButton, _x: f32, _y: f32) {
        match button {
            MouseButton::Left => self.input.mouse_pressed.0 = false,
            MouseButton::Middle => self.input.mouse_pressed.1 = false,
            MouseButton::Right => self.input.mouse_pressed.2 = false,
            MouseButton::Unknown => {}
        }
    }

    fn mouse_wheel_event(&mut self, x: f32, y: f32) {
        // signum because sometimes it's multiplied by 145(wasm) or 120(windows), yikes
        self.input.mouse_wheel = (x.signum(), y.signum());
    }

    fn key_down_event(&mut self, keycode: KeyCode, _keymods: KeyMods, _repeat: bool) {
        if !self.input.key_pressed.contains(&keycode) {
            self.input.key_pressed.push(keycode);
        }
        if !self.input.key_just_pressed.contains(&keycode) {
            self.input.key_just_pressed.push(keycode);
        }
    }

    fn key_up_event(&mut self, keycode: KeyCode, _keymods: KeyMods) {
        self.input.key_pressed.retain(|k| k != &keycode);
    }

    fn draw(&mut self) {
        self.ctx.begin_default_pass(PassAction::default());

        self.pass_2d
            .draw(&mut self.ctx, &self.frame_tiles, self.resolution);
        self.ctx.end_render_pass();
        self.ctx.commit_frame();
    }
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (f64, f64, f64) {
    let c = (1. - (2. - l).abs()) * s;
    let x = c * (1. - ((h / 60.) % 2. - 1.).abs());
    let m = l - c / 2.;
    let (r, g, b) = if (0.0..60.0).contains(&h) {
        (c, x, 0.)
    } else if (60.0..120.0).contains(&h) {
        (x, c, 0.)
    } else if (120.0..180.0).contains(&h) {
        (0., c, x)
    } else if (180.0..240.0).contains(&h) {
        (0., x, c)
    } else if (240.0..300.0).contains(&h) {
        (x, 0., c)
    } else {
        (c, 0., x)
    };
    let (r, g, b) = (r + m, g + m, b + m);
    (r, g, b)
}

fn draw_plus_rect(frame_tiles: &mut Vec<RenderTile>, rect: &Rect, color: Vec4) {
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.1, 0.4),
            rect.size * Vec2::new(0.8, 0.2),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.4, 0.1),
            rect.size * Vec2::new(0.2, 0.8),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
}

fn draw_minus_rect(frame_tiles: &mut Vec<RenderTile>, rect: &Rect, color: Vec4) {
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.1, 0.4),
            rect.size * Vec2::new(0.8, 0.2),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
}

fn draw_reset_rect(frame_tiles: &mut Vec<RenderTile>, rect: &Rect, color: Vec4) {
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.4, 0.4),
            rect.size * Vec2::new(0.2, 0.2),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
}

fn draw_hint_rect(frame_tiles: &mut Vec<RenderTile>, rect: &Rect, color: Vec4) {
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.1, 0.1),
            rect.size * Vec2::new(0.2, 0.8),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.1, 0.4),
            rect.size * Vec2::new(0.8, 0.2),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.7, 0.1),
            rect.size * Vec2::new(0.2, 0.8),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
}

fn draw_settings_rect(frame_tiles: &mut Vec<RenderTile>, rect: &Rect, color: Vec4) {
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.1, 0.1),
            rect.size * Vec2::new(0.8, 0.2),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.1, 0.4),
            rect.size * Vec2::new(0.8, 0.2),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.1, 0.7),
            rect.size * Vec2::new(0.8, 0.2),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
}

fn draw_skip_rect(frame_tiles: &mut Vec<RenderTile>, rect: &Rect, color: Vec4) {
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.4, 0.1),
            rect.size * Vec2::new(0.2, 0.8),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.6, 0.1),
            rect.size * Vec2::new(0.3, 0.2),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
    frame_tiles.push(RenderTile {
        world_rect: Rect::new(
            rect.pos + rect.size * Vec2::new(0.1, 0.7),
            rect.size * Vec2::new(0.3, 0.2),
        ),
        color: dim(color, 0.5),
        z: -0.1,
    });
}

fn dim(v: Vec4, w: f32) -> Vec4 {
    Vec4::new(v.x * w, v.y * w, v.z * w, v.w)
}
