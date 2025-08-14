#![allow(warnings)]

use std::io;
use std::thread;
use std::time::Instant;
use std::time::Duration;


fn main() {
		//16x16 board
	let mut board: [char;16*16] = [' ';16*16];
	let mut board_alt: [char;16*16] = [' ';16*16];
	let mark: char = '#';
	let mut cicle: bool = true;
	fill_board_randomly(&mut board);
	
	intro();
	let n: usize = catch_interacions_number();
	
	for i in 0..n {
		thread::sleep(Duration::from_millis(500));
		update_and_print_boards(&mut board, &mut board_alt, &mut cicle, mark);
	}
}




fn intro(){
	print!("\n");
	print!("\n");
	println!("-------------------------------------------------------------------------------------");
	println!("                      Welcome to the Game of Life of John Conway!");
	println!("              This is a zero-player game! Only real gamers love this...");
	println!("  (The board will be filled randomly, '@' is a living cell and a ' ' a dead one).");
	println!("-------------------------------------------------------------------------------------");
	print!("\n");
	print!("\n");
}	

fn catch_interacions_number() -> usize {
	let mut n = String::new();
	
	loop {	
		println!("Please, introduce the number of interactions for the game (higher or equals to 1): ");
		let mut n = String::new();
		
		io::stdin()
			.read_line(&mut n)
			.expect("ERR -> Can't read from buffer!");
		
		let mut n: usize = match n.trim().parse() {
			Ok(n) => n,
			Err(_) => continue,
		};	
		return n
	}
	1
}

fn update_and_print_boards(board: &mut [char], board_alt: &mut [char], cicle: &mut bool, mark: char){
	let mut i = 0;
	
	if *cicle {
		for i in 0..(16*16) {
			evaluate_and_update_cell(board, i, board_alt);
		}
		print_board(board, mark);
	} else {
		for i in 0..(16*16) {
			evaluate_and_update_cell(board_alt, i, board);
		}
		print_board(board_alt, mark);
	}
	*cicle = !*cicle;
}

fn evaluate_and_update_cell(board: &[char], index: usize, board_alt: &mut [char]) {
	let mut count: usize = 0;
	
	let (f, c) = convert_index_to_x_y(index);
	
	let offsets: [i32; 3]  = [-1, 0, 1];
	
	for i in offsets {
		for k in offsets {
			if (i == 0) && (k == 0) { continue; }
			
			let x = (((f as i32) + i) & 15) as usize;
			let y = (((c as i32) + k) & 15) as usize;
			let cell = convert_x_y_to_index(x, y);
			
			if board[cell] == '@' {
				count += 1;
			}
		}
	}
	
	if board[index] == '@' {
		if count == 2 || count == 3 {
			board_alt[index] = '@';
		} else if count < 2 || count > 3 {
			board_alt[index] = ' ';
		}
	} else {
		if count == 3 {
			board_alt[index] = '@';
		} else {
			board_alt[index] = ' ';
		}	
	}
		
}


fn fill_board_randomly(board: &mut [char]) {
	let mut i: usize = 0;
	for i in 0..(16*16) {
		let nanos = Instant::now().elapsed().as_nanos();
		let cell: char = if (nanos % 5 == 0) {'@'} else {' '};
		board[i] = cell; 
	}
}


fn print_board(board: &mut [char], mark: char) {
	print_mark_line(mark);
	let mut i: usize = 0;
	let mut k: usize = 0;
	for i in 0..(16*16) {
		if k == 0 { 
		}
		print!("{}", board[i]);
		if k == 15 {
			k = 0;
			print!("\n");
			continue;
		}
		k += 1;
	}
	print_mark_line(mark);
}

fn print_mark_line(mark: char) {
	print!("\n");
	let mut i: usize = 0;
	for i in 0..16 {
		print!("{}", mark);
	}
	print!(" \n");
}

fn convert_x_y_to_index(x: usize, y: usize) -> usize {
	(y * 16) + x
}

fn convert_index_to_x_y(index: usize) -> (usize, usize) {
	(index / 16, index % 16)	
}
