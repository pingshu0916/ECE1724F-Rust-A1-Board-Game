use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    White,
    Black,
}

struct Board {
    cells: [[Cell; 8]; 8],
}

impl Board {
    fn new() -> Self {
        let mut cells = [[Cell::Empty; 8]; 8];
        cells[3][3] = Cell::White;
        cells[3][4] = Cell::Black;
        cells[4][3] = Cell::Black;
        cells[4][4] = Cell::White;
        Board { cells }
    }

    fn display(&self) {
        println!("  abcdefgh");
        for (i, row) in self.cells.iter().enumerate() {
            print!("{} ", (b'a' + i as u8) as char);
            for cell in row {
                match cell {
                    Cell::Empty => print!("."),
                    Cell::White => print!("W"),
                    Cell::Black => print!("B"),
                }
            }
            println!();
        }
    }

    fn is_valid_move(&self, row: usize, col: usize, color: Cell) -> bool {
        if self.cells[row][col] != Cell::Empty {
            return false;
        }

        let opponent = match color {
            Cell::White => Cell::Black,
            Cell::Black => Cell::White,
            Cell::Empty => return false,
        };

        let directions = [
            (-1, 0),  // top direction
            (1, 0),   // bottom direction
            (0, -1),  // Left direction
            (0, 1),   // right direction
            (-1, -1), // top-left direction
            (-1, 1),  // top-right direction
            (1, -1),  // bottom-left direction
            (1, 1),   // bottom-right direction
        ];

        for (dr, dc) in directions.iter() {
            if self.check_direction(row, col, *dr, *dc, color, opponent) {
                return true;
            }
        }

        false
    }

    fn check_direction(
        &self,
        row: usize,
        col: usize,
        dr: i32,
        dc: i32,
        color: Cell,
        opponent: Cell,
    ) -> bool {
        let mut r = row as i32 + dr;
        let mut c = col as i32 + dc;
        let mut has_opponent = false;

        while r >= 0 && r < 8 && c >= 0 && c < 8 {
            let current_cell = self.cells[r as usize][c as usize];

            if current_cell == opponent {
                has_opponent = true;
                r += dr;
                c += dc;
            } else if current_cell == color && has_opponent {
                return true;
            } else {
                break;
            }
        }

        false
    }

    fn make_move(&mut self, row: usize, col: usize, color: Cell) {
        self.cells[row][col] = color;

        let opponent = match color {
            Cell::White => Cell::Black,
            Cell::Black => Cell::White,
            Cell::Empty => return,
        };

        let directions = [
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (-1, 1),
            (1, -1),
            (1, 1),
        ];

        for (dr, dc) in directions.iter() {
            if self.check_direction(row, col, *dr, *dc, color, opponent) {
                self.flip_pieces(row, col, *dr, *dc, color, opponent);
            }
        }
    }

    fn flip_pieces(
        &mut self,
        row: usize,
        col: usize,
        dr: i32,
        dc: i32,
        color: Cell,
        opponent: Cell,
    ) {
        let mut r = row as i32 + dr;
        let mut c = col as i32 + dc;
        let mut to_flip = Vec::new();

        while r >= 0 && r < 8 && c >= 0 && c < 8 {
            let current_cell = self.cells[r as usize][c as usize];

            if current_cell == opponent {
                to_flip.push((r as usize, c as usize));
                r += dr;
                c += dc;
            } else if current_cell == color {
                for (flip_r, flip_c) in to_flip {
                    self.cells[flip_r][flip_c] = color;
                }
                break;
            } else {
                break;
            }
        }
    }

    fn has_valid_move(&self, color: Cell) -> bool {
        for row in 0..8 {
            for col in 0..8 {
                if self.is_valid_move(row, col, color) {
                    return true;
                }
            }
        }
        false
    }

    fn count_pieces(&self) -> (usize, usize) {
        let mut white_count = 0;
        let mut black_count = 0;

        for row in &self.cells {
            for cell in row {
                match cell {
                    Cell::White => white_count += 1,
                    Cell::Black => black_count += 1,
                    Cell::Empty => {}
                }
            }
        }

        (white_count, black_count)
    }
}

fn parse_move(input: &str) -> Option<(usize, usize)> {
    let input = input.trim();
    if input.len() != 2 {
        return None;
    }

    let chars: Vec<char> = input.chars().collect();
    let row = chars[0];
    let col = chars[1];

    if row < 'a' || row > 'h' || col < 'a' || col > 'h' {
        return None;
    }

    Some(((row as u8 - b'a') as usize, (col as u8 - b'a') as usize))
}

fn main() {
    let mut board = Board::new();
    let mut current_color = Cell::Black;

    board.display();

    loop {
        let color_name = match current_color {
            Cell::Black => "B",
            Cell::White => "W",
            _ => unreachable!(),
        };

        if !board.has_valid_move(current_color) {
            println!("{} player has no valid move.", color_name);

            current_color = match current_color {
                Cell::Black => Cell::White,
                Cell::White => Cell::Black,
                _ => unreachable!(),
            };

            let opponent_name = match current_color {
                Cell::Black => "B",
                Cell::White => "W",
                _ => unreachable!(),
            };

            if !board.has_valid_move(current_color) {
                println!("{} player has no valid move.", opponent_name);
                break;
            }
            continue;
        }

        print!("Enter move for colour {} (RowCol): ", color_name);
        io::stdout().flush().expect("Failed to flush stdout.");

        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => {
                println!("Failed to read input.");
                break;
            }
        }

        if let Some((row, col)) = parse_move(&input) {
            if board.is_valid_move(row, col, current_color) {
                board.make_move(row, col, current_color);
                board.display();

                current_color = match current_color {
                    Cell::Black => Cell::White,
                    Cell::White => Cell::Black,
                    _ => unreachable!(),
                };
            } else {
                println!("Invalid move. Try again.");
                board.display();
            }
        } else {
            println!("Invalid move. Try again.");
            board.display();
        }
    }

    let (white_count, black_count) = board.count_pieces();

    if white_count > black_count {
        println!("White wins by {} points!", white_count - black_count);
    } else if black_count > white_count {
        println!("Black wins by {} points!", black_count - white_count);
    } else {
        println!("Draw!");
    }
}
